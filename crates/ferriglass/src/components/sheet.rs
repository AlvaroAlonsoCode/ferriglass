use egui::{Align2, Context, Frame, Id, Modal, RichText, Ui, WidgetText, vec2};

use crate::{Glass, GlassTheme};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetSide {
    Left,
    #[default]
    Right,
}

/// A panel that slides in over the page from one side. Escape or a click outside closes it.
#[must_use = "call show"]
pub struct Sheet<'a> {
    open: &'a mut bool,
    title: String,
    description: Option<WidgetText>,
    side: SheetSide,
    width: f32,
}

impl<'a> Sheet<'a> {
    pub fn new(open: &'a mut bool, title: impl Into<String>) -> Self {
        Self {
            open,
            title: title.into(),
            description: None,
            side: SheetSide::default(),
            width: 320.0,
        }
    }

    pub fn description(mut self, description: impl Into<WidgetText>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Call it every frame, also while closed, so it can slide. Returns `None` once it's gone.
    /// Call `ui.close()` inside to close it.
    pub fn show<R>(self, ctx: &Context, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        const MARGIN: f32 = 12.0;
        let id = Id::unique(("ferriglass sheet", &self.title));
        let shown = ctx.animate_bool_responsive(id, *self.open);
        if shown <= 0.0 {
            return None;
        }
        let theme = GlassTheme::get(ctx);
        let dark = ctx.global_style().visuals.dark_mode;
        let padding = theme.padding * 1.2;
        let hidden = (1.0 - shown) * (self.width + 2.0 * MARGIN);
        let (align, offset) = match self.side {
            SheetSide::Left => (Align2::LEFT_TOP, MARGIN - hidden),
            SheetSide::Right => (Align2::RIGHT_TOP, hidden - MARGIN),
        };
        let area = Modal::default_area(id)
            .accessible_name(self.title.clone())
            .constrain(false)
            .anchor(align, vec2(offset, MARGIN));
        let modal = Modal::new(id)
            .area(area)
            .frame(Frame::NONE)
            .backdrop_color(theme.palette(dark).scrim.gamma_multiply(shown))
            .show(ctx, |ui| {
                let colors = GlassTheme::colors(ui);
                let height = ui.ctx().content_rect().height() - 2.0 * (MARGIN + padding);
                Glass::new(colors.thick)
                    .radius(theme.radius * 1.4)
                    .inner_margin(padding)
                    .show(ui, |ui| {
                        ui.set_width(self.width - 2.0 * padding);
                        ui.set_height(height);
                        ui.label(RichText::new(self.title).size(19.0).strong());
                        if let Some(description) = self.description {
                            ui.label(description.color(colors.muted));
                        }
                        ui.add_space(14.0);
                        content(ui)
                    })
                    .inner
            });
        if modal.should_close() {
            *self.open = false;
        }
        Some(modal.inner)
    }
}
