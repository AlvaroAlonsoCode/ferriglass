use std::ops::RangeInclusive;

use egui::{
    Align, Color32, DragValue, FontId, Layout, Response, Shape, Stroke, Ui, Widget, emath::Numeric,
    vec2,
};

use crate::{GlassTheme, parts::field};

/// A number that people type, or change by dragging it sideways.
///
/// What is typed only counts once they press Enter or leave the field, because half a number is
/// seldom what they mean.
#[must_use = "add it with ui.add"]
pub struct NumberField<'a> {
    value: DragValue<'a>,
    label: String,
    width: f32,
}

impl<'a> NumberField<'a> {
    /// `label` is what screen readers announce; it isn't painted.
    pub fn new<N: Numeric>(
        value: &'a mut N,
        range: RangeInclusive<N>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            value: DragValue::new(value)
                .range(range)
                .update_while_editing(false),
            label: label.into(),
            width: 96.0,
        }
    }

    /// After the number, such as a unit. It isn't shown while typing.
    pub fn suffix(mut self, suffix: &str) -> Self {
        self.value = self.value.suffix(suffix);
        self
    }

    /// Always shows this many, and rounds to them.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.value = self.value.fixed_decimals(decimals);
        self
    }

    /// How much the number changes for each point it's dragged.
    pub fn speed(mut self, speed: f64) -> Self {
        self.value = self.value.speed(speed);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl Widget for NumberField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let colors = GlassTheme::colors(ui);
        let theme = GlassTheme::get(ui.ctx());
        let height = theme.control_height * 0.8;
        let size = vec2(self.width, height);
        let background = ui.painter().add(Shape::Noop);
        let layout =
            Layout::centered_and_justified(ui.layout().main_dir()).with_cross_align(Align::Center);
        let response = ui
            .allocate_ui_with_layout(size, layout, |ui| {
                ui.style_mut().override_font_id = Some(FontId::proportional(theme.text.body));
                // `field` draws the box, so egui must not draw its own.
                let visuals = ui.visuals_mut();
                visuals.text_edit_bg_color = Some(Color32::TRANSPARENT);
                visuals.selection.stroke = Stroke::new(0.0, colors.text);
                visuals.override_text_color = Some(colors.text);
                let widgets = &mut visuals.widgets;
                for state in [
                    &mut widgets.inactive,
                    &mut widgets.hovered,
                    &mut widgets.active,
                    &mut widgets.open,
                ] {
                    state.weak_bg_fill = Color32::TRANSPARENT;
                    state.bg_fill = Color32::TRANSPARENT;
                    state.bg_stroke = Stroke::NONE;
                    state.expansion = 0.0;
                }
                ui.add(self.value.min_size(size))
            })
            .inner;
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_label(self.label));
        field(ui, background, &response, response.rect.height() / 2.0);
        response
    }
}
