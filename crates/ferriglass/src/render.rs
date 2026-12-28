//! Draws glass by replaying what lies beneath it into an offscreen texture.
//!
//! egui paints everything in one render pass, so a paint callback can't read the pixels
//! already on screen. The shapes are known before that pass starts, though, so the plugin
//! renders the ones below each glass surface first and lets the glass sample the result.

use std::{
    collections::HashMap,
    num::NonZeroU64,
    sync::{Arc, OnceLock},
};

use egui::{
    Color32, Context, FullOutput, PaintCallback, PaintCallbackInfo, Rect, Shape, TextureId, Ui,
    ViewportId,
    epaint::{ClippedShape, Primitive},
};
use egui_wgpu::{
    Callback, CallbackResources, CallbackTrait, RenderState, Renderer, RendererOptions,
    ScreenDescriptor,
    wgpu::{self, util::DeviceExt as _},
};

use crate::{
    Glass,
    batch::{self, Item},
};

/// How many layers of glass on glass are refracted properly.
const MAX_BATCHES: u32 = 4;
const MAX_MIPS: u32 = 7;
const SCENE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// How many shapes can merge into one. Matches the array in the shader.
pub(crate) const MAX_PARTS: usize = 16;
const PARTS_AT: usize = 32;
const PART_FLOATS: usize = 8;
const UNIFORM_FLOATS: usize = PARTS_AT + MAX_PARTS * PART_FLOATS;

/// A rounded rectangle that merges with the others of its group.
pub(crate) type Part = (Rect, f32);

/// Set up glass rendering. Call it once at startup, before the first frame.
///
/// Without it, components are painted with solid colours.
pub fn install(ctx: &Context, render_state: &RenderState) {
    install_with(ctx, render_state, RendererOptions::default());
}

/// Like [`install`], for apps that turn on multisampling or a depth buffer.
pub fn install_with(ctx: &Context, render_state: &RenderState, options: RendererOptions) {
    ctx.add_plugin(GlassPlugin::new(render_state, options));
}

pub fn is_installed(ctx: &Context) -> bool {
    ctx.plugin_opt::<GlassPlugin>().is_some()
}

/// Let a texture that the app registered itself, with
/// [`Renderer::register_native_texture`], show through the glass. Glass can't find it on its own.
///
/// Call it again if `id` gets another `view`, and [`unshare_texture`] when the app frees it. What the
/// app draws on the texture later needs no call.
pub fn share_texture(
    ctx: &Context,
    id: TextureId,
    view: &wgpu::TextureView,
    filter: wgpu::FilterMode,
) {
    if is_installed(ctx) {
        ctx.with_plugin(|plugin: &mut GlassPlugin| plugin.share(id, view, filter));
    }
}

/// Forget a texture given to [`share_texture`].
pub fn unshare_texture(ctx: &Context, id: TextureId) {
    if is_installed(ctx) {
        ctx.with_plugin(|plugin: &mut GlassPlugin| plugin.unshare(id));
    }
}

pub(crate) fn glass_shape(
    ctx: &Context,
    rect: Rect,
    radius: f32,
    glass: Glass,
    opacity: f32,
    parts: &[Part],
) -> Option<Shape> {
    let viewport = ctx.viewport_id();
    ctx.with_plugin(|plugin: &mut GlassPlugin| {
        let slot = Slot::default();
        let callback = Callback::new_paint_callback(
            rect.expand(glass.material.shadow_blur * 1.5),
            GlassCallback(slot.clone()),
        );
        plugin.pending.insert(
            callback_key(&callback),
            Pending {
                viewport,
                rect,
                radius,
                glass,
                opacity,
                parts: parts.to_vec(),
                slot,
                original: callback.clone(),
            },
        );
        Shape::Callback(callback)
    })
}

/// Filled in once the backdrop exists, just before egui paints.
type Slot = Arc<OnceLock<Ready>>;

struct Ready {
    pipelines: Arc<Pipelines>,
    bind_group: wgpu::BindGroup,
    offset: u32,
}

struct GlassCallback(Slot);

/// Tells a glass callback that it is painting into the offscreen scene.
struct Offscreen;

impl CallbackTrait for GlassCallback {
    fn paint(
        &self,
        info: PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        let Some(ready) = self.0.get() else { return };
        let [width, height] = info.screen_size_px;
        pass.set_viewport(0.0, 0.0, width as f32, height as f32, 0.0, 1.0);
        pass.set_pipeline(if resources.contains::<Offscreen>() {
            &ready.pipelines.glass_offscreen
        } else {
            &ready.pipelines.glass
        });
        pass.set_bind_group(0, &ready.bind_group, &[ready.offset]);
        pass.draw(0..4, 0..1);
    }
}

struct Pending {
    viewport: ViewportId,
    rect: Rect,
    radius: f32,
    glass: Glass,
    opacity: f32,
    /// Empty for a single rectangle.
    parts: Vec<Part>,
    slot: Slot,
    /// Keeps the key unique, and shows how the layer was moved or scaled since.
    original: PaintCallback,
}

fn callback_key(callback: &PaintCallback) -> usize {
    Arc::as_ptr(&callback.callback).cast::<()>() as usize
}

struct Placed {
    index: usize,
    rect: Rect,
    scale: f32,
    pending: Pending,
}

struct Pipelines {
    glass: wgpu::RenderPipeline,
    glass_offscreen: wgpu::RenderPipeline,
    halve: wgpu::RenderPipeline,
    glass_layout: wgpu::BindGroupLayout,
    halve_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
}

struct Capture {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    /// Reads mip `n` and writes mip `n + 1`.
    steps: Vec<(wgpu::BindGroup, wgpu::TextureView)>,
}

struct Targets {
    size: [u32; 2],
    scene: wgpu::Texture,
    scene_view: wgpu::TextureView,
    captures: Vec<Capture>,
}

struct GlassPlugin {
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// A second egui renderer, because the app's own is only usable while painting.
    replay: Renderer,
    /// The app's own textures, and what `replay` calls them.
    shared: HashMap<TextureId, TextureId>,
    pipelines: Arc<Pipelines>,
    pending: HashMap<usize, Pending>,
    targets: HashMap<ViewportId, Targets>,
    ending: Option<(ViewportId, Rect, Color32)>,
}

impl egui::Plugin for GlassPlugin {
    fn debug_name(&self) -> &'static str {
        "ferriglass"
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        // The viewport is already gone from the context when the output hook runs.
        let ctx = ui.ctx();
        self.ending = Some((
            ctx.viewport_id(),
            ctx.viewport_rect(),
            ui.visuals().panel_fill,
        ));
    }

    fn output_hook(&mut self, ctx: &Context, output: &mut FullOutput) {
        for (id, deltas) in &output.textures_delta.set {
            for delta in deltas {
                self.replay
                    .update_texture(&self.device, &self.queue, *id, delta);
            }
        }
        if let Some((viewport, rect, background)) = self.ending.take() {
            let placed = self.place(viewport, &output.shapes);
            if placed.is_empty() {
                self.targets.remove(&viewport);
            } else {
                self.draw(ctx, viewport, rect, background, output, placed);
            }
        }
        for id in &output.textures_delta.free {
            self.replay.free_texture(id);
        }
        self.targets
            .retain(|id, _| output.viewport_output.contains_key(id));
    }
}

impl GlassPlugin {
    fn new(render_state: &RenderState, options: RendererOptions) -> Self {
        let device = render_state.device.clone();
        let mut replay = Renderer::new(
            &device,
            SCENE_FORMAT,
            RendererOptions {
                msaa_samples: 1,
                depth_stencil_format: None,
                dithering: false,
                ..options
            },
        );
        replay.callback_resources.insert(Offscreen);
        Self {
            pipelines: Arc::new(Pipelines::new(&device, render_state.target_format, options)),
            queue: render_state.queue.clone(),
            device,
            replay,
            shared: HashMap::new(),
            pending: HashMap::new(),
            targets: HashMap::new(),
            ending: None,
        }
    }

    fn share(&mut self, id: TextureId, view: &wgpu::TextureView, filter: wgpu::FilterMode) {
        let Self { device, replay, .. } = self;
        if let Some(&known) = self.shared.get(&id) {
            replay.update_egui_texture_from_wgpu_texture(device, view, filter, known);
        } else {
            let own = replay.register_native_texture(device, view, filter);
            self.shared.insert(id, own);
        }
    }

    fn unshare(&mut self, id: TextureId) {
        if let Some(own) = self.shared.remove(&id) {
            self.replay.free_texture(&own);
        }
    }

    /// Match the glass painted this pass with where it ended up in the final shape list.
    fn place(&mut self, viewport: ViewportId, shapes: &[ClippedShape]) -> Vec<Placed> {
        let mut placed = Vec::new();
        for (index, clipped) in shapes.iter().enumerate() {
            let Shape::Callback(callback) = &clipped.shape else {
                continue;
            };
            let Some(pending) = self.pending.remove(&callback_key(callback)) else {
                continue;
            };
            let from = pending.original.rect;
            let to = clipped.transform_after_tessellation * callback.rect;
            let scale = to.width() / from.width();
            let rect = Rect::from_min_size(
                to.min + (pending.rect.min - from.min) * scale,
                pending.rect.size() * scale,
            );
            placed.push(Placed {
                index,
                rect,
                scale,
                pending,
            });
        }
        self.pending.retain(|_, p| p.viewport != viewport);
        placed
    }

    fn draw(
        &mut self,
        ctx: &Context,
        viewport: ViewportId,
        viewport_rect: Rect,
        background: Color32,
        output: &FullOutput,
        placed: Vec<Placed>,
    ) {
        let pixels_per_point = output.pixels_per_point;
        let limit = self.device.limits().max_texture_dimension_2d;
        let size = viewport_rect.size() * pixels_per_point;
        let size = [size.x, size.y].map(|v| (v.round() as u32).clamp(1, limit));
        let screen = ScreenDescriptor {
            size_in_pixels: size,
            pixels_per_point,
        };

        let mut items: Vec<Item> = output
            .shapes
            .iter()
            .map(|s| Item {
                rect: (s.transform_after_tessellation * bounds(&s.shape)).intersect(s.clip_rect),
                glass: false,
                reads: None,
            })
            .collect();
        for glass in &placed {
            items[glass.index] = Item {
                rect: glass.rect.intersect(output.shapes[glass.index].clip_rect),
                glass: true,
                reads: glass.mirror().map(|x| {
                    let (left, right) = (glass.rect.left(), glass.rect.right());
                    Rect::from_x_y_ranges(2.0 * x - right..=2.0 * x - left, glass.rect.y_range())
                }),
            };
        }
        let batches = batch::assign(&items, MAX_BATCHES);
        let count = placed.iter().map(|g| batches[g.index]).max().unwrap_or(0);

        let targets = self
            .targets
            .entry(viewport)
            .and_modify(|t| {
                if t.size != size {
                    *t = Targets::new(&self.device, size);
                }
            })
            .or_insert_with(|| Targets::new(&self.device, size));
        targets.captures.truncate(count as usize);
        while targets.captures.len() < count as usize {
            targets
                .captures
                .push(Capture::new(&self.device, &self.pipelines, size));
        }

        let align = self.device.limits().min_uniform_buffer_offset_alignment as usize;
        let stride = (UNIFORM_FLOATS * 4).next_multiple_of(align);
        let mut uniforms = vec![0u8; stride * placed.len()];
        for (glass, bytes) in placed.iter().zip(uniforms.chunks_mut(stride)) {
            for (value, slot) in glass
                .uniform(size, pixels_per_point)
                .iter()
                .zip(bytes.as_chunks_mut::<4>().0)
            {
                *slot = value.to_ne_bytes();
            }
        }
        let uniforms = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("ferriglass uniforms"),
                contents: &uniforms,
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let bind_groups: Vec<_> = targets
            .captures
            .iter()
            .map(|capture| {
                self.pipelines
                    .bind_glass(&self.device, &uniforms, &capture.view)
            })
            .collect();
        for (n, glass) in placed.iter().enumerate() {
            let batch = batches[glass.index] as usize;
            // Fails only if it was already filled in, and each slot is used once.
            let _ = glass.pending.slot.set(Ready {
                pipelines: self.pipelines.clone(),
                bind_group: bind_groups[batch - 1].clone(),
                offset: (n * stride) as u32,
            });
        }

        let is_glass: std::collections::HashSet<usize> = placed.iter().map(|g| g.index).collect();
        for batch in 0..count {
            let shapes = output
                .shapes
                .iter()
                .enumerate()
                .filter(|(i, _)| batches[*i] == batch)
                .filter_map(|(i, clipped)| {
                    let shape = if is_glass.contains(&i) {
                        clipped.shape.clone()
                    } else {
                        without_callbacks(&clipped.shape)?
                    };
                    Some(ClippedShape {
                        shape,
                        ..clipped.clone()
                    })
                })
                .collect();
            let mut jobs = ctx.tessellate(shapes, pixels_per_point);
            jobs.retain_mut(|job| match &mut job.primitive {
                Primitive::Mesh(mesh) => {
                    find_texture(&mut mesh.texture_id, &self.shared, &self.replay)
                }
                _ => true,
            });

            let mut encoder = self.device.create_command_encoder(&Default::default());
            let extra =
                self.replay
                    .update_buffers(&self.device, &self.queue, &mut encoder, &jobs, &screen);
            {
                let load = if batch == 0 {
                    let [r, g, b, _] = background.to_opaque().to_array().map(|c| c as f64 / 255.0);
                    wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a: 1.0 })
                } else {
                    wgpu::LoadOp::Load
                };
                let mut pass =
                    begin_pass(&mut encoder, &targets.scene_view, load).forget_lifetime();
                self.replay.render(&mut pass, &jobs, &screen);
            }
            targets.captures[batch as usize].fill(&mut encoder, &targets.scene, &self.pipelines);
            self.queue
                .submit(extra.into_iter().chain([encoder.finish()]));
        }
    }
}

/// Point a mesh to the same texture in `replay`, and return whether there is one.
fn find_texture(
    id: &mut TextureId,
    shared: &HashMap<TextureId, TextureId>,
    replay: &Renderer,
) -> bool {
    if let TextureId::User(_) = id {
        // Both renderers number these from zero, so the same id can be another picture.
        let Some(&own) = shared.get(id) else {
            return false;
        };
        *id = own;
    }
    replay.texture(id).is_some()
}

/// egui's bounds for a text without any visible letters end up covering the whole window, which would
/// put all glass a layer higher.
fn bounds(shape: &Shape) -> Rect {
    match shape {
        Shape::Text(text) if !text.galley.mesh_bounds.is_positive() => Rect::NOTHING,
        Shape::Vec(shapes) => shapes.iter().map(bounds).fold(Rect::NOTHING, |a, b| a | b),
        shape => shape.visual_bounding_rect(),
    }
}

/// Other callbacks expect resources from the app's renderer, so they can't be replayed.
fn without_callbacks(shape: &Shape) -> Option<Shape> {
    match shape {
        Shape::Callback(_) | Shape::Noop => None,
        Shape::Vec(shapes) => Some(Shape::Vec(
            shapes.iter().filter_map(without_callbacks).collect(),
        )),
        shape => Some(shape.clone()),
    }
}

fn begin_pass<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPass<'a> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("ferriglass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            ops: wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            },
            depth_slice: None,
        })],
        ..Default::default()
    })
}

impl Placed {
    /// Where the background is flipped, in points on screen.
    fn mirror(&self) -> Option<f32> {
        let Pending { rect, glass, .. } = &self.pending;
        let x = glass.mirror?;
        Some(self.rect.left() + (x - rect.left()) * self.scale)
    }

    /// Field order matches `Glass` in the shader.
    fn uniform(&self, screen: [u32; 2], pixels_per_point: f32) -> [f32; UNIFORM_FLOATS] {
        let Pending {
            radius,
            glass,
            opacity,
            parts,
            ..
        } = &self.pending;
        let m = &glass.material;
        let mirror = self.mirror();
        let px = pixels_per_point * self.scale;
        let center = self.rect.center() * pixels_per_point;
        let half = self.rect.size() * pixels_per_point / 2.0;
        let radius = radius * px;
        let [r, g, b, a] = glass
            .flat
            .unwrap_or(m.tint)
            .to_srgba_unmultiplied()
            .map(|c| c as f32 / 255.0);
        let mut uniform = [0.0; UNIFORM_FLOATS];
        uniform[..PARTS_AT].copy_from_slice(&[
            screen[0] as f32,
            screen[1] as f32,
            center.x,
            center.y,
            half.x,
            half.y,
            m.shadow_blur * 1.5 * px + 1.0,
            radius,
            r,
            g,
            b,
            a,
            m.blur * px,
            m.refraction * px,
            // A bevel wider than the corner would show a crease along the diagonal.
            (m.bevel * px).min(radius.max(2.0)),
            m.dispersion,
            m.saturation,
            m.highlight,
            m.shadow,
            m.shadow_blur * px,
            *opacity,
            px,
            m.luma[0],
            m.luma[1],
            mirror.unwrap_or(0.0) * pixels_per_point,
            if mirror.is_some() { 1.0 } else { 0.0 },
            glass.fade * px,
            glass.blend * px,
            f32::from_bits(parts.len() as u32),
            f32::from_bits(glass.flat.is_some().into()),
            0.0,
            0.0,
        ]);
        let slots = uniform[PARTS_AT..].chunks_mut(PART_FLOATS);
        for (&(rect, radius), slot) in parts.iter().zip(slots) {
            let from_corner = (rect.center() - self.pending.rect.min) * self.scale;
            let center = (self.rect.min + from_corner) * pixels_per_point;
            let half = rect.size() * px / 2.0;
            slot[..5].copy_from_slice(&[center.x, center.y, half.x, half.y, radius * px]);
        }
        uniform
    }
}

impl Targets {
    fn new(device: &wgpu::Device, size: [u32; 2]) -> Self {
        let scene = texture(
            device,
            size,
            1,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        Self {
            size,
            scene_view: scene.create_view(&Default::default()),
            scene,
            captures: Vec::new(),
        }
    }
}

impl Capture {
    fn new(device: &wgpu::Device, pipelines: &Pipelines, size: [u32; 2]) -> Self {
        let mips = (size[0].min(size[1]).ilog2() + 1).min(MAX_MIPS);
        let texture = texture(
            device,
            size,
            mips,
            wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST,
        );
        let mip = |level| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                base_mip_level: level,
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        let steps = (1..mips)
            .map(|level| {
                let source = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("ferriglass halve"),
                    layout: &pipelines.halve_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(&mip(level - 1)),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&pipelines.sampler),
                        },
                    ],
                });
                (source, mip(level))
            })
            .collect();
        Self {
            view: texture.create_view(&Default::default()),
            texture,
            steps,
        }
    }

    fn fill(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        scene: &wgpu::Texture,
        pipelines: &Pipelines,
    ) {
        encoder.copy_texture_to_texture(
            scene.as_image_copy(),
            self.texture.as_image_copy(),
            scene.size(),
        );
        for (source, target) in &self.steps {
            let mut pass = begin_pass(encoder, target, wgpu::LoadOp::Clear(wgpu::Color::BLACK));
            pass.set_pipeline(&pipelines.halve);
            pass.set_bind_group(0, source, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

fn texture(
    device: &wgpu::Device,
    size: [u32; 2],
    mip_level_count: u32,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("ferriglass"),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: SCENE_FORMAT,
        usage,
        view_formats: &[],
    })
}

impl Pipelines {
    fn new(device: &wgpu::Device, target: wgpu::TextureFormat, options: RendererOptions) -> Self {
        let module = device.create_shader_module(wgpu::include_wgsl!("glass.wgsl"));
        let texture_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let sampler_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        };
        let glass_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ferriglass"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: NonZeroU64::new((UNIFORM_FLOATS * 4) as u64),
                    },
                    count: None,
                },
                texture_entry(1),
                sampler_entry(2),
            ],
        });
        let halve_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ferriglass halve"),
            entries: &[texture_entry(0), sampler_entry(1)],
        });

        let pipeline = |layout: &wgpu::BindGroupLayout,
                        entries: [&str; 2],
                        format: wgpu::TextureFormat,
                        options: RendererOptions| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("ferriglass"),
                bind_group_layouts: &[Some(layout)],
                immediate_size: 0,
            });
            let glass = entries[0] == "vs_glass";
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entries[1]),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(entries[0]),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState {
                    topology: if glass {
                        wgpu::PrimitiveTopology::TriangleStrip
                    } else {
                        wgpu::PrimitiveTopology::TriangleList
                    },
                    ..Default::default()
                },
                depth_stencil: options
                    .depth_stencil_format
                    .map(|format| wgpu::DepthStencilState {
                        format,
                        depth_write_enabled: Some(false),
                        depth_compare: Some(wgpu::CompareFunction::Always),
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                multisample: wgpu::MultisampleState {
                    count: options.msaa_samples.max(1),
                    ..Default::default()
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(entries[1]),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: glass.then_some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let plain = RendererOptions {
            msaa_samples: 1,
            depth_stencil_format: None,
            ..options
        };
        let fragment = if target.is_srgb() {
            "fs_glass_srgb"
        } else {
            "fs_glass"
        };
        Self {
            glass: pipeline(&glass_layout, ["vs_glass", fragment], target, options),
            glass_offscreen: pipeline(&glass_layout, ["vs_glass", "fs_glass"], SCENE_FORMAT, plain),
            halve: pipeline(&halve_layout, ["vs_full", "fs_halve"], SCENE_FORMAT, plain),
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("ferriglass"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            glass_layout,
            halve_layout,
        }
    }

    fn bind_glass(
        &self,
        device: &wgpu::Device,
        uniforms: &wgpu::Buffer,
        backdrop: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ferriglass"),
            layout: &self.glass_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: uniforms,
                        offset: 0,
                        size: NonZeroU64::new((UNIFORM_FLOATS * 4) as u64),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(backdrop),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{FontId, pos2};

    #[test]
    fn invisible_text_covers_nothing() {
        let ctx = Context::default();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let text = |text: &str| {
                let font = FontId::proportional(14.0);
                let galley = ui
                    .painter()
                    .layout_no_wrap(text.into(), font, Color32::WHITE);
                Shape::galley(pos2(10.0, 10.0), galley, Color32::WHITE)
            };
            let window = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
            for invisible in ["", " "] {
                assert!(!bounds(&text(invisible)).intersect(window).is_positive());
            }
            let both = bounds(&Shape::Vec(vec![text(""), text("Ferris")]));
            assert!(both.is_finite() && both.is_positive());
        });
        output.textures_delta.clear();
    }
}
