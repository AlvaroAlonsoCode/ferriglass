use egui::{
    FontId, Id, InnerResponse, Margin, Response, RichText, Role, Sense, TextWrapMode, Ui,
    WidgetInfo, WidgetText, pos2, vec2,
};

use super::button::Button;
use super::dropdown_menu::{DropdownMenu, MenuItem};
use super::tooltip::tooltip;
use crate::{Glass, GlassTheme};

const SPACING: f32 = 8.0;
/// What a long title keeps before actions start to move into the menu.
const MIN_TITLE: f32 = 96.0;

/// A glass capsule that holds a row of controls, usually ghost buttons.
#[derive(Default)]
#[must_use = "call show"]
pub struct Toolbar;

impl Toolbar {
    pub fn new() -> Self {
        Self
    }

    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let colors = GlassTheme::colors(ui);
        Glass::new(colors.glass.control)
            .radius(f32::INFINITY)
            .inner_margin(Margin::same(4))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
                ui.horizontal(content).inner
            })
    }

    /// A bar as wide as the space available, with a title and several groups of controls. Each
    /// group is its own piece of glass, which shows what belongs together. Aim for three at most.
    pub fn row<R>(ui: &mut Ui, content: impl FnOnce(&mut ToolbarRow<'_>) -> R) -> InnerResponse<R> {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = SPACING;
            let width = ui.available_width();
            let id = ui.scope_id().with("trailing");
            let mut row = ToolbarRow {
                ui,
                id,
                width,
                others: 0.0,
                titled: false,
                trailing: None,
            };
            let result = content(&mut row);
            row.finish();
            result
        })
    }
}

/// One of the [`ToolbarRow::actions`].
#[derive(Clone, Debug)]
pub struct ToolbarAction {
    icon: String,
    label: String,
    enabled: bool,
}

impl ToolbarAction {
    /// The label is a tooltip on the bar, and the name of the action in the menu.
    pub fn new(icon: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            label: label.into(),
            enabled: true,
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Adds the parts of a [`Toolbar::row`], from the leading to the trailing edge.
pub struct ToolbarRow<'u> {
    pub ui: &'u mut Ui,
    id: Id,
    width: f32,
    /// Taken by everything except the actions.
    others: f32,
    titled: bool,
    /// Where the part after the flexible space starts.
    trailing: Option<f32>,
}

impl ToolbarRow<'_> {
    /// Controls that do something similar or change the same thing. Use icons or text in it, but
    /// not both.
    pub fn group<R>(&mut self, content: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let result = Toolbar::new().show(self.ui, content);
        self.others += result.response.rect.width() + SPACING;
        result
    }

    /// A group of icon buttons. Those that don't fit move into a menu at the end, so put the most
    /// useful ones first. Returns the index of the one that was picked. Use it once.
    pub fn actions(&mut self, actions: &[ToolbarAction]) -> Option<usize> {
        let theme = GlassTheme::get(self.ui.ctx());
        // Each button is round, and there are 2 pt between them and 4 pt around them.
        let group = |count: usize| count as f32 * (theme.control_height + 2.0) + 6.0;
        let others = self.ui.data(|d| d.get_temp::<f32>(self.id.with("others")));
        let room = self.width - others.unwrap_or(0.0);
        let shown = if group(actions.len()) <= room {
            actions.len()
        } else {
            (0..actions.len())
                .rev()
                .find(|count| group(count + 1) <= room)
                .unwrap_or(0)
        };
        let mut picked = None;
        Toolbar::new().show(self.ui, |ui| {
            for (i, action) in actions[..shown].iter().enumerate() {
                let button = Button::icon(&action.icon, &action.label).ghost();
                let response = ui.add_enabled(action.enabled, button);
                tooltip(&response, &action.label);
                if response.clicked() {
                    picked = Some(i);
                }
            }
            if shown < actions.len() {
                let more = ui.add(Button::icon("…", "More").ghost());
                DropdownMenu::new(&more).show(|menu| {
                    for (i, action) in actions.iter().enumerate().skip(shown) {
                        let item = MenuItem::new(&action.label)
                            .icon(&action.icon)
                            .enabled(action.enabled);
                        if menu.item(item).clicked() {
                            picked = Some(i);
                        }
                    }
                });
            }
        });
        picked
    }

    /// The one thing people come to this page for, in the accent colour. Add it last, after
    /// [`Self::flexible_space`]. It never moves into the menu.
    pub fn main_action(&mut self, text: impl Into<String>) -> Response {
        let height = GlassTheme::get(self.ui.ctx()).control_height + 8.0;
        let button = Button::new(text.into()).prominent();
        let response = self.ui.add(button.min_size(vec2(0.0, height)));
        self.others += response.rect.width() + SPACING;
        response
    }

    /// Says where people are, in a word or two. It isn't on glass, so it needs a calm background.
    pub fn title(&mut self, title: impl Into<String>) {
        self.titled = true;
        let title = title.into();
        let ui = &mut *self.ui;
        let trailing = ui.data(|d| d.get_temp::<f32>(self.id)).unwrap_or_default();
        let theme = GlassTheme::get(ui.ctx());
        let color = GlassTheme::colors(ui).text;
        let font = FontId::proportional(theme.text.headline);
        let natural = ui
            .painter()
            .layout_no_wrap(title.clone(), font.clone(), color);
        self.others += (natural.size().x + 16.0).min(MIN_TITLE) + SPACING;
        let galley = WidgetText::from(RichText::new(&title).color(color)).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            (ui.available_width() - trailing - SPACING - 16.0).max(0.0),
            font,
        );
        // As tall as a group, so that both are centred on the same line.
        let height = theme.control_height + 8.0;
        let size = vec2(galley.size().x + 16.0, height);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Heading, true, &title));
        let top = rect.center().y - galley.size().y / 2.0;
        ui.painter()
            .galley(pos2(rect.left() + 8.0, top), galley, color);
    }

    pub fn has_title(&self) -> bool {
        self.titled
    }

    /// Moves what comes after it to the trailing edge. Use it once.
    pub fn flexible_space(&mut self) {
        let space = self.ui.available_width() - self.trailing_width();
        self.ui.add_space(space.max(0.0));
        self.trailing = Some(self.ui.cursor().left());
    }

    /// Only known once it has been laid out, so this is from the last pass.
    fn trailing_width(&self) -> f32 {
        self.ui
            .data(|d| d.get_temp::<f32>(self.id))
            .unwrap_or_default()
    }

    fn finish(self) {
        let width = self
            .trailing
            .map_or(0.0, |start| (self.ui.min_rect().right() - start).max(0.0));
        if (width - self.trailing_width()).abs() > 0.5 {
            self.ui.data_mut(|d| d.insert_temp(self.id, width));
            self.ui.ctx().request_discard("toolbar changed size");
        }
        let id = self.id.with("others");
        let before = self.ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0);
        if (self.others - before).abs() > 0.5 {
            self.ui.data_mut(|d| d.insert_temp(id, self.others));
            self.ui.ctx().request_discard("toolbar changed size");
        }
    }
}
