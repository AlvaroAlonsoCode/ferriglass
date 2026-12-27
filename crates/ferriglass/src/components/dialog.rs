use egui::{Context, Id, Key, Modifiers, Rect, Ui, UiBuilder, WidgetText, pos2, vec2};

use super::button::Button;
use crate::{GlassTheme, parts::ModalPanel};

type Actions<'a> = Box<dyn FnOnce(&mut DialogActions<'_>) + 'a>;

/// A modal glass dialog. Content that doesn't fit scrolls. Escape or a click outside closes it.
#[must_use = "call show"]
pub struct Dialog<'a> {
    open: &'a mut bool,
    title: String,
    description: Option<WidgetText>,
    width: f32,
    dismissible: bool,
    actions: Option<Actions<'a>>,
}

impl<'a> Dialog<'a> {
    pub fn new(open: &'a mut bool, title: impl Into<String>) -> Self {
        Self {
            open,
            title: title.into(),
            description: None,
            width: 320.0,
            dismissible: true,
            actions: None,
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

    /// Buttons that stay in view beneath the content. Any of them closes the dialog.
    pub fn actions(mut self, actions: impl FnOnce(&mut DialogActions<'_>) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// Returns `None` while the dialog is closed. Call `ui.close()` inside to close it.
    pub fn show<R>(self, ctx: &Context, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        if !*self.open {
            return None;
        }
        let id = Id::unique(("ferriglass dialog", &self.title));
        let mut panel = ModalPanel::new(id, self.title)
            .description(self.description)
            .width(self.width)
            .dismissible(self.dismissible);
        if let Some(actions) = self.actions {
            panel = panel.footer(move |ui| {
                DialogActions::show(ui, id.with("actions"), actions);
            });
        }
        Some(panel.show(ctx, self.open, content))
    }
}

/// What the last pass knew about the buttons, to place them before all of them are added.
#[derive(Clone, Copy, Default, PartialEq)]
struct Layout {
    count: usize,
    cancel: bool,
    widest: f32,
}

/// Adds the buttons of a [`Dialog`]. Cancel always comes first and the others follow in the order
/// they are added, so add the main one last. Each method says whether the button was picked.
pub struct DialogActions<'u> {
    ui: &'u mut Ui,
    space: Rect,
    before: Layout,
    now: Layout,
    keep_open: bool,
    picked: bool,
}

const GAP: f32 = 8.0;

impl DialogActions<'_> {
    pub fn cancel(&mut self, text: impl Into<String>) -> bool {
        self.now.cancel = true;
        self.button(Button::new(text.into()), true)
    }

    /// Another choice that isn't the main one.
    pub fn option(&mut self, text: impl Into<String>) -> bool {
        self.button(Button::new(text.into()), false)
    }

    /// The main action. Enter picks it too, unless something in the dialog has the focus.
    pub fn confirm(&mut self, text: impl Into<String>) -> bool {
        let clicked = self.button(Button::new(text.into()).prominent(), false);
        let free = self.ui.memory(|m| m.focused().is_none()) && self.ui.is_enabled();
        let enter = free
            && self
                .ui
                .input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        self.picked |= enter;
        clicked || enter
    }

    /// For what can't be undone. Enter doesn't pick it.
    pub fn destructive(&mut self, text: impl Into<String>) -> bool {
        self.button(Button::new(text.into()).destructive(), false)
    }

    /// Call it when an action can't go ahead, for example because a field is empty.
    pub fn keep_open(&mut self) {
        self.keep_open = true;
    }

    fn show(ui: &mut Ui, id: Id, content: impl FnOnce(&mut DialogActions<'_>)) {
        let before: Layout = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        let height = GlassTheme::get(ui.ctx()).control_height;
        let count = before.count.max(1) as f32;
        let rows = if before.stacked(ui.available_width()) {
            count
        } else {
            1.0
        };
        let size = vec2(ui.available_width(), rows * (height + GAP) - GAP);
        let (space, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let mut actions = DialogActions {
            ui,
            space,
            before,
            now: Layout::default(),
            keep_open: false,
            picked: false,
        };
        content(&mut actions);
        let DialogActions {
            now,
            keep_open,
            picked,
            ..
        } = actions;
        if now != before {
            ui.data_mut(|d| d.insert_temp(id, now));
            ui.ctx().request_discard("dialog buttons changed");
        }
        if picked && !keep_open {
            ui.close();
        }
    }

    fn button(&mut self, button: Button, cancel: bool) -> bool {
        let added = self.now.count;
        self.now.count += 1;
        let first = usize::from(self.before.cancel);
        // Those before this one, without counting Cancel, which has its own place.
        let others = added - usize::from(self.now.cancel && !cancel);
        let slot = if cancel { 0 } else { first + others };
        let count = self.before.count.max(1);
        let height = GlassTheme::get(self.ui.ctx()).control_height;
        let rect = if self.before.stacked(self.space.width()) {
            // The main action is at the top then, and Cancel at the bottom.
            let row = count.saturating_sub(slot + 1) as f32;
            let top = self.space.top() + row * (height + GAP);
            Rect::from_min_size(
                pos2(self.space.left(), top),
                vec2(self.space.width(), height),
            )
        } else {
            let width = (self.space.width() - GAP * (count - 1) as f32) / count as f32;
            let left = self.space.left() + slot as f32 * (width + GAP);
            Rect::from_min_size(pos2(left, self.space.top()), vec2(width, height))
        };
        let mut child = self.ui.new_child(UiBuilder::new().max_rect(rect));
        let response = child.add(button.min_size(rect.size()));
        let wanted = response.intrinsic_size().map_or(0.0, |size| size.x);
        self.now.widest = self.now.widest.max(wanted);
        self.picked |= response.clicked();
        response.clicked()
    }
}

impl Layout {
    /// Whether the buttons are too wide to go side by side.
    fn stacked(&self, width: f32) -> bool {
        let count = self.count.max(1) as f32;
        self.widest * count + GAP * (count - 1.0) > width
    }
}
