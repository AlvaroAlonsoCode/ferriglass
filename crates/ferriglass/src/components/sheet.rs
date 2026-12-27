use egui::{Align2, Context, Id, Modal, Ui, WidgetText, vec2};

use crate::{GlassTheme, parts::ModalPanel};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetSide {
    Left,
    #[default]
    Right,
}

/// A panel that slides in over the page from one side. Escape or a click outside closes it.
#[must_use = "call show"]
pub struct Sheet<'a> {
    open: &'a mut bool,
    title: String,
    description: Option<WidgetText>,
    side: SheetSide,
    width: f32,
    dismissible: bool,
}

impl<'a> Sheet<'a> {
    pub fn new(open: &'a mut bool, title: impl Into<String>) -> Self {
        Self {
            open,
            title: title.into(),
            description: None,
            side: SheetSide::default(),
            width: 320.0,
            dismissible: true,
        }
    }

    pub fn description(mut self, description: impl Into<WidgetText>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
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

    /// Call it every frame, also while closed, so it can slide. Returns `None` once it's gone.
    /// Call `ui.close()` inside to close it.
    pub fn show<R>(self, ctx: &Context, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        const MARGIN: f32 = ModalPanel::MARGIN;
        let id = Id::unique(("ferriglass sheet", &self.title));
        let shown = ctx.animate_bool_responsive(id, *self.open);
        if shown <= 0.0 {
            return None;
        }
        let theme = GlassTheme::get(ctx);
        let padding = ModalPanel::padding(&theme);
        let hidden = (1.0 - shown) * (self.width + 2.0 * MARGIN);
        let (align, offset) = match self.side {
            SheetSide::Left => (Align2::LEFT_TOP, MARGIN - hidden),
            SheetSide::Right => (Align2::RIGHT_TOP, hidden - MARGIN),
        };
        let area = Modal::default_area(id)
            .constrain(false)
            .anchor(align, vec2(offset, MARGIN));
        let panel = ModalPanel::new(id, self.title)
            .area(area)
            .description(self.description)
            .width(self.width - 2.0 * padding)
            .tall()
            .dismissible(self.dismissible)
            .shown(shown);
        Some(panel.show(ctx, self.open, content))
    }
}
