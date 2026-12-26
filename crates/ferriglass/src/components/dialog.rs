use egui::{Context, Frame, Id, Modal, RichText, Ui, WidgetText};

use crate::{Glass, GlassTheme};

/// A modal glass dialog. Escape or a click outside closes it.
#[must_use = "call show"]
pub struct Dialog<'a> {
    open: &'a mut bool,
    title: String,
    description: Option<WidgetText>,
    width: f32,
}

impl<'a> Dialog<'a> {
    pub fn new(open: &'a mut bool, title: impl Into<String>) -> Self {
        Self {
            open,
            title: title.into(),
            description: None,
            width: 320.0,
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
