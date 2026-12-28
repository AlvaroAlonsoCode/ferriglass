use std::ops::RangeInclusive;

use egui::{
    Align2, Color32, CursorIcon, FontId, Frame, Id, InnerResponse, Key, KeyboardShortcut,
    Modifiers, Panel, Rect, Response, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder,
    WidgetInfo, lerp, pos2,
    text::{LayoutJob, TextWrapping},
    vec2,
};

use super::tooltip::tooltip;
use crate::{Glass, GlassTheme, Material, Radii, parts::focus_ring};

const ROW: f32 = 36.0;
/// What a second line adds to a row.
const HELP: f32 = 16.0;
const PADDING: f32 = 10.0;
/// Around a floating sidebar.
const MARGIN: f32 = 10.0;
const ICON_WIDTH: f32 = ROW + 2.0 * PADDING;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarVariant {
    /// A pane from the top of the window to the bottom, with a thin line beside the page.
    #[default]
    Docked,
    /// A rounded panel of liquid glass with a gap around it.
    Floating,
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
    resizable: Option<RangeInclusive<f32>>,
    min_page: Option<f32>,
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
            resizable: None,
            min_page: None,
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

    /// Lets people drag the edge to a width in this range, which is kept between runs if the app
    /// saves egui's memory. A double click goes back to [`Self::width`].
    pub fn resizable(mut self, range: RangeInclusive<f32>) -> Self {
        self.resizable = Some(range);
        self
    }

    /// Close on its own when a narrower window would leave the page less than this, and open again
    /// when there is room. People can still open it in between.
    pub fn min_page_width(mut self, width: f32) -> Self {
        self.min_page = Some(width);
        self
    }

    /// Toggles the sidebar. Cmd+B or Ctrl+B by default.
    pub fn shortcut(mut self, shortcut: Option<KeyboardShortcut>) -> Self {
        self.shortcut = shortcut;
        self
    }

    /// The gap around it.
    pub(super) fn margin(&self) -> f32 {
        match self.variant {
            SidebarVariant::Docked => 0.0,
            SidebarVariant::Floating => MARGIN,
        }
    }

    /// Returns `None` while the sidebar is completely hidden.
    pub fn show<R>(
        mut self,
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
        let usual = self.width;
        let width_id = self.id.with("width");
        if let Some(range) = &self.resizable {
            let saved = ui.data_mut(|d| d.get_persisted(width_id));
            self.width = saved.unwrap_or(usual).clamp(*range.start(), *range.end());
        }
        let margin = self.margin();
        if !fixed && let Some(page) = self.min_page {
            let narrow = ui.available_width() < self.width + 2.0 * margin + page;
            self.fold(ui, narrow);
        }
        let shown = ui
            .ctx()
            .animate_bool_responsive(self.id, *self.open || fixed);
        let offcanvas = self.collapse == SidebarCollapse::Offcanvas;
        if offcanvas && shown <= 0.0 {
            return None;
        }

        let radii = GlassTheme::get(ui.ctx()).radius;
        let docked = self.variant == SidebarVariant::Docked;
        // A docked sidebar has no corners for its rows to follow, so they look like those of a menu.
        let (radius, row_radius) = if docked {
            (0.0, Radii::inside(radii.menu, PADDING))
        } else {
            (radii.panel, Radii::inside(radii.panel, PADDING))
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
                let material = if docked {
                    // Bending the page would only show along the edges of the window.
                    Material {
                        highlight: 0.0,
                        shadow: 0.0,
                        ..colors.material.surface
                    }
                } else {
                    colors.glass.panel
                };
                Glass::new(material).radius(radius).paint(&painter, rect);
                if docked {
                    let x = match self.side {
                        SidebarSide::Left => rect.right() - 0.5,
                        SidebarSide::Right => rect.left() + 0.5,
                    };
                    painter.vline(x, rect.y_range(), Stroke::new(1.0, colors.separator));
                }

                let mut builder = UiBuilder::new()
                    .max_rect(rect.shrink(PADDING))
                    .ui_stack_info(Glass::stack_info());
                builder.accessibility_role = Some(Role::Navigation);
                let result = ui.scope_builder(builder, |ui| {
                    ui.set_clip_rect(rect.shrink(1.0).intersect(ui.ctx().content_rect()));
                    ui.visuals_mut().override_text_color = Some(colors.text);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    content(&mut SidebarUi {
                        ui,
                        id: self.id,
                        expanded,
                        indent: 0.0,
                        row_radius,
                    })
                });
                if let Some(range) = self.resizable
                    && shown >= 1.0
                {
                    resize(ui, width_id, rect, self.side, range, usual);
                }
                result.inner
            });
        Some(result)
    }

    /// Follows the window when it becomes too narrow or wide enough again, and otherwise leaves
    /// `open` to people.
    fn fold(&mut self, ui: &Ui, narrow: bool) {
        /// `reopen` says whether it was open before it closed on its own.
        #[derive(Clone, Copy, Default, PartialEq)]
        struct Fold {
            narrow: bool,
            reopen: bool,
        }
        let id = self.id.with("fold");
        let before: Fold = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        let mut now = before;
        now.narrow = narrow;
        if narrow && !before.narrow {
            now.reopen = *self.open;
            *self.open = false;
        } else if *self.open || !narrow {
            *self.open |= before.reopen && !narrow;
            now.reopen = false;
        }
        if now != before {
            ui.data_mut(|d| d.insert_temp(id, now));
        }
    }
}

/// The edge that can be dragged.
fn resize(ui: &Ui, id: Id, rect: Rect, side: SidebarSide, range: RangeInclusive<f32>, usual: f32) {
    let edge = match side {
        SidebarSide::Left => rect.right(),
        SidebarSide::Right => rect.left(),
    };
    let handle = Rect::from_x_y_ranges(edge - 4.0..=edge + 4.0, rect.y_range());
    let response = ui
        .interact(handle, id, Sense::CLICK | Sense::DRAG)
        .on_hover_and_drag_cursor(CursorIcon::ResizeHorizontal);
    if response.double_clicked() {
        ui.data_mut(|d| d.insert_persisted(id, usual));
        ui.ctx().request_repaint();
    } else if response.dragged()
        && let Some(pointer) = response.interact_pointer_pos()
    {
        let width = match side {
            SidebarSide::Left => pointer.x - rect.left(),
            SidebarSide::Right => rect.right() - pointer.x,
        };
        ui.data_mut(|d| d.insert_persisted(id, width.clamp(*range.start(), *range.end())));
        ui.ctx().request_repaint();
    }
}

/// One entry of a sidebar.
#[must_use = "pass it to SidebarUi::item"]
pub struct SidebarItem {
    label: String,
    help: Option<String>,
    icon: Option<String>,
    icon_color: Option<Color32>,
    badge: Option<String>,
    selected: bool,
}

impl SidebarItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            help: None,
            icon: None,
            icon_color: None,
            badge: None,
            selected: false,
        }
    }

    /// A second line in small text.
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// A character from any installed font. Without one, the closed sidebar shows the first
    /// letter of the label.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Instead of the accent colour, when the colour means something, such as a tag.
    pub fn icon_color(mut self, color: Color32) -> Self {
        self.icon_color = Some(color);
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
    row_radius: f32,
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
        let row_radius = self.row_radius;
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
                    row_radius,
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
        let font = GlassTheme::get(self.ui.ctx()).text.caption;
        // The heading shrinks away, so the icons move up when the sidebar closes.
        let size = vec2(self.ui.available_width(), 26.0 * self.expanded);
        let (rect, _) = self.ui.allocate_exact_size(size, Sense::hover());
        self.ui.painter().text(
            pos2(rect.left() + 10.0, rect.center().y),
            Align2::LEFT_CENTER,
            label.into(),
            FontId::proportional(font),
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
            help,
            icon,
            icon_color,
            badge,
            selected,
        } = item;
        let expanded = self.expanded;
        let ui = &mut *self.ui;
        let colors = GlassTheme::colors(ui);
        // The second line goes away with the text when the sidebar closes.
        let more = if help.is_some() { HELP * expanded } else { 0.0 };
        let size = vec2(ui.available_width(), ROW + more);
        let (space, response) = ui.allocate_exact_size(size, Sense::click());
        response
            .widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), selected, &label));
        if let Some(open) = submenu {
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_expanded(open));
        }
        if let Some(help) = help.clone() {
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_description(help));
        }

        if ui.is_rect_visible(space) {
            let rect = space.with_min_x(space.left() + self.indent * expanded);
            let theme = GlassTheme::get(ui.ctx());
            let radius = self.row_radius;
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
                focus_ring(ui, rect, radius, StrokeKind::Inside);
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
                FontId::proportional(theme.text.headline),
                if has_icon {
                    icon_color.unwrap_or(colors.accent_text)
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
                let font = FontId::proportional(theme.text.caption);
                let color = fade(if selected { colors.text } else { colors.muted });
                let anchor = pos2(end, middle);
                let area = painter.text(anchor, Align2::RIGHT_CENTER, badge, font, color);
                end = area.left() - 6.0;
            }
            let start = rect.left() + if has_icon { ROW + 4.0 } else { 10.0 };
            let text_area = Rect::from_x_y_ranges(start..=end.max(start), rect.y_range());
            let painter = painter.with_clip_rect(text_area.intersect(painter.clip_rect()));
            let room = text_area.width().max(1.0);
            let line = |text: &str, size: f32, color: Color32| {
                let font = FontId::proportional(size);
                let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
                job.wrap = TextWrapping::truncate_at_width(room);
                painter.layout_job(job)
            };
            let label = line(&label, theme.text.body, fade(colors.text));
            let help = help.map(|help| line(&help, theme.text.caption, fade(colors.muted)));
            let height = label.size().y + help.as_ref().map_or(0.0, |help| help.size().y);
            let mut at = pos2(start, middle - height / 2.0);
            let below = label.size().y;
            painter.galley(at, label, colors.text);
            if let Some(help) = help {
                at.y += below;
                painter.galley(at, help, colors.muted);
            }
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
            row_radius: self.row_radius,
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
    let side = GlassTheme::get(ui.ctx()).control_height;
    let (rect, mut response) = ui.allocate_exact_size(vec2(side, side), Sense::click());
    if response.clicked() {
        *open = !*open;
        response.mark_changed();
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), "Toggle sidebar"));
    let hover = ui
        .ctx()
        .animate_bool(response.id.with("hover"), response.hovered());
    let fill = colors.fill.gamma_multiply(hover);
    ui.painter().rect_filled(rect, side / 2.0, fill);
    if response.has_focus() {
        focus_ring(ui, rect, side / 2.0, StrokeKind::Inside);
    }
    let icon = Rect::from_center_size(rect.center(), vec2(18.0, 14.0));
    let stroke = Stroke::new(1.5, colors.text);
    ui.painter()
        .rect_stroke(icon, icon.height() / 4.0, stroke, StrokeKind::Inside);
    ui.painter()
        .vline(icon.left() + 6.0, icon.y_range().shrink(1.0), stroke);
    response
}
