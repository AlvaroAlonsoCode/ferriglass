use egui::{Response, RichText, Ui};

use crate::GlassTheme;

/// A caption above a form field, with an optional line of help below it.
#[must_use = "call show"]
pub struct Label {
    text: String,
    help: Option<String>,
    error: Option<String>,
    required: bool,
}

impl Label {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            help: None,
            error: None,
            required: false,
        }
    }

    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// Shown instead of the help text.
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// Adds an asterisk.
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Clicking the caption focuses the field that `field` returns.
    pub fn show(self, ui: &mut Ui, field: impl FnOnce(&mut Ui) -> Response) -> Response {
        let colors = GlassTheme::colors(ui);
        let text_size = GlassTheme::get(ui.ctx()).text;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            let caption = ui
                .horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    let text = RichText::new(self.text)
                        .size(text_size.body)
                        .color(colors.text);
                    let caption = ui.add(egui::Label::new(text).sense(egui::Sense::CLICK));
                    if self.required {
                        ui.label(
                            RichText::new("*")
                                .size(text_size.body)
                                .color(colors.destructive_text),
                        );
                    }
                    caption
                })
                .inner;
            let response = field(ui).labelled_by(caption.id);
            if caption.clicked() {
                response.request_focus();
            }
            if let Some(error) = self.error {
                ui.label(
                    RichText::new(error)
                        .size(text_size.caption)
                        .color(colors.destructive_text),
                );
            } else if let Some(help) = self.help {
                ui.label(
                    RichText::new(help)
                        .size(text_size.caption)
                        .color(colors.muted),
                );
            }
            response
        })
        .inner
    }
}
