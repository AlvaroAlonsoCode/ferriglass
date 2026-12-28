//! Textures that an app registers itself, such as a 3D view.

mod common;

use egui::{Color32, Rect, TextureId, Theme, pos2, vec2};
use egui_kittest::Harness;
use ferriglass::{
    Glass, GlassContainer, GlassTheme, Ground,
    egui_wgpu::{RenderState, wgpu},
    share_texture, unshare_texture,
};

const FILTER: wgpu::FilterMode = wgpu::FilterMode::Linear;

/// Filled with one colour and registered with the app's renderer.
fn texture(state: &RenderState, color: Color32) -> (TextureId, wgpu::TextureView) {
    let size = wgpu::Extent3d {
        width: 1,
        height: 1,
        depth_or_array_layers: 1,
    };
    let texture = state.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let layout = wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(4),
        rows_per_image: None,
    };
    let pixel = color.to_array();
    state
        .queue
        .write_texture(texture.as_image_copy(), &pixel, layout, size);
    let view = texture.create_view(&Default::default());
    let mut renderer = state.renderer.write();
    let id = renderer.register_native_texture(&state.device, &view, FILTER);
    (id, view)
}

#[test]
fn shared_textures_show_through_the_glass() {
    let state = common::render_state();
    let (red, red_view) = texture(&state, Color32::RED);
    let (blue, blue_view) = texture(&state, Color32::BLUE);
    let mut harness: Harness<'_, TextureId> =
        common::builder_with(state, [120.0, 120.0], Theme::Dark).build_ui_state(
            |ui, id| {
                let all = ui.ctx().content_rect();
                let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                ui.painter().image(*id, all, whole, Color32::WHITE);
                let material = GlassTheme::colors(ui)
                    .glass
                    .clear
                    .with_tint(Color32::TRANSPARENT);
                let rect = Rect::from_center_size(all.center(), vec2(60.0, 60.0));
                Glass::new(material).paint(ui.painter(), rect);
            },
            blue,
        );
    // Which of red and blue is seen in the middle of the glass
    let look = |harness: &mut Harness<'_, TextureId>, id| {
        *harness.state_mut() = id;
        harness.run_steps(2);
        let [r, _, b, _] = harness.render().expect("render").get_pixel(120, 120).0;
        (r > 150, b > 150)
    };
    let nothing = (false, false);
    assert_eq!(look(&mut harness, blue), nothing);

    // The first one shared gets the number that red has in the app.
    share_texture(&harness.ctx, blue, &blue_view, FILTER);
    assert_eq!(look(&mut harness, blue), (false, true));
    assert_eq!(look(&mut harness, red), nothing);

    share_texture(&harness.ctx, red, &red_view, FILTER);
    assert_eq!(look(&mut harness, red), (true, false));
    share_texture(&harness.ctx, red, &blue_view, FILTER);
    assert_eq!(look(&mut harness, red), (false, true));

    unshare_texture(&harness.ctx, blue);
    assert_eq!(look(&mut harness, blue), nothing);
    assert_eq!(look(&mut harness, red), (false, true));
}

/// A capture doesn't have it, so flat shapes must not use one.
#[test]
fn unshared_textures_show_through_flat_shapes() {
    let state = common::render_state();
    let (blue, _view) = texture(&state, Color32::BLUE);
    let mut harness: Harness<'_> = common::builder_with(state, [120.0, 120.0], Theme::Dark)
        .build_ui(move |ui| {
            let all = ui.ctx().content_rect();
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            ui.painter().image(blue, all, whole, Color32::WHITE);
            Ground::Page.scope(ui, |ui| {
                let mut glass = GlassContainer::control(ui).spacing(4.0);
                let rect = Rect::from_center_size(all.center(), vec2(60.0, 60.0));
                glass.add(rect, 20.0);
                glass.add(rect.translate(vec2(20.0, 0.0)), 20.0);
                glass.paint(ui.painter());
            });
        });
    harness.run_steps(2);
    let image = harness.render().expect("render");
    let [r, _, b, _] = image.get_pixel(120, 120).0;
    assert!(b > 150, "the picture is gone: {b}");
    assert!(r > 0, "nothing was painted over it");
}
