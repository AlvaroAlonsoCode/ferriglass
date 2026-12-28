use egui::{
    Align2, Color32, FontId, Frame, InnerResponse, KeyboardShortcut, Popup, RectAlign, Response,
    Role, ScrollArea, Sense, Stroke, Ui, WidgetInfo, pos2, vec2,
};

use crate::{Glass, GlassTheme, Radii, parts::opening};

const PADDING: f32 = 6.0;
const ROW: f32 = 32.0;
/// Kept free between a long menu and the window.
const EDGE: f32 = 8.0;

/// A list of actions that opens from a button and closes after a choice.
#[must_use = "call show"]
pub struct DropdownMenu<'a> {
    trigger: &'a Response,
    align: RectAlign,
    min_width: f32,
}

impl<'a> DropdownMenu<'a> {
    pub fn new(trigger: &'a Response) -> Self {
        Self {
            trigger,
            align: RectAlign::BOTTOM_START,
            min_width: 160.0,
        }
    }

    pub fn align(mut self, align: RectAlign) -> Self {
        self.align = align;
        self
    }

    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width = min_width;
        self
    }

    /// Returns `None` while the menu is closed.
    pub fn show<R>(self, content: impl FnOnce(&mut MenuUi<'_>) -> R) -> Option<InnerResponse<R>> {
        // The menu opens above or below, wherever there is more room, and scrolls if it's longer.
        let window = self.trigger.ctx.content_rect();
        let trigger = self.trigger.interact_rect;
        let room = (window.bottom() - trigger.bottom()).max(trigger.top() - window.top());
        let height = (room - 8.0 - 2.0 * PADDING - EDGE).max(2.0 * ROW);
        let progress = opening(self.trigger);
        Popup::menu(self.trigger)
            .align(self.align)
            .gap(8.0)
            .frame(Frame::NONE)
            .show(|ui| {
                let colors = GlassTheme::colors(ui);
                Glass::new(colors.glass.panel)
                    .radius(GlassTheme::get(ui.ctx()).radius.menu)
                    .inner_margin(PADDING)
                    .opening(trigger, progress)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.set_min_width(self.min_width - 2.0 * PADDING);
                        // egui fades to its own window colour, which looks grey on glass.
                        ui.spacing_mut().scroll.fade.strength = 0.0;
                        ScrollArea::vertical()
                            .max_height(height)
                            .show(ui, |ui| {
                                let id = ui.scope_id().with("icons");
                                let icons = ui.data(|d| d.get_temp(id)).unwrap_or(false);
                                let mut menu = MenuUi {
                                    ui,
                                    icons,
                                    has_icon: false,
                                };
                                let result = content(&mut menu);
                                let has_icon = menu.has_icon;
                                if has_icon != icons {
                                    ui.data_mut(|d| d.insert_temp(id, has_icon));
                                    ui.ctx().request_discard("menu icons changed");
                                }
                                result
                            })
                            .inner
                    })
                    .inner
            })
    }
}

/// One action of a menu. A plain string works too, for one with only a name.
#[must_use = "pass it to MenuUi::item"]
pub struct MenuItem {
    text: String,
    icon: Option<String>,
    shortcut: Option<KeyboardShortcut>,
    checked: Option<bool>,
    enabled: bool,
    destructive: bool,
}

impl MenuItem {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            icon: None,
            shortcut: None,
            checked: None,
            enabled: true,
            destructive: false,
        }
    }

    /// A character from any installed font. Keep it for the common actions; the names stay
    /// aligned when some have none.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Shown at the end of the row. It's only a reminder: the menu can't act on it while closed, so
    /// the app has to listen for it.
    pub fn shortcut(mut self, shortcut: KeyboardShortcut) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    /// Dim an action that isn't possible now, rather than leaving it out.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// In red, for actions that delete something.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
}

impl<T: Into<String>> From<T> for MenuItem {
    fn from(text: T) -> Self {
        Self::new(text)
    }
}

/// Adds the rows of a menu.
pub struct MenuUi<'u> {
    pub ui: &'u mut Ui,
    /// Whether there was an icon in the last pass, so that every name leaves room for one.
    icons: bool,
    has_icon: bool,
}

impl MenuUi<'_> {
    pub fn item(&mut self, item: impl Into<MenuItem>) -> Response {
        let item = item.into();
        self.has_icon |= item.icon.is_some();
        row(self.ui, item, self.icons)
    }

    /// An item in red, for actions that delete something.
    pub fn destructive(&mut self, text: impl Into<String>) -> Response {
        self.item(MenuItem::new(text).destructive())
    }

    /// An item with a tick when `checked`, for a choice between options.
    pub fn option(&mut self, checked: bool, text: impl Into<String>) -> Response {
        self.item(MenuItem {
            checked: Some(checked),
            ..MenuItem::new(text)
        })
    }

    pub fn separator(&mut self) {
        let color = GlassTheme::colors(self.ui).separator;
        let (rect, _) = self.ui.allocate_at_least(vec2(0.0, 9.0), Sense::hover());
        let x = rect.left() + 10.0..=(rect.right() - 10.0).max(rect.left() + 10.0);
        let stroke = Stroke::new(1.0, color);
        self.ui.painter().hline(x, rect.center().y, stroke);
    }
}

fn row(ui: &mut Ui, item: MenuItem, icons: bool) -> Response {
    let MenuItem {
        text,
        icon,
        shortcut,
        checked,
        enabled,
        destructive,
    } = item;
    let enabled = enabled && ui.is_enabled();
    let colors = GlassTheme::colors(ui);
    let theme = GlassTheme::get(ui.ctx());
    let fade = |color: Color32| color.gamma_multiply(if enabled { 1.0 } else { 0.45 });
    let color = fade(if destructive {
        colors.destructive_text
    } else {
        colors.text
    });
    let font = FontId::proportional(theme.text.body);
    let layout = |text: String, color| ui.painter().layout_no_wrap(text, font.clone(), color);
    let name = layout(text.clone(), color);
    let keys = shortcut.map(|keys| layout(ui.ctx().format_shortcut(&keys), fade(colors.muted)));

    let start = 12.0 + if checked.is_some() { 22.0 } else { 0.0 } + if icons { 26.0 } else { 0.0 };
    let end = keys.as_ref().map_or(12.0, |keys| keys.size().x + 36.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_at_least(vec2(start + name.size().x + end, ROW), sense);
    response.widget_info(|| match checked {
        Some(checked) => WidgetInfo::selected(Role::MenuItemRadio, enabled, checked, &text),
        None => WidgetInfo::labeled(Role::MenuItem, enabled, &text),
    });
    if enabled && (response.hovered() || response.has_focus()) {
        let radius = Radii::inside(theme.radius.menu, PADDING);
        let press = if response.is_pointer_button_down_on() {
            1.8
        } else {
            1.0
        };
        ui.painter()
            .rect_filled(rect, radius, colors.fill.gamma_multiply(press));
    }
    let middle = rect.center().y;
    if checked == Some(true) {
        let center = pos2(rect.left() + 18.0, middle);
        let points = [vec2(-4.0, 0.5), vec2(-1.0, 3.5), vec2(4.5, -3.5)];
        let points = points.map(|p| center + p).to_vec();
        ui.painter().line(points, Stroke::new(1.8, color));
    }
    if let Some(icon) = icon {
        let center = pos2(rect.left() + start - 18.0, middle);
        let font = FontId::proportional(theme.text.headline);
        ui.painter()
            .text(center, Align2::CENTER_CENTER, icon, font, color);
    }
    let at = pos2(rect.left() + start, middle - name.size().y / 2.0);
    ui.painter().galley(at, name, color);
    if let Some(keys) = keys {
        let at = pos2(
            rect.right() - 12.0 - keys.size().x,
            middle - keys.size().y / 2.0,
        );
        ui.painter().galley(at, keys, color);
    }
    response
}
