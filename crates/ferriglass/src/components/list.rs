use egui::{
    Align, Align2, Color32, FontId, Frame, InnerResponse, Layout, Margin, Rect, Response, RichText,
    Role, Sense, Stroke, StrokeKind, TextWrapMode, Ui, UiBuilder, WidgetInfo, WidgetText, pos2,
    vec2,
};

use crate::{
    GlassTheme, Radii,
    parts::{Plate, focus_ring},
};

const SIDE: f32 = 16.0;
const ICON: f32 = 32.0;
/// Between the edge of the list and the highlight of a row.
const INSET: f32 = 4.0;

/// Rows that belong together, such as a group of settings.
#[derive(Default)]
#[must_use = "call show"]
pub struct List {
    title: Option<String>,
    footer: Option<String>,
    width: Option<f32>,
}

impl List {
    pub fn new() -> Self {
        Self::default()
    }

    /// Above the rows, and outside their background.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// An explanation beneath the rows.
    pub fn footer(mut self, footer: impl Into<String>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    /// By default it's as wide as the space available.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn show<R>(
        self,
        ui: &mut Ui,
        content: impl FnOnce(&mut ListUi<'_>) -> R,
    ) -> InnerResponse<R> {
        let colors = GlassTheme::colors(ui);
        let theme = GlassTheme::get(ui.ctx());
        let width = self.width.unwrap_or(ui.available_width());
        let builder = UiBuilder::new()
            .layout(Layout::top_down(Align::Min))
            .accessibility_role(Role::List);
        ui.scope_builder(builder, |ui| {
            ui.set_max_width(width);
            ui.spacing_mut().item_spacing.y = 6.0;
            let caption = |ui: &mut Ui, text: RichText| {
                let margin = Margin::symmetric(SIDE as i8, 0);
                Frame::NONE.inner_margin(margin).show(ui, |ui| {
                    ui.add(egui::Label::new(text).wrap());
                });
            };
            if let Some(title) = self.title {
                let title = RichText::new(title).size(theme.text.body).strong();
                caption(ui, title.color(colors.text));
            }
            let result = Plate::group(ui)
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    content(&mut ListUi { ui, first: true })
                })
                .inner;
            if let Some(footer) = self.footer {
                let footer = RichText::new(footer).size(theme.text.caption);
                caption(ui, footer.color(colors.muted));
            }
            result
        })
    }
}

/// What a row says. A plain string works too, for one with only a label.
#[must_use = "pass it to ListUi"]
pub struct ListRow {
    label: String,
    help: Option<String>,
    icon: Option<String>,
    icon_color: Option<Color32>,
    value: Option<String>,
}

impl ListRow {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            help: None,
            icon: None,
            icon_color: None,
            value: None,
        }
    }

    /// A second line in small text.
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// A character from any installed font.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Instead of the accent colour.
    pub fn icon_color(mut self, color: Color32) -> Self {
        self.icon_color = Some(color);
        self
    }

    /// What it's set to now, at the end of the row.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }
}

impl<T: Into<String>> From<T> for ListRow {
    fn from(label: T) -> Self {
        Self::new(label)
    }
}

/// Adds the rows of a [`List`].
pub struct ListUi<'u> {
    pub ui: &'u mut Ui,
    first: bool,
}

impl ListUi<'_> {
    /// A row with a control at the end, such as a switch.
    pub fn row<R>(
        &mut self,
        row: impl Into<ListRow>,
        control: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        self.add(row.into(), false, control)
    }

    /// A row that only shows something.
    pub fn text(&mut self, row: impl Into<ListRow>) -> Response {
        self.add(row.into(), false, |_| ()).response
    }

    /// A row that leads to more, with an arrow at the end.
    pub fn link(&mut self, row: impl Into<ListRow>) -> Response {
        self.add(row.into(), true, |_| ()).response
    }

    fn add<R>(
        &mut self,
        row: ListRow,
        link: bool,
        control: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        let first = std::mem::replace(&mut self.first, false);
        let ui = &mut *self.ui;
        let colors = GlassTheme::colors(ui);
        let theme = GlassTheme::get(ui.ctx());
        let width = ui.available_width();
        let id = ui.next_auto_id();
        // The text wraps before the control, which is laid out later.
        let end_id = id.with("end");
        let end = ui.data(|d| d.get_temp::<f32>(end_id)).unwrap_or(0.0);
        let start = SIDE + if row.icon.is_some() { ICON } else { 0.0 };
        let room = (width - start - end - 2.0 * SIDE).max(40.0);
        let layout = |text: &str, size: f32, color: Color32| {
            let text = text.to_owned();
            ui.painter()
                .layout(text, FontId::proportional(size), color, room)
        };
        let label = layout(&row.label, theme.text.body, colors.text);
        let help = row
            .help
            .map(|help| layout(&help, theme.text.caption, colors.muted));
        let text_height = label.size().y + help.as_ref().map_or(0.0, |help| help.size().y + 2.0);

        let sense = if link { Sense::click() } else { Sense::hover() };
        let size = vec2(width, (text_height + 16.0).max(theme.control_height + 10.0));
        let (rect, response) = ui.allocate_exact_size(size, sense);
        if link {
            response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), &row.label));
            let ctx = ui.ctx();
            let hover = ctx.animate_bool(response.id.with("hover"), response.hovered());
            let held = response.is_pointer_button_down_on();
            let press = ctx.animate_bool(response.id.with("press"), held);
            let area = rect.shrink(INSET);
            let radius = Radii::inside(theme.radius.card, INSET);
            let fill = colors.fill.gamma_multiply(0.6 * hover + 0.6 * press);
            ui.painter().rect_filled(area, radius, fill);
            if response.has_focus() {
                focus_ring(ui, area, radius, StrokeKind::Inside);
            }
        } else {
            response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &row.label));
        }

        if !first {
            let line = Stroke::new(1.0, colors.separator);
            let columns = rect.left() + start..=rect.right() - SIDE;
            ui.painter().hline(columns, rect.top(), line);
        }
        if let Some(icon) = row.icon {
            ui.painter().text(
                pos2(rect.left() + SIDE + 10.0, rect.center().y),
                Align2::CENTER_CENTER,
                icon,
                FontId::proportional(theme.text.headline),
                row.icon_color.unwrap_or(colors.accent_text),
            );
        }
        let mut at = pos2(rect.left() + start, rect.center().y - text_height / 2.0);
        let label_height = label.size().y;
        ui.painter().galley(at, label, colors.text);
        if let Some(help) = help {
            at.y += label_height + 2.0;
            ui.painter().galley(at, help, colors.muted);
        }

        let mut right = rect.right() - SIDE;
        if link {
            let tip = pos2(right, rect.center().y);
            let arrow = [vec2(-4.0, -4.0), vec2(0.0, 0.0), vec2(-4.0, 4.0)];
            let arrow = arrow.map(|p| tip + p).to_vec();
            ui.painter().line(arrow, Stroke::new(1.5, colors.muted));
            right -= 14.0;
        }
        if let Some(value) = row.value {
            let galley = WidgetText::from(RichText::new(value).color(colors.muted)).into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                width / 2.0,
                FontId::proportional(theme.text.body),
            );
            right -= galley.size().x;
            let at = pos2(right, rect.center().y - galley.size().y / 2.0);
            ui.painter().galley(at, galley, colors.muted);
            right -= 10.0;
        }
        let space = Rect::from_x_y_ranges(rect.left() + start..=right, rect.y_range());
        let builder = UiBuilder::new()
            .id_salt(id)
            .max_rect(space)
            .layout(Layout::right_to_left(Align::Center));
        let mut child = ui.new_child(builder);
        let inner = control(&mut child);
        let used = child.min_rect();
        let taken = rect.right() - SIDE - right
            + if used.width() > 0.0 {
                used.width()
            } else {
                0.0
            };
        if (taken - end).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(end_id, taken));
            ui.ctx()
                .request_discard("control of a list row changed size");
        }
        InnerResponse::new(inner, response)
    }
}
