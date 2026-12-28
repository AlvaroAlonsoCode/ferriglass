//! Pieces that several components share. They are public because a component copied into an app
//! still needs them.

use egui::{
    Area, Color32, Context, Frame, Id, InnerResponse, Margin, Modal, Painter, Popup, Rect,
    Response, RichText, ScrollArea, Shadow, Stroke, StrokeKind, Ui, WidgetText,
    emath::easing::cubic_out, epaint::RectShape, layers::ShapeIdx, lerp,
};

use crate::{Glass, GlassTheme, Ground, Material};

/// Shows that a control has the keyboard focus. Use [`StrokeKind::Inside`] where a panel would cut
/// off a ring around the control.
pub fn focus_ring(ui: &Ui, rect: Rect, radius: f32, kind: StrokeKind) {
    let stroke = Stroke::new(2.0, GlassTheme::colors(ui).accent);
    ui.painter().rect_stroke(rect, radius, stroke, kind);
}

/// The box of something people type or pick in, with its hover and focus states. `background` is a
/// shape added before the text.
pub fn field(ui: &Ui, background: ShapeIdx, response: &Response, radius: f32) {
    let colors = GlassTheme::colors(ui);
    let hover = ui
        .ctx()
        .animate_bool(response.id.with("hover"), response.hovered());
    let edge = colors.outline.lerp_to_gamma(colors.text, hover);
    let outline = Stroke::new(1.0 + 0.5 * hover, edge);
    let rect = response.rect;
    let shape = RectShape::new(rect, radius, colors.field, outline, StrokeKind::Inside);
    ui.painter().set(background, shape);
    if response.has_focus() {
        focus_ring(ui, rect, radius, StrokeKind::Outside);
    }
}

/// How much a control is hovered and pressed, from 0 to 1.
pub fn states(response: &Response) -> (f32, f32) {
    let (ctx, id) = (&response.ctx, response.id);
    let hover = ctx.animate_bool(id.with("hover"), response.hovered());
    let pressed = response.is_pointer_button_down_on();
    (hover, ctx.animate_bool(id.with("press"), pressed))
}

/// The background of a control or a group. It looks at the [`Ground`] it lies on, so that glass only
/// goes where something floats. Use [`Glass`] for what is always glass, such as a menu.
#[derive(Clone, Copy, Debug)]
#[must_use = "call show or paint"]
pub struct Plate {
    glass: Glass,
    accent: Option<Color32>,
    hover: f32,
    press: f32,
    edge: Option<Stroke>,
    radius: f32,
}

impl Plate {
    /// For a button, a bar and anything else people press: glass on open ground, and otherwise flat.
    /// It's a capsule by default.
    pub fn control(ui: &Ui) -> Self {
        let colors = GlassTheme::colors(ui);
        let flat = Ground::of(ui) != Ground::Open;
        let plate = Self::new(colors.glass.control, flat.then_some(colors.fill));
        plate.radius(f32::INFINITY)
    }

    /// For content that belongs together: frosted, and a faint fill on another surface, where frosting
    /// wouldn't show.
    pub fn group(ui: &Ui) -> Self {
        let colors = GlassTheme::colors(ui);
        let theme = GlassTheme::get(ui.ctx());
        let flat = Ground::of(ui) == Ground::Surface;
        let fill = colors.fill.gamma_multiply(0.35);
        let mut plate = Self::new(colors.material.surface, flat.then_some(fill));
        if theme.increase_contrast {
            plate.edge = Some(Stroke::new(1.0, colors.separator));
        }
        plate.radius(theme.radius.card)
    }

    fn new(material: Material, flat: Option<Color32>) -> Self {
        let mut glass = Glass::new(material);
        glass.flat = flat;
        Self {
            glass,
            accent: None,
            hover: 0.0,
            press: 0.0,
            edge: None,
            radius: 0.0,
        }
    }

    /// Coloured, for the main action or a destructive one.
    pub fn accent(mut self, color: Color32) -> Self {
        self.accent = Some(color);
        self
    }

    /// Clamped to half of the shorter side, so a large value gives a capsule.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self.glass = self.glass.radius(radius);
        self
    }

    pub fn inner_margin(mut self, margin: impl Into<Margin>) -> Self {
        self.glass = self.glass.inner_margin(margin);
        self
    }

    /// Light up while the control is hovered or pressed.
    pub fn response(mut self, response: &Response) -> Self {
        (self.hover, self.press) = states(response);
        self
    }

    /// Paint it at `rect`, over everything painted so far.
    pub fn paint(&self, painter: &Painter, rect: Rect) {
        self.glass().paint(painter, rect);
        // A flat grey already gets stronger by itself.
        let lights_up = self.glass.flat.is_none() || self.accent.is_some();
        if lights_up && self.hover + self.press > 0.0 {
            let glow = Color32::from_white_alpha((16.0 * self.hover + 14.0 * self.press) as u8);
            painter.rect_filled(rect, self.radius_in(rect), glow);
        }
        self.paint_edge(painter, rect);
    }

    /// Lay out `content` and put this behind it.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let result = self.glass().show(ui, content);
        self.paint_edge(ui.painter(), result.response.rect);
        result
    }

    fn paint_edge(&self, painter: &Painter, rect: Rect) {
        if let Some(edge) = self.edge {
            painter.rect_stroke(rect, self.radius_in(rect), edge, StrokeKind::Inside);
        }
    }

    fn radius_in(&self, rect: Rect) -> f32 {
        self.radius.min(rect.size().min_elem() / 2.0).max(0.0)
    }

    /// With the accent and the states applied.
    pub(crate) fn glass(&self) -> Glass {
        let mut glass = self.glass;
        if let Some(fill) = &mut glass.flat {
            let light = 1.0 + 0.5 * self.hover + 0.5 * self.press;
            *fill = self.accent.unwrap_or(fill.gamma_multiply(light));
        }
        let mut material = glass.material;
        if let Some(color) = self.accent {
            material = material.accented(color);
        }
        material.highlight = (material.highlight + 0.35 * self.hover).min(1.0);
        material.blur *= 1.0 - 0.5 * self.press;
        glass.material = material;
        glass
    }
}

/// How far the popup of `trigger` has opened, from 0 to 1, for [`Glass::opening`]. Call it every
/// frame, also while the popup is closed, so that it starts again the next time.
pub fn opening(trigger: &Response) -> f32 {
    let ctx = &trigger.ctx;
    let open = Popup::is_id_open(ctx, Popup::default_response_id(trigger));
    let time = if open {
        ctx.global_style().animation_time * 2.0
    } else {
        0.0
    };
    let id = trigger.id.with("opening");
    ctx.animate_bool_with_time_and_easing(id, open, time, cubic_out)
}

/// The capsule that slides along a control. It's solid white at rest and turns to glass as `held`
/// goes from 0 to 1.
pub fn knob(ui: &Ui, rect: Rect, held: f32) {
    let radius = rect.height() / 2.0;
    if held > 0.0 {
        let white = lerp(245.0..=30.0, held) as u8;
        let mut material = GlassTheme::colors(ui)
            .glass
            .clear
            .with_tint(Color32::from_rgba_unmultiplied(255, 255, 255, white));
        material.shadow_blur = 5.0;
        material.fallback = Color32::WHITE;
        Glass::new(material)
            .radius(radius)
            .paint(ui.painter(), rect);
    } else {
        let shadow = Shadow {
            offset: [0, 1],
            blur: 5,
            spread: 0,
            color: Color32::from_black_alpha(60),
        };
        ui.painter().add(shadow.as_shape(rect, radius));
        ui.painter().rect_filled(rect, radius, Color32::WHITE);
    }
}

type Footer<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// A glass panel over a dimmed page, with a title that stays in view while the content scrolls.
#[must_use = "call show"]
pub struct ModalPanel<'a> {
    id: Id,
    title: String,
    area: Area,
    description: Option<WidgetText>,
    width: f32,
    tall: bool,
    dismissible: bool,
    shown: f32,
    footer: Option<Footer<'a>>,
}

impl<'a> ModalPanel<'a> {
    /// Kept free between the panel and the window.
    pub const MARGIN: f32 = 12.0;

    pub fn new(id: Id, title: impl Into<String>) -> Self {
        Self {
            id,
            title: title.into(),
            area: Modal::default_area(id),
            description: None,
            width: 320.0,
            tall: false,
            dismissible: true,
            shown: 1.0,
            footer: None,
        }
    }

    pub fn area(mut self, area: Area) -> Self {
        self.area = area;
        self
    }

    pub fn description(mut self, description: Option<WidgetText>) -> Self {
        self.description = description;
        self
    }

    /// Width of the content.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Fill the height of the window.
    pub fn tall(mut self) -> Self {
        self.tall = true;
        self
    }

    /// Whether a click outside closes it. Escape always does.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// How far it has opened, from 0 to 1. The page dims along with it.
    pub fn shown(mut self, shown: f32) -> Self {
        self.shown = shown;
        self
    }

    /// Stays in view beneath the content, for buttons.
    pub fn footer(mut self, footer: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.footer = Some(Box::new(footer));
        self
    }

    /// Space between the edge of the panel and its content.
    pub fn padding(theme: &GlassTheme) -> f32 {
        theme.padding * 1.2
    }

    /// Sets `open` to false when it should close.
    pub fn show<R>(self, ctx: &Context, open: &mut bool, content: impl FnOnce(&mut Ui) -> R) -> R {
        const MIN_CONTENT: f32 = 48.0;
        let theme = GlassTheme::get(ctx);
        let padding = Self::padding(&theme);
        let scrim = theme.palette(ctx.global_style().visuals.dark_mode).scrim;
        let modal = Modal::new(self.id)
            .area(self.area.accessible_name(self.title.clone()))
            .frame(Frame::NONE)
            .backdrop_color(scrim.gamma_multiply(self.shown))
            .show(ctx, |ui| {
                let colors = GlassTheme::colors(ui);
                let window = ui.ctx().content_rect().height();
                let height = window - 2.0 * (Self::MARGIN + padding);
                Glass::new(colors.glass.panel)
                    .radius(theme.radius.modal)
                    .inner_margin(padding)
                    .show(ui, |ui| {
                        ui.set_width(self.width);
                        if self.tall {
                            ui.set_height(height);
                        }
                        ui.label(RichText::new(self.title).size(theme.text.title).strong());
                        if let Some(description) = self.description {
                            ui.label(description.color(colors.muted));
                        }
                        ui.add_space(14.0);
                        // egui fades to its own window colour, which looks grey on glass.
                        ui.spacing_mut().scroll.fade.strength = 0.0;
                        // The footer comes later, so its height is from the last pass.
                        let footer_id = self.id.with("footer");
                        let below = ui.data(|d| d.get_temp::<f32>(footer_id)).unwrap_or(0.0);
                        let left = height - (ui.cursor().top() - ui.min_rect().top()) - below;
                        let output = ScrollArea::vertical()
                            .auto_shrink([!self.tall; 2])
                            .max_height(left.max(MIN_CONTENT))
                            .show(ui, content);
                        let top = ui.min_rect().bottom();
                        if let Some(footer) = self.footer {
                            // A plain question has no content to keep apart.
                            if output.content_size.y > 0.0 {
                                ui.add_space(14.0);
                            }
                            footer(ui);
                        }
                        let taken = ui.min_rect().bottom() - top;
                        if (taken - below).abs() > 0.5 {
                            ui.data_mut(|d| d.insert_temp(footer_id, taken));
                            ui.ctx().request_discard("footer of a modal changed size");
                        }
                        output.inner
                    })
                    .inner
            });
        // Checked before `should_close`, which counts a click outside too.
        let clicked_outside = modal.backdrop_response.clicked();
        if (self.dismissible || !clicked_outside) && modal.should_close() {
            *open = false;
        }
        modal.inner
    }
}
