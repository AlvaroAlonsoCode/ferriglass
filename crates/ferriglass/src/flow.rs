use egui::{
    Align, AsIdSalt, Event, Id, IdSalt, InnerResponse, Key, Layout, Rect, Ui, UiBuilder, Vec2,
    emath::easing::cubic_out, lerp,
};

use crate::{GlassContainer, GlassTheme, Material, render::MAX_PARTS};

/// Glass shapes that flow from one step of a task into the next.
///
/// Each shape has a name. When the step changes, those that stay move to their new place, new ones come
/// out of another shape, and those that are no longer added go back into one. Within a step they follow
/// their rectangles at once.
///
/// ```no_run
/// # use ferriglass::{GlassFlow, components::button::Button};
/// # use egui::{Rect, Ui, pos2, vec2};
/// fn ui(ui: &mut Ui, open: &mut bool) {
///     let was_open = *open;
///     let center = ui.max_rect().center();
///     GlassFlow::new("greeting", was_open).show(ui, |flow| {
///         let size = if was_open { vec2(240.0, 120.0) } else { vec2(90.0, 40.0) };
///         flow.shape("main", Rect::from_center_size(center, size)).show(|ui| {
///             if was_open {
///                 ui.label("Hello");
///             } else if ui.add(Button::new("Open").ghost().min_size(size)).clicked() {
///                 *open = true;
///             }
///         });
///         if was_open {
///             let below = Rect::from_center_size(center + vec2(0.0, 92.0), vec2(40.0, 40.0));
///             flow.shape("close", below).show(|ui| {
///                 let close = Button::icon("✖", "Close").ghost();
///                 if ui.add(close.min_size(below.size())).clicked() {
///                     *open = false;
///                 }
///             });
///         }
///     });
/// }
/// ```
///
/// Read the step once, before you build the shapes, as above. A click changes it halfway through, and
/// then one frame would mix both steps.
#[derive(Clone, Copy, Debug)]
#[must_use = "call show"]
pub struct GlassFlow {
    name: IdSalt,
    step: IdSalt,
    material: Option<Material>,
    stretch: f32,
    time: f32,
}

/// How far a focus ring reaches, with some room to spare.
const FOCUS_RING: f32 = 4.0;

/// A shape as it was painted, relative to the corner of the `Ui` so that it scrolls along.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    name: IdSalt,
    from: Option<IdSalt>,
    content: Option<IdSalt>,
    /// How much of the content could be seen.
    opacity: f32,
    rect: Rect,
    radius: f32,
}

#[derive(Clone, Debug)]
struct Memory {
    step: IdSalt,
    since: f64,
    /// The shapes when this step began, and how loose the glass was.
    start: Vec<Drawn>,
    start_stretch: f32,
    /// The same for the last pass.
    drawn: Vec<Drawn>,
    stretch: f32,
    /// The key that may have led to this step is still down.
    key_held: bool,
    pass: u64,
}

impl GlassFlow {
    /// `name` tells this flow apart from others in the same `Ui`. The glass moves when `step` changes,
    /// which can be an enum, a `bool` or a tuple of both.
    pub fn new(name: impl AsIdSalt, step: impl AsIdSalt) -> Self {
        Self {
            name: IdSalt::new(name),
            step: IdSalt::new(step),
            material: None,
            stretch: 28.0,
            time: 5.0,
        }
    }

    /// All shapes share it. By default they look like a control: glass, or flat on a page or a card.
    /// `GlassMaterials::panel` suits shapes with more text on them.
    pub fn material(mut self, material: Material) -> Self {
        self.material = Some(material);
        self
    }

    /// How far the glass stretches before a drop breaks off.
    pub fn stretch(mut self, stretch: f32) -> Self {
        self.stretch = stretch;
        self
    }

    /// How long a move takes, as a multiple of egui's `animation_time`. That way nothing moves for people
    /// who turned animations off.
    pub fn time(mut self, time: f32) -> Self {
        self.time = time;
        self
    }

    /// Run `content`, which adds the shapes, and put the glass behind them. It takes no room in `ui`, so
    /// allocate that first if something comes after it.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        content: impl FnOnce(&mut FlowUi<'_>) -> R,
    ) -> InnerResponse<R> {
        let id = ui.scope_id().with(("glass flow", self.name));
        let now = ui.input(|i| i.time);
        let pass = ui.ctx().cumulative_pass_nr();
        let origin = ui.max_rect().min.to_vec2();

        let last = ui.data(|d| d.get_temp::<Memory>(id));
        // One that wasn't on screen starts afresh.
        let mut memory = match last.filter(|last| pass <= last.pass + 1) {
            Some(mut last) if last.step != self.step => {
                last.step = self.step;
                last.since = now;
                last.start = std::mem::take(&mut last.drawn);
                last.start_stretch = last.stretch;
                last.key_held = true;
                last
            }
            Some(last) => last,
            None => Memory {
                step: self.step,
                since: f64::NEG_INFINITY,
                start: Vec::new(),
                start_stretch: 0.0,
                drawn: Vec::new(),
                stretch: 0.0,
                key_held: false,
                pass,
            },
        };
        if memory.key_held {
            memory.key_held = ignore_repeats(ui);
        }
        let duration = f64::from(ui.style().animation_time * self.time);
        let progress = if duration > 0.0 {
            cubic_out(((now - memory.since) / duration).clamp(0.0, 1.0) as f32)
        } else {
            1.0
        };

        // Loose while it moves, and apart at rest so that every shape is round again.
        let bump = self.stretch * (4.0 * progress * (1.0 - progress)).sqrt();
        let stretch = bump.max(memory.start_stretch * (1.0 - progress));
        let glass = match self.material {
            Some(material) => GlassContainer::new(material),
            None => GlassContainer::control(ui),
        };
        // Not in `ui` itself, which would leave a gap before the next widget.
        let mut above = ui.new_child(UiBuilder::new().max_rect(ui.max_rect()));
        let result = glass.spacing(stretch).show(&mut above, |ui, glass| {
            let mut flow = FlowUi {
                ui,
                id,
                progress,
                origin,
                start: &memory.start,
                targets: Vec::new(),
                drawn: Vec::new(),
            };
            let result = content(&mut flow);
            flow.add_leaving();
            for shape in &flow.drawn {
                glass.add(shape.rect.translate(origin), shape.radius);
            }
            let drawn = flow.drawn;
            (result, drawn)
        });
        let (inner, drawn) = result.inner;

        memory.drawn = drawn;
        memory.stretch = stretch;
        memory.pass = pass;
        ui.data_mut(|d| d.insert_temp(id, memory));
        if progress < 1.0 {
            ui.ctx().request_repaint();
        }
        InnerResponse::new(inner, result.response)
    }
}

/// Adds shapes to a [`GlassFlow`].
pub struct FlowUi<'u> {
    pub ui: &'u mut Ui,
    id: Id,
    progress: f32,
    origin: Vec2,
    start: &'u [Drawn],
    /// Where the shapes of this step end up.
    targets: Vec<Drawn>,
    drawn: Vec<Drawn>,
}

impl<'u> FlowUi<'u> {
    /// Add the shape that ends up at `rect`. `name` is what connects it to the last step. There is room
    /// for 16, including those on their way out.
    pub fn shape(&mut self, name: impl AsIdSalt, rect: Rect) -> FlowShape<'_, 'u> {
        FlowShape {
            name: IdSalt::new(name),
            from: None,
            content: None,
            rect,
            radius: None,
            flow: self,
        }
    }

    /// From 0, when the step has just changed, to 1, when everything is in place.
    pub fn progress(&self) -> f32 {
        self.progress
    }

    /// Shapes that this step doesn't have go back into one that it does.
    fn add_leaving(&mut self) {
        if self.progress >= 1.0 {
            return;
        }
        for start in self.start {
            let stays = self.targets.iter().any(|shape| shape.name == start.name);
            if stays || self.drawn.len() >= MAX_PARTS {
                continue;
            }
            if let Some(into) = source(&self.targets, start) {
                let end = hidden_in(into, start.rect);
                self.drawn.push(Drawn {
                    rect: start.rect.lerp_towards(&end, self.progress),
                    opacity: 0.0,
                    ..*start
                });
            }
        }
    }
}

/// One shape of a [`GlassFlow`].
#[must_use = "call show"]
pub struct FlowShape<'f, 'u> {
    flow: &'f mut FlowUi<'u>,
    name: IdSalt,
    from: Option<IdSalt>,
    content: Option<IdSalt>,
    rect: Rect,
    radius: Option<f32>,
}

impl FlowShape<'_, '_> {
    /// The shape it comes out of and goes back into. By default that's the nearest one.
    pub fn from(mut self, name: impl AsIdSalt) -> Self {
        self.from = Some(IdSalt::new(name));
        self
    }

    /// Clamped to half of the shorter side, so a large value gives a capsule. By default it's that of a
    /// dialog, which makes everything small a capsule.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Says what is on the shape. Content fades in after every step, unless this was the same before it.
    pub fn content(mut self, content: impl AsIdSalt) -> Self {
        self.content = Some(IdSalt::new(content));
        self
    }

    /// Lay out `content` in the middle of the shape, cut off where there is no glass yet.
    pub fn show<R>(self, content: impl FnOnce(&mut Ui) -> R) -> R {
        let flow = self.flow;
        let radius = self
            .radius
            .unwrap_or_else(|| GlassTheme::get(flow.ui.ctx()).radius.modal);
        let target = Drawn {
            name: self.name,
            from: self.from,
            content: self.content,
            opacity: 1.0,
            rect: self.rect.translate(-flow.origin),
            radius: radius.min(self.rect.size().min_elem() / 2.0).max(0.0),
        };
        let stayed = flow.start.iter().find(|shape| shape.name == target.name);
        let start = match stayed {
            Some(start) => *start,
            None => {
                let rect = source(flow.start, &target)
                    .map_or(target.rect, |from| hidden_in(from, target.rect));
                Drawn { rect, ..target }
            }
        };
        let same = |start: &Drawn| start.content.is_some() && start.content == self.content;
        let seen = stayed
            .filter(|start| same(start))
            .map_or(0.0, |s| s.opacity);
        let now = Drawn {
            rect: start.rect.lerp_towards(&target.rect, flow.progress),
            radius: lerp(start.radius..=target.radius, flow.progress),
            opacity: lerp(seen..=1.0, flow.progress.powi(2)),
            ..target
        };
        flow.targets.push(target);
        flow.drawn.push(now);

        let rect = now.rect.translate(flow.origin);
        let builder = UiBuilder::new()
            // The same in every step, so the keyboard focus stays on what takes a button's place.
            .scope_id(flow.id.with(self.name))
            .max_rect(Rect::from_center_size(rect.center(), self.rect.size()))
            .layout(Layout::top_down(Align::Center));
        let mut ui = flow.ui.new_child(builder);
        // At rest there is room for the focus ring, which goes around a button.
        let ring = if flow.progress < 1.0 { 0.0 } else { FOCUS_RING };
        ui.shrink_clip_rect(rect.expand(ring));
        ui.multiply_opacity(now.opacity);
        content(&mut ui)
    }
}

/// egui takes every repeat of Enter or Space for a click. The button that takes a clicked one's place has
/// the focus, so holding the key would run through all steps. Returns whether one is still down.
fn ignore_repeats(ui: &Ui) -> bool {
    let is_click = |key: &Key| matches!(key, Key::Enter | Key::Space);
    ui.input_mut(|i| {
        i.events.retain(
            |event| !matches!(event, Event::Key { key, repeat: true, .. } if is_click(key)),
        );
        i.keys_down.iter().any(is_click)
    })
}

/// The shape that another one comes out of or goes into: the one it asks for, or else the nearest.
fn source<'a>(shapes: &'a [Drawn], shape: &Drawn) -> Option<&'a Drawn> {
    let others = || shapes.iter().filter(|other| other.name != shape.name);
    let wanted = others().find(|other| Some(other.name) == shape.from);
    let distance = |other: &Drawn| other.rect.distance_sq_to_pos(shape.rect.center());
    wanted.or_else(|| others().min_by(|a, b| distance(a).total_cmp(&distance(b))))
}

/// Small enough that a shape of this size can't be told apart from the one that covers it.
fn hidden_in(cover: &Drawn, rect: Rect) -> Rect {
    Rect::from_center_size(cover.rect.center(), rect.size().min(cover.rect.size()))
}
