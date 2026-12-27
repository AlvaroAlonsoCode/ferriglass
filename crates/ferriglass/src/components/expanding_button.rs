use egui::{
    Direction, Rect, Response, Sense, Stroke, Ui, UiBuilder, Vec2, emath::easing::cubic_out, lerp,
    vec2,
};

use super::button::Button;
use super::tooltip::tooltip;
use crate::{Glass, GlassContainer, GlassTheme};

/// Between two buttons once they are out.
const GAP: f32 = 10.0;
/// How far the glass stretches between two buttons before it breaks.
const STRETCH: f32 = 16.0;

/// A round button whose actions flow out of it like drops, and back in after a choice.
///
/// It takes more room while open, so what comes after it moves along.
#[must_use = "call show"]
pub struct ExpandingButton<'a> {
    open: &'a mut bool,
    icon: String,
    label: String,
    actions: Vec<(String, String)>,
    direction: Direction,
}

impl<'a> ExpandingButton<'a> {
    /// `label` is what screen readers announce, so it also tells two of these apart.
    pub fn new(open: &'a mut bool, icon: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            open,
            icon: icon.into(),
            label: label.into(),
            actions: Vec::new(),
            direction: Direction::LeftToRight,
        }
    }

    /// Meant for a few, and there is room for 15. Use a menu for more.
    pub fn action(mut self, icon: impl Into<String>, label: impl Into<String>) -> Self {
        self.actions.push((icon.into(), label.into()));
        self
    }

    /// Where the actions come out.
    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    /// Returns the index of the action that was picked.
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        let colors = GlassTheme::colors(ui);
        let size = GlassTheme::get(ui.ctx()).control_height;
        let id = ui.make_persistent_id(("expanding button", &self.label));
        let time = ui.style().animation_time * 3.0;
        let out = ui
            .ctx()
            .animate_bool_with_time_and_easing(id, *self.open, time, cubic_out);

        let along = match self.direction {
            Direction::LeftToRight => Vec2::RIGHT,
            Direction::RightToLeft => Vec2::LEFT,
            Direction::TopDown => Vec2::DOWN,
            Direction::BottomUp => Vec2::UP,
        };
        let step = (size + GAP) * out;
        let length = step * self.actions.len() as f32;
        let (area, _) =
            ui.allocate_exact_size(Vec2::splat(size) + along.abs() * length, Sense::hover());
        let start = area.center() - along * length / 2.0;
        let place =
            |i: usize| Rect::from_center_size(start + along * step * i as f32, Vec2::splat(size));

        let on_glass = Glass::is_under(ui);
        let mut picked = None;
        let mut content = |ui: &mut Ui, glass: &mut GlassContainer| {
            // Below the trigger, which they come out of.
            if out > 0.0 {
                for i in (0..self.actions.len()).rev() {
                    glass.add(place(i + 1), size);
                }
            }
            glass.add(place(0), size);
            if on_glass {
                let fill = colors.fill;
                for i in 0..=if out > 0.0 { self.actions.len() } else { 0 } {
                    ui.painter().rect_filled(place(i), size / 2.0, fill);
                }
            }

            let icon = if *self.open { "" } else { &self.icon };
            let trigger = icon_button(ui, place(0), id, 1.0, icon, &self.label);
            if *self.open {
                let stroke = Stroke::new(1.8, colors.text);
                for arm in [vec2(5.0, 5.0), vec2(5.0, -5.0)] {
                    let center = place(0).center();
                    ui.painter()
                        .line_segment([center - arm, center + arm], stroke);
                }
            }
            if trigger.clicked() {
                *self.open = !*self.open;
            }
            if out > 0.0 {
                for (i, (icon, label)) in self.actions.iter().enumerate() {
                    let id = id.with(i);
                    let action = icon_button(ui, place(i + 1), id, out.powi(3), icon, label);
                    // While they move they still cover each other.
                    if action.clicked() && out >= 1.0 {
                        picked = Some(i);
                        *self.open = false;
                        trigger.request_focus();
                    }
                }
            }
        };
        let mut container = GlassContainer::new(colors.glass.control)
            // Apart at rest, so each is round again.
            .spacing(lerp(STRETCH..=0.0, out));
        if on_glass {
            content(ui, &mut container);
        } else {
            container.show(ui, content);
        }
        picked
    }
}

fn icon_button(
    ui: &mut Ui,
    rect: Rect,
    id: egui::Id,
    opacity: f32,
    icon: &str,
    label: &str,
) -> Response {
    let mut ui = ui.new_child(UiBuilder::new().max_rect(rect).id_salt(id));
    ui.multiply_opacity(opacity);
    let response = ui.add(Button::icon(icon, label).ghost());
    tooltip(&response, label);
    response
}
