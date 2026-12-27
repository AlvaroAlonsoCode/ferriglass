use egui::{
    FontId, Id, InnerResponse, Margin, RichText, Role, Sense, TextWrapMode, Ui, WidgetInfo,
    WidgetText, pos2, vec2,
};

use crate::{Glass, GlassTheme};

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
            ui.spacing_mut().item_spacing.x = 8.0;
            let id = ui.scope_id().with("trailing");
            let mut row = ToolbarRow {
                ui,
                id,
                titled: false,
                trailing: None,
            };
            let result = content(&mut row);
            row.finish();
            result
        })
    }
}

/// Adds the parts of a [`Toolbar::row`], from the leading to the trailing edge.
pub struct ToolbarRow<'u> {
    pub ui: &'u mut Ui,
    id: Id,
    titled: bool,
    /// Where the part after the flexible space starts.
    trailing: Option<f32>,
}

impl ToolbarRow<'_> {
    /// Controls that do something similar or change the same thing. Use icons or text in it, but
    /// not both.
    pub fn group<R>(&mut self, content: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        Toolbar::new().show(self.ui, content)
    }

    /// Says where people are, in a word or two. It isn't on glass, so it needs a calm background.
    pub fn title(&mut self, title: impl Into<String>) {
        self.titled = true;
        let title = title.into();
        let ui = &mut *self.ui;
        let trailing = ui.data(|d| d.get_temp::<f32>(self.id)).unwrap_or_default();
        let theme = GlassTheme::get(ui.ctx());
        let color = GlassTheme::colors(ui).text;
        let galley = WidgetText::from(RichText::new(&title).color(color)).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            (ui.available_width() - trailing - 16.0).max(0.0),
            FontId::proportional(theme.text.headline),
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
    }
}
