use std::sync::Arc;

use egui::{Color32, Context, Id, Ui};

/// How a glass surface treats what is behind it. Lengths are in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub blur: f32,
    /// How far the rim bends the background.
    pub refraction: f32,
    /// Width of the rim that refracts.
    pub bevel: f32,
    /// Colour fringing at the rim, from 0 to 1.
    pub dispersion: f32,
    pub saturation: f32,
    /// Darkest and lightest the background may get, from 0 to 1. Keeps text on it readable.
    pub luma: [f32; 2],
    /// Laid over the background; its alpha sets how opaque the glass is.
    pub tint: Color32,
    /// Strength of the light on the rim, from 0 to 1.
    pub highlight: f32,
    /// Opacity of the drop shadow, from 0 to 1.
    pub shadow: f32,
    pub shadow_blur: f32,
    /// Used instead of the glass when there is no wgpu or transparency is reduced.
    pub fallback: Color32,
}

impl Material {
    pub fn with_tint(mut self, tint: Color32) -> Self {
        self.tint = tint;
        self
    }

    pub fn with_shadow(mut self, shadow: f32) -> Self {
        self.shadow = shadow;
        self
    }

    /// Coloured glass, for the main action.
    pub fn accented(self, color: Color32) -> Self {
        self.with_tint(color.gamma_multiply(0.95))
    }

    /// Only liquid glass bends what is behind it.
    pub(crate) fn is_glass(&self) -> bool {
        self.refraction > 0.0
    }
}

/// Colours and materials for one mode, light or dark.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    /// The accent for icons and text directly on glass.
    pub accent_text: Color32,
    /// Fill of a destructive control.
    pub destructive: Color32,
    /// Red text directly on glass, such as an error message.
    pub destructive_text: Color32,
    /// Unfilled parts of a control, such as a slider track.
    pub track: Color32,
    /// Edge of a control that would be hard to find without it, such as an empty field.
    pub outline: Color32,
    /// Selected rows, and buttons that already sit on glass.
    pub fill: Color32,
    /// Behind what people type or pick in a form.
    pub field: Color32,
    /// Dims the page behind a dialog.
    pub scrim: Color32,
    /// Glass for controls and bars.
    pub regular: Material,
    /// Glass for larger panels with text on them.
    pub thick: Material,
    /// Almost see-through glass. It doesn't protect text, so keep it for moving parts and for
    /// controls over photos or video.
    pub clear: Material,
    /// Frosted but not glass, for content such as cards.
    pub surface: Material,
    /// The window behind everything else.
    pub page: Color32,
    /// Blurs the page where it scrolls under a bar. It has no edge or shadow of its own.
    pub edge: Material,
}

/// Design tokens shared by every component. Set them with [`GlassTheme::apply`].
#[derive(Clone, Debug, PartialEq)]
pub struct GlassTheme {
    pub light: Palette,
    pub dark: Palette,
    /// Corner radius of cards. Dialogs and sheets are rounder, popovers less so.
    pub radius: f32,
    pub control_height: f32,
    pub padding: f32,
    /// Paint solid surfaces instead of glass.
    pub reduce_transparency: bool,
    /// Solid surfaces with a clear outline, and stronger colours for secondary parts.
    pub increase_contrast: bool,
}

impl Default for GlassTheme {
    fn default() -> Self {
        let regular = Material {
            blur: 5.0,
            refraction: 28.0,
            bevel: 14.0,
            dispersion: 0.25,
            saturation: 1.4,
            luma: [0.35, 1.0],
            tint: Color32::from_white_alpha(0),
            highlight: 0.8,
            shadow: 0.16,
            shadow_blur: 14.0,
            fallback: Color32::WHITE,
        };
        let light = Material {
            tint: Color32::from_rgba_unmultiplied(255, 255, 255, 90),
            fallback: Color32::from_rgb(246, 247, 250),
            ..regular
        };
        let dark = Material {
            tint: Color32::from_rgba_unmultiplied(38, 40, 50, 100),
            luma: [0.0, 0.55],
            highlight: 0.55,
            shadow: 0.3,
            fallback: Color32::from_rgb(44, 46, 54),
            ..regular
        };
        let thick = |base: Material, alpha: u8, luma: [f32; 2]| Material {
            luma,
            blur: 12.0,
            refraction: 44.0,
            bevel: 22.0,
            tint: with_alpha(base.tint, alpha),
            shadow_blur: 28.0,
            ..base
        };
        let clear = |base: Material| Material {
            blur: 1.0,
            tint: with_alpha(base.tint, 24),
            saturation: 1.1,
            luma: [0.0, 1.0],
            ..base
        };
        let surface = |thick: Material| Material {
            refraction: 0.0,
            dispersion: 0.0,
            highlight: thick.highlight * 0.4,
            shadow: thick.shadow * 0.5,
            shadow_blur: 16.0,
            ..thick
        };
        let edge = |base: Material, luma: [f32; 2], page: Color32| Material {
            luma,
            blur: 12.0,
            refraction: 0.0,
            dispersion: 0.0,
            highlight: 0.0,
            shadow: 0.0,
            tint: with_alpha(page, 100),
            fallback: page,
            ..base
        };
        let (light_page, dark_page) = (
            Color32::from_rgb(246, 247, 250),
            Color32::from_rgb(22, 23, 28),
        );
        let (light_thick, dark_thick) = (
            thick(light, 145, [0.62, 1.0]),
            thick(dark, 150, [0.0, 0.44]),
        );
        Self {
            light: Palette {
                text: Color32::from_rgb(20, 22, 28),
                muted: Color32::from_rgb(72, 76, 88),
                accent: Color32::from_rgb(0, 102, 224),
                on_accent: Color32::WHITE,
                accent_text: Color32::from_rgb(0, 82, 192),
                destructive: Color32::from_rgb(204, 32, 44),
                destructive_text: Color32::from_rgb(176, 20, 34),
                track: Color32::from_rgba_unmultiplied(90, 96, 112, 90),
                outline: Color32::from_rgba_unmultiplied(90, 96, 112, 190),
                fill: Color32::from_rgba_unmultiplied(90, 96, 112, 44),
                field: Color32::from_rgba_unmultiplied(255, 255, 255, 205),
                scrim: Color32::from_black_alpha(50),
                regular: light,
                thick: light_thick,
                clear: clear(light),
                surface: surface(light_thick),
                page: light_page,
                edge: edge(light, [0.45, 1.0], light_page),
            },
            dark: Palette {
                text: Color32::from_rgb(244, 245, 248),
                muted: Color32::from_rgb(190, 194, 206),
                accent: Color32::from_rgb(10, 104, 226),
                on_accent: Color32::WHITE,
                accent_text: Color32::from_rgb(140, 192, 255),
                destructive: Color32::from_rgb(214, 48, 58),
                destructive_text: Color32::from_rgb(255, 158, 158),
                track: Color32::from_rgba_unmultiplied(200, 206, 224, 70),
                outline: Color32::from_rgba_unmultiplied(200, 206, 224, 130),
                fill: Color32::from_rgba_unmultiplied(200, 206, 224, 40),
                field: Color32::from_rgba_unmultiplied(16, 18, 24, 205),
                scrim: Color32::from_black_alpha(110),
                regular: dark,
                thick: dark_thick,
                clear: clear(dark),
                surface: surface(dark_thick),
                page: dark_page,
                edge: edge(dark, [0.0, 0.5], dark_page),
            },
            radius: 24.0,
            control_height: 36.0,
            padding: 18.0,
            reduce_transparency: false,
            increase_contrast: false,
        }
    }
}

impl GlassTheme {
    pub fn apply(self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(Id::NULL, Arc::new(self)));
        ctx.request_repaint();
    }

    /// The theme in use, or the default one if none was applied.
    pub fn get(ctx: &Context) -> Arc<Self> {
        ctx.data_mut(|d| {
            d.get_temp_mut_or_insert_with(Id::NULL, || Arc::new(Self::default()))
                .clone()
        })
    }

    /// The palette for the mode `ui` is in.
    pub fn colors(ui: &Ui) -> Palette {
        let theme = Self::get(ui.ctx());
        let mut colors = *theme.palette(ui.visuals().dark_mode);
        if theme.increase_contrast {
            colors.muted = colors.text;
            colors.track = colors.text.gamma_multiply(0.65);
            colors.outline = colors.text;
            colors.fill = colors.text.gamma_multiply(0.22);
            colors.field = colors.field.to_opaque();
        }
        colors
    }

    pub fn palette(&self, dark: bool) -> &Palette {
        if dark { &self.dark } else { &self.light }
    }
}

fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}
