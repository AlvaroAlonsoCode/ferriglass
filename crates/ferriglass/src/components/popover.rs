use egui::{Frame, InnerResponse, Popup, PopupCloseBehavior, RectAlign, Response, Ui};

use crate::{Glass, GlassTheme, parts::opening};

/// Glass content that opens when its trigger is clicked.
#[must_use = "call show"]
pub struct Popover<'a> {
    trigger: &'a Response,
    align: RectAlign,
    close: PopupCloseBehavior,
}

impl<'a> Popover<'a> {
    pub fn new(trigger: &'a Response) -> Self {
        Self {
            trigger,
            align: RectAlign::BOTTOM_START,
            close: PopupCloseBehavior::CloseOnClickOutside,
        }
    }

    pub fn align(mut self, align: RectAlign) -> Self {
        self.align = align;
        self
    }

    pub fn close_behavior(mut self, close: PopupCloseBehavior) -> Self {
        self.close = close;
        self
    }

    /// Returns `None` while the popover is closed.
    pub fn show<R>(self, content: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
        let progress = opening(self.trigger);
        Popup::from_toggle_button_response(self.trigger)
            .align(self.align)
            .close_behavior(self.close)
            .gap(8.0)
            .frame(Frame::NONE)
            .show(|ui| {
                let theme = GlassTheme::get(ui.ctx());
                let colors = GlassTheme::colors(ui);
                Glass::new(colors.glass.panel)
                    .radius(theme.radius.menu)
                    .inner_margin(theme.padding * 0.8)
                    .opening(self.trigger.interact_rect, progress)
                    .show(ui, content)
                    .inner
            })
    }
}
