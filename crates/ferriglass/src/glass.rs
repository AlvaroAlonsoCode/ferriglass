use egui::{
    Color32, CornerRadius, Frame, InnerResponse, Margin, Painter, Rect, Shape, Stroke, StrokeKind,
    Ui, UiBuilder, UiStackInfo, epaint::RectShape, lerp,
};

use crate::{
    GlassTheme, Material,
    parts::Plate,
    render::{self, MAX_PARTS, Part},
};

const TAG: &str = "ferriglass";

/// What a `Ui` lies on, which decides whether controls there are glass. The nearest one counts, so a
/// picture on a card can be [`Ground::Open`] again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ground {
    /// A wallpaper, a picture or a page that scrolls beneath. Controls float over it as glass.
    #[default]
    Open,
    /// Plain content. Controls are flat, and groups such as cards are frosted.
    Page,
    /// A card, a pane or a panel, glass or frosted. Controls are flat, and groups are a faint fill.
    Surface,
}

impl Ground {
    pub fn of(ui: &Ui) -> Self {
        let mut parents = ui.stack().iter();
        let nearest = parents.find_map(|parent| parent.tags().get_downcast::<Self>(TAG));
        nearest.copied().unwrap_or_default()
    }

    /// Run `content` on this ground. It paints nothing itself.
    pub fn scope<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        ui.scope_builder(UiBuilder::new().ui_stack_info(self.stack_info()), content)
    }

    /// The same for a `Ui` that you build yourself.
    pub fn stack_info(self) -> UiStackInfo {
        UiStackInfo::default().with_tag_value(TAG, self)
    }
}

/// Shows what is beneath as it is. With a tint it's a flat colour.
const PLAIN: Material = Material {
    tint: Color32::TRANSPARENT,
    blur: 0.0,
    refraction: 0.0,
    bevel: 0.0,
    dispersion: 0.0,
    saturation: 1.0,
    luma: [0.0, 1.0],
    highlight: 0.0,
    shadow: 0.0,
    shadow_blur: 0.0,
    fallback: Color32::TRANSPARENT,
};

/// A glass surface. Components are built from it, and it also works as a plain container.
#[derive(Clone, Copy, Debug)]
#[must_use = "call show or paint"]
pub struct Glass {
    pub(crate) material: Material,
    radius: f32,
    inner_margin: Margin,
    pub(crate) mirror: Option<f32>,
    pub(crate) fade: f32,
    pub(crate) blend: f32,
    /// Painted instead of the glass where glass doesn't belong.
    pub(crate) flat: Option<Color32>,
    opening: Option<(Rect, f32)>,
}

impl Glass {
    pub fn new(material: Material) -> Self {
        Self {
            material,
            radius: 24.0,
            inner_margin: Margin::ZERO,
            mirror: None,
            fade: 0.0,
            blend: 0.0,
            flat: None,
            opening: None,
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

    /// Show what is on the other side of the vertical line at `x`, flipped, instead of what is
    /// beneath. Next to a picture it looks as if the picture went on.
    pub fn mirror(mut self, x: f32) -> Self {
        self.mirror = Some(x);
        self
    }

    /// Disappear gradually over this height at the bottom, for content that scrolls under a bar.
    pub fn fade(mut self, height: f32) -> Self {
        self.fade = height;
        self
    }

    /// Grow out of `from`, such as the button that opened it, as `progress` goes from 0 to 1.
    /// [`crate::parts::opening`] keeps track of the progress.
    pub fn opening(mut self, from: Rect, progress: f32) -> Self {
        self.opening = (progress < 1.0).then_some((from, progress.max(0.0)));
        self
    }

    /// Whether controls in `ui` should be flat: on any [`Ground`] but the open one.
    /// [`crate::parts::Plate`] takes care of it.
    pub fn is_under(ui: &Ui) -> bool {
        Ground::of(ui) != Ground::Open
    }

    /// Pass it to the builder of a `Ui` that you place on a surface yourself. [`Self::show`] already
    /// does.
    pub fn stack_info() -> UiStackInfo {
        Ground::Surface.stack_info()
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
            let builder = UiBuilder::new().ui_stack_info(Self::stack_info());
            ui.scope_builder(builder, |ui| {
                ui.visuals_mut().override_text_color = Some(text);
                if let Some((_, progress)) = self.opening {
                    // Late, when there is glass beneath most of it.
                    ui.multiply_opacity(progress.powi(3));
                }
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
        let (rect, radius) = match self.opening {
            Some((from, progress)) => {
                let start = from.size().min_elem() / 2.0;
                let radius = lerp(start..=self.radius, progress);
                (from.lerp_towards(&rect, progress), radius)
            }
            None => (rect, self.radius),
        };
        let radius = radius.min(rect.size().min_elem() / 2.0).max(0.0);
        if painter.opacity() <= 0.0 || !rect.is_positive() {
            return Shape::Noop;
        }
        if let Some(fill) = self.flat {
            return RectShape::filled(rect, radius, fill).into();
        }
        let theme = GlassTheme::get(painter.ctx());
        if !theme.reduce_transparency
            && !theme.increase_contrast
            && let Some(shape) =
                render::glass_shape(painter.ctx(), rect, radius, *self, painter.opacity(), &[])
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
        // Without light on its rim it's a blur over the page rather than a surface.
        let outline = if self.material.highlight <= 0.0 {
            Stroke::NONE
        } else {
            let gray = Color32::from_gray(128);
            Stroke::new(1.0, gray.gamma_multiply(if outlined { 1.0 } else { 0.35 }))
        };
        RectShape::new(
            rect,
            CornerRadius::same(radius.round().min(255.0) as u8),
            fill,
            outline,
            StrokeKind::Inside,
        )
        .into()
    }
}

/// Glass shapes that flow into each other, like drops, when they come close.
///
/// They are drawn as one surface, so they never show each other through the glass. This only draws
/// them where they are; [`crate::GlassFlow`] also moves them.
#[derive(Clone, Debug)]
#[must_use = "call show or paint"]
pub struct GlassContainer {
    glass: Glass,
    parts: Vec<Part>,
}

impl GlassContainer {
    pub fn new(material: Material) -> Self {
        Self {
            glass: Glass::new(material),
            parts: Vec::new(),
        }
        .spacing(12.0)
    }

    /// For the shapes of a control: glass, or flat where glass doesn't belong. See
    /// [`crate::parts::Plate`].
    pub fn control(ui: &Ui) -> Self {
        Self {
            glass: Plate::control(ui).glass(),
            parts: Vec::new(),
        }
        .spacing(12.0)
    }

    /// Shapes closer than this join. At 0 they only do when they touch.
    pub fn spacing(mut self, spacing: f32) -> Self {
        // Two edges meet halfway once each has moved a quarter of the blend.
        self.glass.blend = 2.0 * spacing.max(0.0);
        self
    }

    /// Add a shape. As in [`Glass::radius`], a large radius gives a capsule.
    ///
    /// There is room for 16. Any after that are left out, with a panic in debug builds.
    pub fn add(&mut self, rect: Rect, radius: f32) {
        let full = self.parts.len() >= MAX_PARTS;
        debug_assert!(!full, "a GlassContainer holds {MAX_PARTS} shapes at most");
        if rect.is_positive() && !full {
            let radius = radius.min(rect.size().min_elem() / 2.0).max(0.0);
            self.parts.push((rect, radius));
        }
    }

    /// Run `content`, which adds the shapes, and put the glass behind what it painted.
    pub fn show<R>(
        mut self,
        ui: &mut Ui,
        content: impl FnOnce(&mut Ui, &mut Self) -> R,
    ) -> InnerResponse<R> {
        let background = ui.painter().add(Shape::Noop);
        let builder = UiBuilder::new().ui_stack_info(Glass::stack_info());
        let result = ui.scope_builder(builder, |ui| content(ui, &mut self));
        let shape = self.shape(ui.painter());
        ui.painter().set(background, shape);
        result
    }

    /// Paint the shapes over everything painted so far.
    pub fn paint(&self, painter: &Painter) {
        painter.add(self.shape(painter));
    }

    /// The shape to hand to a painter, for glass that goes behind something already laid out.
    pub fn shape(&self, painter: &Painter) -> Shape {
        if painter.opacity() <= 0.0 {
            return Shape::Noop;
        }
        let bounds = self
            .parts
            .iter()
            .fold(Rect::NOTHING, |all, part| all | part.0);
        if !bounds.is_positive() {
            return Shape::Noop;
        }
        let radius = self.parts.iter().map(|part| part.1).fold(0.0, f32::max);
        let (ctx, opacity) = (painter.ctx(), painter.opacity());
        if let Some(fill) = self.glass.flat {
            // See-through shapes would get darker where they overlap, so draw them as one, like glass that
            // only has a colour.
            let mut glass = self.glass;
            glass.material = Material {
                tint: fill,
                ..PLAIN
            };
            if self.touching()
                && let Some(shape) =
                    render::glass_shape(ctx, bounds, radius, glass, opacity, &self.parts)
            {
                return shape;
            }
            let part = |&(rect, radius): &Part| RectShape::filled(rect, radius, fill).into();
            return Shape::Vec(self.parts.iter().map(part).collect());
        }
        let theme = GlassTheme::get(ctx);
        let solid = theme.reduce_transparency || theme.increase_contrast;
        if !solid
            && let Some(shape) =
                render::glass_shape(ctx, bounds, radius, self.glass, opacity, &self.parts)
        {
            return shape;
        }
        let plain =
            |&(rect, radius): &Part| self.glass.fallback(rect, radius, theme.increase_contrast);
        let mut shapes: Vec<Shape> = self.parts.iter().map(plain).collect();
        if self.touching() {
            // Cover the outlines that run through another shape.
            let inside = |shape: &Shape| match shape {
                Shape::Rect(outlined) if !outlined.stroke.is_empty() => {
                    let rect = outlined.rect.shrink(outlined.stroke.width);
                    let radius = outlined.corner_radius - outlined.stroke.width as u8;
                    Some(RectShape::filled(rect, radius, outlined.fill).into())
                }
                _ => None,
            };
            let covers: Vec<Shape> = shapes.iter().filter_map(inside).collect();
            shapes.extend(covers);
        }
        Shape::Vec(shapes)
    }

    /// Whether any two shapes are close enough to pull at each other.
    fn touching(&self) -> bool {
        let gap = self.glass.blend / 2.0;
        self.parts.iter().enumerate().any(|(i, (rect, _))| {
            let near = rect.expand(gap);
            self.parts[i + 1..]
                .iter()
                .any(|(other, _)| near.intersects(*other))
        })
    }
}
