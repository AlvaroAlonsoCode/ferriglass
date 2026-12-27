use egui::{Context, Id, Ui, WidgetText};

use crate::parts::ModalPanel;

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
        let id = Id::unique(("ferriglass dialog", &self.title));
        let panel = ModalPanel::new(id, self.title)
            .description(self.description)
            .width(self.width)
            .dismissible(self.dismissible);
        Some(panel.show(ctx, self.open, content))
    }
}
