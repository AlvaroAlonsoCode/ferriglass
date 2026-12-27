use egui::{
    Frame, Id, Margin, Response, Shape, Stroke, StrokeKind, TextEdit, Ui, Widget, epaint::RectShape,
};

use crate::GlassTheme;

/// A single-line text field.
#[must_use = "add it with ui.add"]
pub struct Input<'a> {
    text: &'a mut String,
    label: String,
    hint: String,
    password: bool,
    width: f32,
    id: Option<Id>,
}

impl<'a> Input<'a> {
    /// `label` is what screen readers announce; it isn't painted.
    pub fn new(text: &'a mut String, label: impl Into<String>) -> Self {
        Self {
            text,
            label: label.into(),
            hint: String::new(),
            password: false,
            width: 220.0,
            id: None,
        }
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn password(mut self, password: bool) -> Self {
        self.password = password;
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

impl Widget for Input<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let colors = GlassTheme::colors(ui);
        let height = GlassTheme::get(ui.ctx()).control_height;
        let line = ui.text_style_height(&egui::TextStyle::Body);
        let background = ui.painter().add(Shape::Noop);

        let mut edit = TextEdit::singleline(self.text)
            .hint_text(self.hint)
            .password(self.password)
            .text_color(colors.text)
            .desired_width(self.width)
            .frame(Frame::NONE.inner_margin(Margin::symmetric(
                16,
                ((height - line) / 2.0).max(0.0) as i8,
            )));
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

        let rect = response.rect;
        let radius = rect.height() / 2.0;
        let hover = ui
            .ctx()
            .animate_bool(response.id.with("hover"), response.hovered());
        let outline = Stroke::new(
            1.0 + 0.5 * hover,
            colors.outline.lerp_to_gamma(colors.text, hover),
        );
        let shape = RectShape::new(rect, radius, colors.field, outline, StrokeKind::Inside);
        ui.painter().set(background, shape);
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(2.0, colors.accent),
                StrokeKind::Outside,
            );
        }
        response
    }
}
