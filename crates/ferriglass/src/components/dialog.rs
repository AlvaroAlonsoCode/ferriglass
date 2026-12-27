use egui::{Context, Frame, Id, Modal, RichText, ScrollArea, Ui, WidgetText};

use crate::{Glass, GlassTheme};

/// Kept free around a tall dialog.
const EDGE: f32 = 12.0;
const MIN_CONTENT: f32 = 48.0;

/// A modal glass dialog. Content that doesn't fit scrolls. Escape or a click outside closes it.
#[must_use = "call show"]
pub struct Dialog<'a> {
    open: &'a mut bool,
    title: String,
    description: Option<WidgetText>,
    width: f32,
    dismissible: bool,
}

impl<'a> Dialog<'a> {
    pub fn new(open: &'a mut bool, title: impl Into<String>) -> Self {
        Self {
            open,
            title: title.into(),
            description: None,
            width: 320.0,
            dismissible: true,
        }
    }

    pub fn description(mut self, description: impl Into<WidgetText>) -> Self {
        self.description = Some(description.into());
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

    /// Returns `None` while the dialog is closed. Call `ui.close()` inside to close it.
    pub fn show<R>(self, ctx: &Context, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        if !*self.open {
            return None;
        }
        let theme = GlassTheme::get(ctx);
        let id = Id::unique(("ferriglass dialog", &self.title));
        let dark = ctx.global_style().visuals.dark_mode;
        let modal = Modal::new(id)
            .area(Modal::default_area(id).accessible_name(self.title.clone()))
            .frame(Frame::NONE)
            .backdrop_color(theme.palette(dark).scrim)
            .show(ctx, |ui| {
                let colors = GlassTheme::colors(ui);
                let height = ui.ctx().content_rect().height() - 2.0 * (EDGE + theme.padding * 1.2);
                Glass::new(colors.thick)
                    .radius(theme.radius * 1.4)
                    .inner_margin(theme.padding * 1.2)
                    .show(ui, |ui| {
                        ui.set_width(self.width);
                        ui.label(RichText::new(self.title).size(19.0).strong());
                        if let Some(description) = self.description {
                            ui.label(description.color(colors.muted));
                        }
                        ui.add_space(14.0);
                        // egui fades to its own window colour, which looks grey on glass.
                        ui.spacing_mut().scroll.fade.strength = 0.0;
                        let height = height - ui.min_rect().height();
                        ScrollArea::vertical()
                            .max_height(height.max(MIN_CONTENT))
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
