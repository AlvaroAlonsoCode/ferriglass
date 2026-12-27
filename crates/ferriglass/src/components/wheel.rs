use std::sync::Arc;

use egui::{
    EventFilter, FontId, Galley, Key, Rect, Response, Role, Sense, StrokeKind, TextWrapMode, Ui,
    Vec2, WidgetInfo, WidgetText, accesskit::Action, vec2,
};

use crate::{Glass, GlassTheme, parts::focus_ring};

/// The wheel is a drum seen from the front, with this angle between values.
const ANGLE: f32 = 0.6;
/// Where values have faded out, just short of the second one from the middle.
const HORIZON: f32 = 1.05;
/// How long to wait before settling on a value, so that slow scrolling adds up.
const PAUSE: f64 = 0.12;

/// A wheel that picks one value from a series, such as a time or a distance.
///
/// People turn it by scrolling, dragging, clicking the value above or below, or with the arrow keys.
#[must_use = "call show"]
pub struct Wheel<'a, T> {
    selected: &'a mut T,
    label: String,
    options: Vec<(T, String)>,
    width: f32,
}

impl<'a, T: PartialEq + Clone> Wheel<'a, T> {
    /// `label` is what screen readers announce; it isn't painted.
    pub fn new(selected: &'a mut T, label: impl Into<String>) -> Self {
        Self {
            selected,
            label: label.into(),
            options: Vec::new(),
            width: 140.0,
        }
    }

    pub fn option(mut self, value: T, text: impl Into<String>) -> Self {
        self.options.push((value, text.into()));
        self
    }

    /// Many options at once, with `text` naming each.
    pub fn options(
        mut self,
        values: impl IntoIterator<Item = T>,
        text: impl Fn(&T) -> String,
    ) -> Self {
        let named = values.into_iter().map(|value| {
            let text = text(&value);
            (value, text)
        });
        self.options.extend(named);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The response is marked as changed when another value reaches the middle. A value that isn't
    /// one of the options shows the first one, and stays until the wheel is turned.
    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = GlassTheme::get(ui.ctx());
        let row = theme.control_height * 0.8;
        let radius = row * 1.55;
        let size = vec2(self.width, radius * 1.9);
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let Some(last) = self.options.len().checked_sub(1) else {
            return response;
        };
        let current = self.options.iter().position(|(v, _)| v == self.selected);
        let current = current.unwrap_or(0);

        let (index, turned) = turn(ui, &response, radius, current, last);
        if index != current {
            *self.selected = self.options[index].0.clone();
            response.mark_changed();
        }

        let enabled = ui.is_enabled();
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::Slider, enabled, &self.label);
            info.current_text_value = Some(self.options[index].1.clone());
            info
        });
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.add_action(Action::Increment);
            node.add_action(Action::Decrement);
        });

        if ui.is_rect_visible(rect) {
            let capsule = Rect::from_center_size(rect.center(), vec2(rect.width(), row));
            paint_capsule(ui, &response, capsule);
            self.paint_values(ui, rect, radius, turned);
        }
        response
    }

    fn paint_values(&self, ui: &Ui, rect: Rect, radius: f32, turned: f32) {
        let color = GlassTheme::colors(ui).text;
        let font = FontId::proportional(GlassTheme::get(ui.ctx()).text.headline);
        let painter = ui.painter_at(rect);
        for (i, (_, text)) in self.options.iter().enumerate() {
            let angle = (i as f32 - turned) * ANGLE;
            if angle.abs() >= HORIZON {
                continue;
            }
            let fade = (1.0 - (angle / HORIZON).powi(2)).powf(1.5);
            let text = egui::RichText::new(text).color(color.gamma_multiply(fade));
            let mut galley = WidgetText::from(text).into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                rect.width() - 24.0,
                font.clone(),
            );
            // Values shrink as they turn away, and flatten because they're seen at a slant.
            let far = 1.0 / (1.0 + 2.0 * (1.0 - angle.cos()));
            let scale = vec2(far, far * angle.cos().sqrt());
            let center = rect.center() + vec2(0.0, radius * angle.sin());
            let origin = center - galley.size() * scale / 2.0;
            stretch(Arc::make_mut(&mut galley), scale);
            painter.galley(origin, galley, color);
        }
    }
}

/// Follows the input. Returns the option in the middle, and how far the wheel has turned in rows,
/// which is a fraction while it moves.
fn turn(ui: &Ui, response: &Response, radius: f32, current: usize, last: usize) -> (usize, f32) {
    let id = response.id;
    let stored = ui.data(|d| d.get_temp::<(f32, f64)>(id));
    let (turned, mut pushed) = stored.unwrap_or((current as f32, 0.0));
    let mut turned = turned.min(last as f32);
    // When egui repeats a pass, the same input has already turned the wheel.
    if ui.ctx().current_pass_index() > 0 {
        return (current, turned);
    }

    let mut index = current;
    let (now, dt) = ui.input(|i| (i.time, i.stable_dt.min(0.1)));
    let mut travel = response.drag_delta().y;
    if response.hovered() {
        // Taken, so that the page around it stays where it is.
        travel += ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta.y));
    }
    if travel != 0.0 {
        turned = (turned - travel / (radius * ANGLE)).clamp(0.0, last as f32);
        index = turned.round() as usize;
        pushed = now;
    }

    let mut steps = 0;
    if response.clicked()
        && let Some(pointer) = response.interact_pointer_pos()
    {
        let height = (pointer.y - response.rect.center().y) / radius;
        steps += (height.clamp(-1.0, 1.0).asin() / ANGLE).round() as i32;
    }
    if response.has_focus() {
        let arrows = EventFilter {
            vertical_arrows: true,
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(id, arrows));
        let presses = |key| ui.input(|i| i.num_presses(key)) as i32;
        steps += presses(Key::ArrowDown) - presses(Key::ArrowUp);
    }
    if ui.is_enabled() {
        let requests = |action| ui.input(|i| i.num_accesskit_action_requests(id, action)) as i32;
        steps += requests(Action::Increment) - requests(Action::Decrement);
    }
    index = (index as i32 + steps).clamp(0, last as i32) as usize;

    let target = index as f32;
    if !response.dragged() && now - pushed > PAUSE {
        let left = target - turned;
        let still = ui.style().animation_time <= 0.0 || left.abs() < 0.01;
        turned = if still {
            target
        } else {
            turned + left * (1.0 - (-18.0 * dt).exp())
        };
    }
    if turned != target {
        ui.ctx().request_repaint();
    }
    ui.data_mut(|d| d.insert_temp(id, (turned, pushed)));
    (index, turned)
}

/// Marks the value in the middle.
fn paint_capsule(ui: &Ui, response: &Response, rect: Rect) {
    let colors = GlassTheme::colors(ui);
    let radius = rect.height() / 2.0;
    let hover = ui
        .ctx()
        .animate_bool(response.id.with("hover"), response.hovered());
    let press = ui.ctx().animate_bool(
        response.id.with("press"),
        response.is_pointer_button_down_on(),
    );
    let light = 0.5 * hover + 0.5 * press;
    if Glass::is_under(ui) {
        let fill = colors.fill.gamma_multiply(1.0 + light);
        ui.painter().rect_filled(rect, radius, fill);
    } else {
        Glass::new(colors.glass.control)
            .radius(radius)
            .paint(ui.painter(), rect);
        let fill = colors.fill.gamma_multiply(light);
        ui.painter().rect_filled(rect, radius, fill);
    }
    if response.has_focus() {
        focus_ring(ui, rect, radius, StrokeKind::Inside);
    }
}

/// Font sizes can't do this: they would scale both ways alike, and in steps.
fn stretch(galley: &mut Galley, scale: Vec2) {
    for placed in &mut galley.rows {
        placed.pos = (placed.pos.to_vec2() * scale).to_pos2();
        let visuals = &mut Arc::make_mut(&mut placed.row).visuals;
        for vertex in &mut visuals.mesh.vertices {
            vertex.pos = (vertex.pos.to_vec2() * scale).to_pos2();
        }
        visuals.mesh_bounds = visuals.mesh.calc_bounds();
    }
}
