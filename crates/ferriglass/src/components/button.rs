use egui::{
    Color32, FontId, Response, Role, Sense, StrokeKind, TextWrapMode, Ui, Vec2, Widget, WidgetInfo,
    WidgetText, vec2,
};

use crate::{Glass, GlassTheme, parts::focus_ring};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Glass,
    /// Tinted with the accent colour, for the main action.
    Prominent,
    Destructive,
    /// No glass until hovered, for buttons inside a toolbar or card.
    Ghost,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

/// A capsule button. On a dialog or another glass surface it's a flat colour instead of glass.
#[must_use = "add it with ui.add"]
pub struct Button {
    text: WidgetText,
    /// Set for a button that only shows an icon.
    label: Option<String>,
    variant: ButtonVariant,
    size: ButtonSize,
    min_size: Vec2,
}

impl Button {
    pub fn new(text: impl Into<WidgetText>) -> Self {
        Self {
            text: text.into(),
            label: None,
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            min_size: Vec2::ZERO,
        }
    }

    /// A round button with a character from any installed font. `label` is what screen readers
    /// announce; it isn't painted.
    pub fn icon(icon: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            label: Some(label.into()),
            ..Self::new(icon.into())
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn prominent(self) -> Self {
        self.variant(ButtonVariant::Prominent)
    }

    pub fn destructive(self) -> Self {
        self.variant(ButtonVariant::Destructive)
    }

    pub fn ghost(self) -> Self {
        self.variant(ButtonVariant::Ghost)
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// For buttons that have to line up with something.
    pub fn min_size(mut self, min_size: impl Into<Vec2>) -> Self {
        self.min_size = min_size.into();
        self
    }
}

impl Widget for Button {
    fn ui(self, ui: &mut Ui) -> Response {
        let colors = GlassTheme::colors(ui);
        let theme = GlassTheme::get(ui.ctx());
        let base = theme.control_height;
        let (height, padding) = match self.size {
            ButtonSize::Small => (base * 0.8, 10.0),
            ButtonSize::Medium => (base, 14.0),
            ButtonSize::Large => (base * 1.25, 20.0),
        };
        let height = height.max(self.min_size.y);
        let round = self.label.is_some();
        let font = if round {
            theme.text.headline
        } else {
            theme.text.body
        };
        let label = self.label.unwrap_or_else(|| self.text.text().to_owned());
        // A surrounding card sets its own text colour, which would win over the variant's.
        let inherited = ui.visuals_mut().override_text_color.take();
        let galley = self.text.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            FontId::proportional(font),
        );
        ui.visuals_mut().override_text_color = inherited;
        let width = if round {
            height
        } else {
            (galley.size().x + 2.0 * padding).max(height)
        };
        let natural = vec2(width, height);
        let size = natural.max(self.min_size);
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
        response.set_intrinsic_size(natural);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), &label));

        if ui.is_rect_visible(rect) {
            let hover = ui
                .ctx()
                .animate_bool(response.id.with("hover"), response.hovered());
            let press = ui.ctx().animate_bool(
                response.id.with("press"),
                response.is_pointer_button_down_on(),
            );
            let (accent, text) = match self.variant {
                ButtonVariant::Glass | ButtonVariant::Ghost => (None, colors.text),
                ButtonVariant::Prominent => (Some(colors.accent), colors.on_accent),
                ButtonVariant::Destructive => (Some(colors.destructive), colors.on_accent),
            };
            let mut material = match accent {
                Some(color) => colors.glass.control.accented(color),
                None => colors.glass.control,
            };
            material.highlight = (material.highlight + 0.35 * hover).min(1.0);
            material.blur *= 1.0 - 0.5 * press;

            let shape = rect.shrink(1.5 * press);
            let ghost = self.variant == ButtonVariant::Ghost;
            if ghost {
                let fill = colors.fill.gamma_multiply(hover + 0.5 * press);
                ui.painter().rect_filled(shape, height / 2.0, fill);
            } else if Glass::is_under(ui) {
                let fill =
                    accent.unwrap_or(colors.fill.gamma_multiply(1.0 + 0.5 * hover + 0.5 * press));
                ui.painter().rect_filled(shape, height / 2.0, fill);
            } else {
                Glass::new(material)
                    .radius(height)
                    .paint(ui.painter(), shape);
            }
            if !ghost && hover > 0.0 {
                let glow = Color32::from_white_alpha((16.0 * hover + 14.0 * press) as u8);
                ui.painter().rect_filled(shape, height / 2.0, glow);
            }
            if response.has_focus() {
                focus_ring(ui, shape, height / 2.0, StrokeKind::Outside);
            }
            ui.painter()
                .galley(rect.center() - galley.size() / 2.0, galley, text);
        }
        response
    }
}
