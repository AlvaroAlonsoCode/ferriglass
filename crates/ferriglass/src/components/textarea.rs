use egui::{FontId, Frame, Id, Margin, Response, Shape, TextEdit, Ui, Widget};

use crate::{GlassTheme, parts::field};

/// A text field with several lines. It grows with its content.
#[must_use = "add it with ui.add"]
pub struct Textarea<'a> {
    text: &'a mut String,
    label: String,
    hint: String,
    rows: usize,
    width: f32,
    id: Option<Id>,
}

impl<'a> Textarea<'a> {
    /// `label` is what screen readers announce; it isn't painted.
    pub fn new(text: &'a mut String, label: impl Into<String>) -> Self {
        Self {
            text,
            label: label.into(),
            hint: String::new(),
            rows: 3,
            width: 260.0,
            id: None,
        }
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    /// Lines to show while there is less text than that.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }
}

impl Widget for Textarea<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let colors = GlassTheme::colors(ui);
        let theme = GlassTheme::get(ui.ctx());
        let font = FontId::proportional(theme.text.body);
        let background = ui.painter().add(Shape::Noop);
        let mut edit = TextEdit::multiline(self.text)
            .hint_text(self.hint)
            .font(font)
            .text_color(colors.text)
            .desired_rows(self.rows)
            .desired_width(self.width)
            .frame(Frame::NONE.inner_margin(Margin::symmetric(16, 12)));
        if let Some(id) = self.id {
            edit = edit.id(id);
        }
        let response = ui
            .scope(|ui| {
                // TextEdit ignores a colour set on the hint itself.
                ui.visuals_mut().weak_text_color = Some(colors.muted);
                ui.add(edit)
            })
            .inner;
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_label(self.label));

        field(ui, background, &response, theme.radius.field);
        response
    }
}
