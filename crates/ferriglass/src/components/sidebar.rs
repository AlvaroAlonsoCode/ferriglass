use egui::{
    Align2, Color32, FontId, Frame, Id, InnerResponse, Key, KeyboardShortcut, Modifiers, Panel,
    Rect, Response, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, lerp,
    pos2, vec2,
};

use super::tooltip::tooltip;
use crate::{Glass, GlassTheme};

const ROW: f32 = 36.0;
const PADDING: f32 = 10.0;
const ICON_WIDTH: f32 = ROW + 2.0 * PADDING;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarVariant {
    /// A rounded panel with a gap around it.
    #[default]
    Floating,
    /// Flush with the window edge.
    Docked,
}

/// What is left of the sidebar when it's closed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarCollapse {
    /// A strip of icons, with the labels as tooltips.
    #[default]
    Icons,
    /// Nothing; it slides out of the window.
    Offcanvas,
    /// It can't be closed.
    Never,
}

/// App navigation at the side of the window. Show it before the rest of the page, like an egui
/// panel, and paint the page's background before both so the glass has something behind it.
#[must_use = "call show"]
pub struct Sidebar<'a> {
    open: &'a mut bool,
    id: Id,
    side: SidebarSide,
    variant: SidebarVariant,
    collapse: SidebarCollapse,
    width: f32,
    shortcut: Option<KeyboardShortcut>,
}

impl<'a> Sidebar<'a> {
    pub fn new(open: &'a mut bool) -> Self {
        Self {
            open,
            id: Id::unique("ferriglass sidebar"),
            side: SidebarSide::default(),
            variant: SidebarVariant::default(),
            collapse: SidebarCollapse::default(),
            width: 240.0,
            shortcut: Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::B)),
        }
    }

    /// Needed when there is more than one sidebar.
    pub fn id(mut self, id: Id) -> Self {
        self.id = id;
        self
    }

    pub fn side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }

    pub fn variant(mut self, variant: SidebarVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn collapse(mut self, collapse: SidebarCollapse) -> Self {
        self.collapse = collapse;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Toggles the sidebar. Cmd+B or Ctrl+B by default.
    pub fn shortcut(mut self, shortcut: Option<KeyboardShortcut>) -> Self {
        self.shortcut = shortcut;
        self
    }

    /// Returns `None` while the sidebar is completely hidden.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        content: impl FnOnce(&mut SidebarUi<'_>) -> R,
    ) -> Option<InnerResponse<R>> {
        let fixed = self.collapse == SidebarCollapse::Never;
        if !fixed
            && let Some(shortcut) = self.shortcut
            && ui.input_mut(|i| i.consume_shortcut(&shortcut))
        {
            *self.open = !*self.open;
        }
        let shown = ui
            .ctx()
            .animate_bool_responsive(self.id, *self.open || fixed);
        let offcanvas = self.collapse == SidebarCollapse::Offcanvas;
        if offcanvas && shown <= 0.0 {
            return None;
        }

        let (margin, radius) = match self.variant {
            SidebarVariant::Floating => (10.0, GlassTheme::get(ui.ctx()).radius),
            SidebarVariant::Docked => (0.0, 0.0),
        };
        // Offcanvas keeps its layout while it slides; the icon strip really gets narrower.
        let (width, taken, expanded) = if offcanvas {
            (self.width, shown * (self.width + 2.0 * margin), 1.0)
        } else {
            let width = lerp(ICON_WIDTH..=self.width, shown);
            (width, width + 2.0 * margin, shown)
        };
        let panel = match self.side {
            SidebarSide::Left => Panel::left(self.id),
            SidebarSide::Right => Panel::right(self.id),
        };
        let result = panel
            .exact_size(taken)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::NONE)
            .show(ui, |ui| {
                let space = ui.max_rect();
                let left = match self.side {
                    SidebarSide::Left => space.right() - margin - width,
                    SidebarSide::Right => space.left() + margin,
                };
                let rect = Rect::from_x_y_ranges(
                    left..=left + width,
                    space.top() + margin..=space.bottom() - margin,
                );
                // Clicks must not reach a page that runs beneath the sidebar. Sensing only drags
                // would start one at once, and then no row ever looks pressed.
                let sense = Sense::CLICK | Sense::DRAG;
                ui.interact(rect, self.id.with("background"), sense);
                let colors = GlassTheme::colors(ui);
                // The panel would clip the shadow.
                let mut painter = ui.painter().clone();
                painter.set_clip_rect(ui.ctx().content_rect());
                Glass::new(colors.thick)
                    .radius(radius)
                    .paint(&painter, rect);

                let mut builder = UiBuilder::new()
                    .max_rect(rect.shrink(PADDING))
                    .ui_stack_info(Glass::stack_info());
                builder.accessibility_role = Some(Role::Navigation);
                ui.scope_builder(builder, |ui| {
                    ui.set_clip_rect(rect.shrink(1.0).intersect(ui.ctx().content_rect()));
                    ui.visuals_mut().override_text_color = Some(colors.text);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    content(&mut SidebarUi {
                        ui,
                        id: self.id,
                        expanded,
                        indent: 0.0,
                    })
                })
                .inner
            });
        Some(result)
    }
}

/// One entry of a sidebar.
#[must_use = "pass it to SidebarUi::item"]
pub struct SidebarItem {
    label: String,
    icon: Option<String>,
    badge: Option<String>,
    selected: bool,
}

impl SidebarItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            badge: None,
            selected: false,
        }
    }

    /// A character from any installed font. Without one, the closed sidebar shows the first
    /// letter of the label.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Short text at the end of the row, such as a count.
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

/// Adds the parts of a sidebar.
pub struct SidebarUi<'u> {
    pub ui: &'u mut Ui,
    id: Id,
    expanded: f32,
    indent: f32,
}

impl SidebarUi<'_> {
    /// From 0, only icons, to 1, fully open. Use it to hide custom content that doesn't fit.
    pub fn expanded(&self) -> f32 {
        self.expanded
    }

    pub fn header<R>(&mut self, content: impl FnOnce(&mut SidebarUi<'_>) -> R) -> R {
        let result = content(&mut self.reborrow());
        self.ui.add_space(8.0);
        result
    }

    /// The scrolling middle part.
    pub fn content<R>(&mut self, content: impl FnOnce(&mut SidebarUi<'_>) -> R) -> R {
        let footer = self
            .ui
            .data(|d| d.get_temp::<f32>(self.footer_id()))
            .unwrap_or(0.0);
        let height = (self.ui.available_height() - footer).max(0.0);
        let (id, expanded, indent) = (self.id, self.expanded, self.indent);
        // egui would fade to the colour of a plain panel, which shows on glass.
        self.ui.spacing_mut().scroll.fade.strength = 0.0;
        ScrollArea::vertical()
            .id_salt(id)
            .max_height(height)
            .auto_shrink(false)
            .show(self.ui, |ui| {
                content(&mut SidebarUi {
                    ui,
                    id,
                    expanded,
                    indent,
                })
            })
            .inner
    }

    /// Pinned to the bottom. Call it after `content`.
    pub fn footer<R>(&mut self, content: impl FnOnce(&mut SidebarUi<'_>) -> R) -> R {
        let top = self.ui.cursor().top();
        self.ui.add_space(8.0);
        let result = content(&mut self.reborrow());
        let height = self.ui.min_rect().bottom() - top + self.ui.spacing().item_spacing.y;
        // `content` is laid out first, so it needs to know the height from the last pass.
        let id = self.footer_id();
        let before = self.ui.data(|d| d.get_temp::<f32>(id));
        if before != Some(height) {
            self.ui.data_mut(|d| d.insert_temp(id, height));
            self.ui.ctx().request_discard("sidebar footer changed size");
        }
        result
    }

    pub fn group<R>(
        &mut self,
        label: impl Into<String>,
        content: impl FnOnce(&mut SidebarUi<'_>) -> R,
    ) -> R {
        let colors = GlassTheme::colors(self.ui);
        // The heading shrinks away, so the icons move up when the sidebar closes.
        let size = vec2(self.ui.available_width(), 26.0 * self.expanded);
        let (rect, _) = self.ui.allocate_exact_size(size, Sense::hover());
        self.ui.painter().text(
            pos2(rect.left() + 10.0, rect.center().y),
            Align2::LEFT_CENTER,
            label.into(),
            FontId::proportional(12.0),
            colors.muted.gamma_multiply(self.expanded),
        );
        let result = content(&mut self.reborrow());
        self.ui.add_space(10.0);
        result
    }

    pub fn item(&mut self, item: SidebarItem) -> Response {
        self.row(item, None)
    }

    /// An item that shows or hides more items when clicked. It starts out open.
    pub fn submenu<R>(
        &mut self,
        item: SidebarItem,
        content: impl FnOnce(&mut SidebarUi<'_>) -> R,
    ) -> Option<R> {
        let id = self.ui.make_persistent_id(("submenu", &item.label));
        let mut open = self.ui.data(|d| d.get_temp(id)).unwrap_or(true);
        if self.row(item, Some(open)).clicked() {
            open = !open;
            self.ui.data_mut(|d| d.insert_temp(id, open));
        }
        // There is no room for a second level in the icon strip.
        (open && self.expanded > 0.5).then(|| {
            let mut inner = self.reborrow();
            inner.indent += 18.0;
            content(&mut inner)
        })
    }

    fn row(&mut self, item: SidebarItem, submenu: Option<bool>) -> Response {
        let SidebarItem {
            label,
            icon,
            badge,
            selected,
        } = item;
        let expanded = self.expanded;
        let ui = &mut *self.ui;
        let colors = GlassTheme::colors(ui);
        let size = vec2(ui.available_width(), ROW);
        let (space, response) = ui.allocate_exact_size(size, Sense::click());
        response
            .widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), selected, &label));
        if let Some(open) = submenu {
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_expanded(open));
        }

        if ui.is_rect_visible(space) {
            let rect = space.with_min_x(space.left() + self.indent * expanded);
            // Follows the curve of the panel around it.
            let radius = (GlassTheme::get(ui.ctx()).radius - PADDING).max(0.0);
            if selected {
                ui.painter().rect_filled(rect, radius, colors.fill);
            }
            let hover = ui
                .ctx()
                .animate_bool(response.id.with("hover"), response.hovered());
            let press = ui.ctx().animate_bool(
                response.id.with("press"),
                response.is_pointer_button_down_on(),
            );
            let hover = if selected { 0.0 } else { hover };
            let fill = colors.fill.gamma_multiply(0.6 * hover + 0.6 * press);
            ui.painter().rect_filled(rect, radius, fill);
            if response.has_focus() {
                ui.painter().rect_stroke(
                    rect,
                    radius,
                    Stroke::new(2.0, colors.accent),
                    StrokeKind::Inside,
                );
            }

            let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
            let middle = rect.center().y;
            let fade = |color: Color32| color.gamma_multiply(expanded);
            let has_icon = icon.is_some();
            let symbol = icon.unwrap_or_else(|| label.chars().take(1).collect());
            painter.text(
                pos2(rect.left() + ROW / 2.0, middle),
                Align2::CENTER_CENTER,
                symbol,
                FontId::proportional(17.0),
                if has_icon {
                    colors.accent_text
                } else {
                    colors.text.gamma_multiply(1.0 - expanded)
                },
            );

            let mut end = rect.right() - 10.0;
            if let Some(open) = submenu {
                let turn = ui.ctx().animate_bool(response.id.with("turn"), open);
                chevron(&painter, pos2(end - 4.0, middle), turn, fade(colors.muted));
                end -= 16.0;
            }
            if let Some(badge) = badge {
                let font = FontId::proportional(12.0);
                let color = fade(if selected { colors.text } else { colors.muted });
                let anchor = pos2(end, middle);
                let area = painter.text(anchor, Align2::RIGHT_CENTER, badge, font, color);
                end = area.left() - 6.0;
            }
            let start = rect.left() + if has_icon { ROW + 4.0 } else { 10.0 };
            let text_area = Rect::from_x_y_ranges(start..=end.max(start), rect.y_range());
            painter
                .with_clip_rect(text_area.intersect(painter.clip_rect()))
                .text(
                    pos2(start, middle),
                    Align2::LEFT_CENTER,
                    &label,
                    FontId::proportional(14.0),
                    fade(colors.text),
                );
        }
        if expanded < 0.5 {
            tooltip(&response, label);
        }
        response
    }

    fn reborrow(&mut self) -> SidebarUi<'_> {
        SidebarUi {
            ui: self.ui,
            id: self.id,
            expanded: self.expanded,
            indent: self.indent,
        }
    }

    fn footer_id(&self) -> Id {
        self.id.with("footer")
    }
}

/// Points right when `turn` is 0 and down when it's 1.
fn chevron(painter: &egui::Painter, center: egui::Pos2, turn: f32, color: Color32) {
    let rotation = egui::emath::Rot2::from_angle(turn * std::f32::consts::FRAC_PI_2);
    let points = [vec2(-2.0, -4.0), vec2(2.0, 0.0), vec2(-2.0, 4.0)];
    let points = points.map(|p| center + rotation * p).to_vec();
    painter.line(points, Stroke::new(1.5, color));
}

/// A button that opens and closes the sidebar. It can go anywhere on the page.
pub fn sidebar_trigger(ui: &mut Ui, open: &mut bool) -> Response {
    let colors = GlassTheme::colors(ui);
    let (rect, mut response) = ui.allocate_exact_size(vec2(ROW, ROW), Sense::click());
    if response.clicked() {
        *open = !*open;
        response.mark_changed();
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), "Toggle sidebar"));
    let hover = ui
        .ctx()
        .animate_bool(response.id.with("hover"), response.hovered());
    let fill = colors.fill.gamma_multiply(hover);
    ui.painter().rect_filled(rect, ROW / 2.0, fill);
    if response.has_focus() {
        let stroke = Stroke::new(2.0, colors.accent);
        ui.painter()
            .rect_stroke(rect, ROW / 2.0, stroke, StrokeKind::Inside);
    }
    let icon = Rect::from_center_size(rect.center(), vec2(18.0, 14.0));
    let stroke = Stroke::new(1.5, colors.text);
    ui.painter()
        .rect_stroke(icon, 3.5, stroke, StrokeKind::Inside);
    ui.painter()
        .vline(icon.left() + 6.0, icon.y_range().shrink(1.0), stroke);
    response
}
