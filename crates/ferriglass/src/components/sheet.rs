use egui::{Align2, Context, Frame, Id, Modal, RichText, ScrollArea, Ui, WidgetText, vec2};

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
    dismissible: bool,
}

impl<'a> Sheet<'a> {
    pub fn new(open: &'a mut bool, title: impl Into<String>) -> Self {
        Self {
            open,
            title: title.into(),
            description: None,
            side: SheetSide::default(),
            width: 320.0,
            dismissible: true,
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

    /// Pass `false` when there is something typed that a click outside would lose. Escape still
    /// closes it.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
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
                        // egui fades to its own window colour, which looks grey on glass.
                        ui.spacing_mut().scroll.fade.strength = 0.0;
                        ScrollArea::vertical()
                            .auto_shrink(false)
                            .show(ui, content)
                            .inner
                    })
                    .inner
            });
        // Checked before `should_close`, which counts a click outside too.
        let clicked_outside = modal.backdrop_response.clicked();
        if (self.dismissible || !clicked_outside) && modal.should_close() {
            *self.open = false;
        }
        Some(modal.inner)
    }
}
