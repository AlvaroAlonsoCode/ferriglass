use egui::{
    Color32, FontId, Frame, InnerResponse, Popup, RectAlign, Response, Role, ScrollArea, Sense,
    Stroke, Ui, WidgetInfo, pos2, vec2,
};

use crate::{Glass, GlassTheme, Radii};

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
        Popup::menu(self.trigger)
            .align(self.align)
            .gap(8.0)
            .frame(Frame::NONE)
            .show(|ui| {
                let colors = GlassTheme::colors(ui);
                Glass::new(colors.glass.panel)
                    .radius(GlassTheme::get(ui.ctx()).radius.menu)
                    .inner_margin(PADDING)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.set_min_width(self.min_width - 2.0 * PADDING);
                        // egui fades to its own window colour, which looks grey on glass.
                        ui.spacing_mut().scroll.fade.strength = 0.0;
                        ScrollArea::vertical()
                            .max_height(height)
                            .show(ui, |ui| content(&mut MenuUi { ui }))
                            .inner
                    })
                    .inner
            })
    }
}

/// Adds the rows of a menu.
pub struct MenuUi<'u> {
    pub ui: &'u mut Ui,
}

impl MenuUi<'_> {
    pub fn item(&mut self, text: impl Into<String>) -> Response {
        let color = GlassTheme::colors(self.ui).text;
        row(self.ui, &text.into(), None, color)
    }

    /// An item in red, for actions that delete something.
    pub fn destructive(&mut self, text: impl Into<String>) -> Response {
        let color = GlassTheme::colors(self.ui).destructive_text;
        row(self.ui, &text.into(), None, color)
    }

    /// An item with a tick when `checked`, for a choice between options.
    pub fn option(&mut self, checked: bool, text: impl Into<String>) -> Response {
        let color = GlassTheme::colors(self.ui).text;
        row(self.ui, &text.into(), Some(checked), color)
    }

    pub fn separator(&mut self) {
        let color = GlassTheme::colors(self.ui).track;
        let (rect, _) = self.ui.allocate_at_least(vec2(0.0, 9.0), Sense::hover());
        let x = rect.left() + 10.0..=(rect.right() - 10.0).max(rect.left() + 10.0);
        let stroke = Stroke::new(1.0, color);
        self.ui.painter().hline(x, rect.center().y, stroke);
    }
}

fn row(ui: &mut Ui, text: &str, checked: Option<bool>, color: Color32) -> Response {
    let colors = GlassTheme::colors(ui);
    let theme = GlassTheme::get(ui.ctx());
    let font = FontId::proportional(theme.text.body);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    let tick = if checked.is_some() { 22.0 } else { 0.0 };
    let size = vec2(galley.size().x + 24.0 + tick, ROW);
    let (rect, response) = ui.allocate_at_least(size, Sense::click());
    response.widget_info(|| match checked {
        Some(checked) => WidgetInfo::selected(Role::MenuItemRadio, ui.is_enabled(), checked, text),
        None => WidgetInfo::labeled(Role::MenuItem, ui.is_enabled(), text),
    });
    if response.hovered() || response.has_focus() {
        let radius = Radii::inside(theme.radius.menu, PADDING);
        let press = if response.is_pointer_button_down_on() {
            1.8
        } else {
            1.0
        };
        ui.painter()
            .rect_filled(rect, radius, colors.fill.gamma_multiply(press));
    }
    if checked == Some(true) {
        let center = pos2(rect.left() + 18.0, rect.center().y);
        let points = [vec2(-4.0, 0.5), vec2(-1.0, 3.5), vec2(4.5, -3.5)];
        let points = points.map(|p| center + p).to_vec();
        ui.painter().line(points, Stroke::new(1.8, color));
    }
    let text = pos2(
        rect.left() + 12.0 + tick,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(text, galley, color);
    response
}
