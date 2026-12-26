use egui::{
    Rect, Response, Role, Sense, Stroke, StrokeKind, TextStyle, TextWrapMode, Ui, WidgetInfo,
    WidgetText, pos2, vec2,
};

use crate::{Glass, GlassTheme};

/// A segmented control with a glass thumb that slides to the selected tab.
#[must_use = "call show"]
pub struct Tabs<'a, T> {
    selected: &'a mut T,
    tabs: Vec<(T, WidgetText)>,
}

impl<'a, T: PartialEq + Clone> Tabs<'a, T> {
    pub fn new(selected: &'a mut T) -> Self {
        Self {
            selected,
            tabs: Vec::new(),
        }
    }

    pub fn tab(mut self, value: T, label: impl Into<WidgetText>) -> Self {
        self.tabs.push((value, label.into()));
        self
    }

    /// The response is marked as changed when another tab is picked.
    pub fn show(self, ui: &mut Ui) -> Response {
        let colors = GlassTheme::colors(ui);
        let height = GlassTheme::get(ui.ctx()).control_height + 8.0;
        // A surrounding card sets its own text colour, which would hide the selected tab's.
        let inherited = ui.visuals_mut().override_text_color.take();
        let tabs: Vec<_> = self
            .tabs
            .into_iter()
            .map(|(value, text)| {
                let label = text.text().to_owned();
                let galley = text.into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextStyle::Button,
                );
                (value, label, galley)
            })
            .collect();
        ui.visuals_mut().override_text_color = inherited;
        let widest = tabs.iter().map(|t| t.2.size().x).fold(0.0, f32::max);
        let segment = widest + 32.0;
        let size = vec2(segment * tabs.len() as f32 + 8.0, height);
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::hover());
        let tab_rect = |i: usize| {
            Rect::from_min_size(
                pos2(rect.left() + 4.0 + segment * i as f32, rect.top() + 4.0),
                vec2(segment, height - 8.0),
            )
        };

        Glass::new(colors.regular)
            .radius(height)
            .paint(ui.painter(), rect);

        let mut focused = None;
        for (i, (value, label, _)) in tabs.iter().enumerate() {
            let tab = ui.interact(tab_rect(i), response.id.with(i), Sense::click());
            if tab.clicked() && *self.selected != *value {
                *self.selected = value.clone();
                response.mark_changed();
            }
            if tab.has_focus() {
                focused = Some(tab_rect(i));
            }
            let current = *self.selected == *value;
            tab.widget_info(|| WidgetInfo::selected(Role::Tab, ui.is_enabled(), current, label));
        }

        if let Some(i) = tabs.iter().position(|t| t.0 == *self.selected) {
            // Animate the offset, not the position, so the thumb doesn't lag when scrolling.
            let offset = ui
                .ctx()
                .animate_value_with_time(response.id, segment * i as f32, 0.18);
            let thumb = tab_rect(0).translate(vec2(offset, 0.0));
            let mut material = colors.clear.with_tint(colors.track).with_shadow(0.1);
            material.shadow_blur = 5.0;
            Glass::new(material)
                .radius(height)
                .paint(ui.painter(), thumb);
        }
        for (i, (value, _, galley)) in tabs.into_iter().enumerate() {
            let color = if *self.selected == value {
                colors.text
            } else {
                colors.muted
            };
            let position = tab_rect(i).center() - galley.size() / 2.0;
            ui.painter().galley(position, galley, color);
        }
        if let Some(rect) = focused {
            ui.painter().rect_stroke(
                rect,
                height / 2.0,
                Stroke::new(2.0, colors.accent),
                StrokeKind::Inside,
            );
        }
        response
    }
}
