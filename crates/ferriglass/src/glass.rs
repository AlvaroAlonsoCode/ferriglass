use egui::{
    Color32, CornerRadius, Frame, InnerResponse, Margin, Painter, Rect, Shape, Stroke, StrokeKind,
    Ui, UiBuilder, UiStackInfo, epaint::RectShape,
};

use crate::{GlassTheme, Material, render};

const TAG: &str = "ferriglass";

/// A glass surface. Components are built from it, and it also works as a plain container.
#[derive(Clone, Copy, Debug)]
#[must_use = "call show or paint"]
pub struct Glass {
    material: Material,
    radius: f32,
    inner_margin: Margin,
}

impl Glass {
    pub fn new(material: Material) -> Self {
        Self {
            material,
            radius: 24.0,
            inner_margin: Margin::ZERO,
        }
    }

    /// Clamped to half of the shorter side, so a large value gives a capsule.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn inner_margin(mut self, margin: impl Into<Margin>) -> Self {
        self.inner_margin = margin.into();
        self
    }

    /// Whether `ui` is inside a glass surface. Glass on top of glass is hard to read, so controls
    /// there should paint a flat colour instead.
    pub fn is_under(ui: &Ui) -> bool {
        ui.stack().iter().any(|parent| parent.tags().contains(TAG))
    }

    /// Pass it to the builder of a `Ui` that you place on glass yourself, for [`Self::is_under`].
    /// [`Self::show`] already does.
    pub fn stack_info() -> UiStackInfo {
        UiStackInfo::default().with_tag(TAG)
    }

    /// Paint the glass at `rect`, over everything painted so far.
    pub fn paint(&self, painter: &Painter, rect: Rect) {
        painter.add(self.shape(painter, rect));
    }

    /// Lay out `content` and put the glass behind it.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let background = ui.painter().add(Shape::Noop);
        let theme = GlassTheme::get(ui.ctx());
        let text = theme.palette(ui.visuals().dark_mode).text;
        let result = Frame::NONE.inner_margin(self.inner_margin).show(ui, |ui| {
            let mut builder = UiBuilder::new();
            if self.material.is_glass() {
                builder = builder.ui_stack_info(Self::stack_info());
            }
            ui.scope_builder(builder, |ui| {
                ui.visuals_mut().override_text_color = Some(text);
                content(ui)
            })
            .inner
        });
        let shape = self.shape(ui.painter(), result.response.rect);
        ui.painter().set(background, shape);
        result
    }

    /// The shape to hand to a painter, for glass that goes behind something already laid out.
    pub fn shape(&self, painter: &Painter, rect: Rect) -> Shape {
        let radius = self.radius.min(rect.size().min_elem() / 2.0).max(0.0);
        if painter.opacity() <= 0.0 || !rect.is_positive() {
            return Shape::Noop;
        }
        let theme = GlassTheme::get(painter.ctx());
        if !theme.reduce_transparency
            && !theme.increase_contrast
            && let Some(shape) = render::glass_shape(
                painter.ctx(),
                rect,
                radius,
                self.material,
                painter.opacity(),
            )
        {
            return shape;
        }
        self.fallback(rect, radius, theme.increase_contrast)
    }

    fn fallback(&self, rect: Rect, radius: f32, outlined: bool) -> Shape {
        // Tint the solid colour too, so an accent button is still recognisable.
        let [r, g, b, a] = self.material.tint.to_srgba_unmultiplied();
        let fill = self
            .material
            .fallback
            .blend(Color32::from_rgba_unmultiplied(r, g, b, a));
        RectShape::new(
            rect,
            CornerRadius::same(radius.round().min(255.0) as u8),
            fill,
            Stroke::new(
                1.0,
                Color32::from_gray(128).gamma_multiply(if outlined { 1.0 } else { 0.35 }),
            ),
            StrokeKind::Inside,
        )
        .into()
    }
}
