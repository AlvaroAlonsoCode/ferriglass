use egui::{
    Direction, Rect, Response, Sense, Stroke, Ui, UiBuilder, Vec2, emath::easing::cubic_out, lerp,
    vec2,
};

use super::button::Button;
use super::tooltip::tooltip;
use crate::{GlassFlow, GlassTheme};

/// Between two buttons once they are out.
const GAP: f32 = 10.0;
/// How far the glass stretches between two buttons before it breaks.
const STRETCH: f32 = 16.0;
/// How long that takes, as a multiple of egui's animation time.
const TIME: f32 = 3.0;
const TRIGGER: &str = "trigger";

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
        let open = *self.open;
        let out = self.room(ui);

        let along = match self.direction {
            Direction::LeftToRight => Vec2::RIGHT,
            Direction::RightToLeft => Vec2::LEFT,
            Direction::TopDown => Vec2::DOWN,
            Direction::BottomUp => Vec2::UP,
        };
        // The room grows along with the glass.
        let step = size + GAP;
        let length = step * self.actions.len() as f32 * out;
        let (area, _) =
            ui.allocate_exact_size(Vec2::splat(size) + along.abs() * length, Sense::hover());
        let start = area.center() - along * length / 2.0;
        let place =
            |i: usize| Rect::from_center_size(start + along * step * i as f32, Vec2::splat(size));
        // The trigger may move while the room grows, so place the glass relative to it.
        let around = UiBuilder::new()
            .id_salt(&self.label)
            .max_rect(Rect::from_min_size(place(0).min, area.size()));
        let ui = &mut ui.new_child(around);

        let mut picked = None;
        let flow = GlassFlow::new(&self.label, open)
            .stretch(STRETCH)
            .time(TIME);
        flow.show(ui, |flow| {
            let trigger = flow.shape(TRIGGER, place(0)).content("icon").show(|ui| {
                let icon = if open { "" } else { &self.icon };
                let trigger = icon_button(ui, icon, &self.label);
                if open {
                    let stroke = Stroke::new(1.8, colors.text);
                    let center = trigger.rect.center();
                    for arm in [vec2(5.0, 5.0), vec2(5.0, -5.0)] {
                        ui.painter()
                            .line_segment([center - arm, center + arm], stroke);
                    }
                }
                trigger
            });
            if trigger.clicked() {
                *self.open = !open;
            }
            if !open {
                return;
            }
            // While they move they still cover each other.
            let settled = flow.progress() >= 1.0;
            for (i, (icon, label)) in self.actions.iter().enumerate() {
                let shape = flow.shape(i, place(i + 1)).from(TRIGGER);
                let action = shape.show(|ui| icon_button(ui, icon, label));
                if action.clicked() && settled {
                    picked = Some(i);
                    *self.open = false;
                    trigger.request_focus();
                }
            }
        });
        picked
    }

    /// How much of its room it takes, from 0 to 1. Timed like the glass, so that it never sticks out.
    fn room(&self, ui: &Ui) -> f32 {
        let id = ui.make_persistent_id(("expanding button", &self.label));
        let now = ui.input(|i| i.time);
        let duration = f64::from(ui.style().animation_time * TIME);
        let target = if *self.open { 1.0 } else { 0.0 };
        let at = |(target, from, since): (f32, f32, f64)| {
            let progress = if duration > 0.0 {
                ((now - since) / duration).min(1.0) as f32
            } else {
                1.0
            };
            lerp(from..=target, cubic_out(progress))
        };
        let last = ui.data(|d| d.get_temp(id));
        let mut state = last.unwrap_or((target, target, now));
        if state.0 != target {
            state = (target, at(state), now);
        }
        ui.data_mut(|d| d.insert_temp(id, state));
        at(state)
    }
}

fn icon_button(ui: &mut Ui, icon: &str, label: &str) -> Response {
    let response = ui.add(Button::icon(icon, label).ghost());
    tooltip(&response, label);
    response
}
