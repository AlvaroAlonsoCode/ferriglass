//! Pieces that several components share. They are public because a component copied into an app
//! still needs them.

use egui::{
    Area, Color32, Context, Frame, Id, InnerResponse, Margin, Modal, Popup, Rect, Response,
    RichText, ScrollArea, Shadow, Stroke, StrokeKind, Ui, WidgetText, emath::easing::cubic_out,
    epaint::RectShape, layers::ShapeIdx, lerp,
};

use crate::{Glass, GlassTheme};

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

/// The background of a control that isn't typed in: glass over the page, and flat on a surface.
pub fn capsule(ui: &Ui, response: &Response, rect: Rect) {
    let colors = GlassTheme::colors(ui);
    let radius = rect.height() / 2.0;
    let hover = ui
        .ctx()
        .animate_bool(response.id.with("hover"), response.hovered());
    let press = ui.ctx().animate_bool(
        response.id.with("press"),
        response.is_pointer_button_down_on(),
    );
    let light = 0.5 * hover + 0.5 * press;
    if Glass::is_under(ui) {
        let fill = colors.fill.gamma_multiply(1.0 + light);
        ui.painter().rect_filled(rect, radius, fill);
    } else {
        Glass::new(colors.glass.control)
            .radius(radius)
            .paint(ui.painter(), rect);
        let fill = colors.fill.gamma_multiply(light);
        ui.painter().rect_filled(rect, radius, fill);
    }
    if response.has_focus() {
        focus_ring(ui, rect, radius, StrokeKind::Inside);
    }
}

/// Content that belongs together: frosted over the page, and a faint fill on another surface, where
/// frosting wouldn't show.
pub fn group<R>(
    ui: &mut Ui,
    margin: impl Into<Margin>,
    content: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let colors = GlassTheme::colors(ui);
    let theme = GlassTheme::get(ui.ctx());
    let radius = theme.radius.card;
    let result = if Glass::is_under(ui) {
        Frame::NONE
            .fill(colors.fill.gamma_multiply(0.35))
            .corner_radius(radius)
            .inner_margin(margin)
            .show(ui, content)
    } else {
        Glass::new(colors.material.surface)
            .radius(radius)
            .inner_margin(margin)
            .show(ui, content)
    };
    if theme.increase_contrast {
        let edge = Stroke::new(1.0, colors.separator);
        let rect = result.response.rect;
        ui.painter()
            .rect_stroke(rect, radius, edge, StrokeKind::Inside);
    }
    result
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
