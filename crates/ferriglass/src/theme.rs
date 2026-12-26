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
}

/// Colours and materials for one mode, light or dark.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    /// Fill of a destructive control.
    pub destructive: Color32,
    /// Red text directly on glass, such as an error message.
    pub destructive_text: Color32,
    /// Unfilled parts of a control, such as a slider track.
    pub track: Color32,
    /// Dims the page behind a dialog.
    pub scrim: Color32,
    /// Controls and bars.
    pub regular: Material,
    /// Larger surfaces with text on them.
    pub thick: Material,
    /// Almost see-through, for moving parts such as a slider knob.
    pub clear: Material,
}

/// Design tokens shared by every component. Set them with [`GlassTheme::apply`].
#[derive(Clone, Debug, PartialEq)]
pub struct GlassTheme {
    pub light: Palette,
    pub dark: Palette,
    /// Corner radius of cards, dialogs and popovers.
    pub radius: f32,
    pub control_height: f32,
    pub padding: f32,
    /// Paint solid surfaces instead of glass.
    pub reduce_transparency: bool,
}

impl Default for GlassTheme {
    fn default() -> Self {
        let regular = Material {
            blur: 5.0,
            refraction: 28.0,
            bevel: 14.0,
            dispersion: 0.25,
            saturation: 1.4,
            tint: Color32::from_white_alpha(0),
            highlight: 0.8,
            shadow: 0.16,
            shadow_blur: 14.0,
            fallback: Color32::WHITE,
        };
        let light = Material {
            tint: Color32::from_rgba_unmultiplied(255, 255, 255, 90),
            fallback: Color32::from_rgba_unmultiplied(246, 247, 250, 244),
            ..regular
        };
        let dark = Material {
            tint: Color32::from_rgba_unmultiplied(22, 24, 32, 100),
            highlight: 0.55,
            shadow: 0.3,
            fallback: Color32::from_rgba_unmultiplied(44, 46, 54, 244),
            ..regular
        };
        let thick = |base: Material, alpha: u8| Material {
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
            ..base
        };
        Self {
            light: Palette {
                text: Color32::from_rgb(20, 22, 28),
                muted: Color32::from_rgb(72, 76, 88),
                accent: Color32::from_rgb(0, 102, 224),
                on_accent: Color32::WHITE,
                destructive: Color32::from_rgb(204, 32, 44),
                destructive_text: Color32::from_rgb(176, 20, 34),
                track: Color32::from_rgba_unmultiplied(90, 96, 112, 90),
                scrim: Color32::from_black_alpha(50),
                regular: light,
                thick: thick(light, 145),
                clear: clear(light),
            },
            dark: Palette {
                text: Color32::from_rgb(244, 245, 248),
                muted: Color32::from_rgb(190, 194, 206),
                accent: Color32::from_rgb(20, 112, 235),
                on_accent: Color32::WHITE,
                destructive: Color32::from_rgb(214, 48, 58),
                destructive_text: Color32::from_rgb(255, 158, 158),
                track: Color32::from_rgba_unmultiplied(200, 206, 224, 70),
                scrim: Color32::from_black_alpha(110),
                regular: dark,
                thick: thick(dark, 150),
                clear: clear(dark),
            },
            radius: 24.0,
            control_height: 36.0,
            padding: 18.0,
            reduce_transparency: false,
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
        *Self::get(ui.ctx()).palette(ui.visuals().dark_mode)
    }

    pub fn palette(&self, dark: bool) -> &Palette {
        if dark { &self.dark } else { &self.light }
    }
}

fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}
