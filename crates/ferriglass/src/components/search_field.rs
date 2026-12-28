use egui::{
    FontId, Frame, Id, Key, Margin, Rect, Response, Role, Sense, Shape, Stroke, TextEdit, Ui, Vec2,
    Widget, WidgetInfo, pos2, vec2,
};

use crate::{GlassTheme, parts::field};

/// A field for searching. It has a button to clear it, and Escape does the same.
#[must_use = "add it with ui.add"]
pub struct SearchField<'a> {
    text: &'a mut String,
    hint: String,
    width: f32,
    id: Option<Id>,
}

impl<'a> SearchField<'a> {
    pub fn new(text: &'a mut String) -> Self {
        Self {
            text,
            hint: "Search".into(),
            width: 220.0,
            id: None,
        }
    }

    /// Say what people can search for, such as "Search mail". Screen readers announce it too.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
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

impl Widget for SearchField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        const SIDE: i8 = 30;
        let colors = GlassTheme::colors(ui);
        let theme = GlassTheme::get(ui.ctx());
        let font = FontId::proportional(theme.text.body);
        let line = ui.fonts_mut(|f| f.row_height(&font));
        let margin = ((theme.control_height - line) / 2.0).max(0.0).round() as i8;
        let background = ui.painter().add(Shape::Noop);

        let mut edit = TextEdit::singleline(self.text)
            .hint_text(self.hint.as_str())
            .font(font)
            .text_color(colors.text)
            .desired_width(self.width)
            .frame(Frame::NONE.inner_margin(Margin::symmetric(SIDE, margin)));
        if let Some(id) = self.id {
            edit = edit.id(id);
        }
        let mut response = ui
            .scope(|ui| {
                // TextEdit ignores a colour set on the hint itself.
                ui.visuals_mut().weak_text_color = Some(colors.muted);
                ui.add(edit)
            })
            .inner;
        let hint = self.hint;
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(egui::accesskit::Role::SearchInput);
            node.set_label(hint);
        });
        let rect = response.rect;
        field(ui, background, &response, rect.height() / 2.0);

        let stroke = Stroke::new(1.5, colors.muted);
        let lens = pos2(rect.left() + 15.0, rect.center().y - 1.0);
        ui.painter().circle_stroke(lens, 4.5, stroke);
        let handle = [lens + Vec2::splat(3.3), lens + Vec2::splat(6.7)];
        ui.painter().line_segment(handle, stroke);

        if !self.text.is_empty() {
            let center = pos2(rect.right() - 15.0, rect.center().y);
            let area = Rect::from_center_size(center, vec2(28.0, rect.height()));
            // Not a stop for Tab, because Escape does the same.
            let clear = ui.interact(area, response.id.with("clear"), Sense::CLICK);
            clear.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Clear"));
            let hover = ui.ctx().animate_bool(clear.id, clear.hovered());
            let color = colors.muted.lerp_to_gamma(colors.text, hover);
            ui.painter().circle_filled(center, 7.0, color);
            for x in [-2.8, 2.8] {
                let cross = [center + vec2(x, -2.8), center + vec2(-x, 2.8)];
                let stroke = Stroke::new(1.5, colors.field.to_opaque());
                ui.painter().line_segment(cross, stroke);
            }

            let escape = response.lost_focus()
                && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape));
            if clear.clicked() || escape {
                self.text.clear();
                response.mark_changed();
                response.request_focus();
            }
        }
        response
    }
}
