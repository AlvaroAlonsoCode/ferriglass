//! Text has to stay readable on glass whatever is behind it.
#![cfg(target_os = "macos")]

mod common;

use egui::{Color32, Rect, Theme, pos2, vec2};
use egui_kittest::Harness;
use ferriglass::{Glass, GlassTheme, Material, Palette};

const CELL: f32 = 100.0;
const BACKDROPS: [Color32; 8] = [
    Color32::BLACK,
    Color32::WHITE,
    Color32::from_gray(128),
    Color32::from_rgb(255, 0, 0),
    Color32::from_rgb(0, 200, 0),
    Color32::from_rgb(0, 0, 255),
    Color32::from_rgb(255, 220, 0),
    Color32::from_rgb(176, 82, 222),
];

fn luminance(color: Color32) -> f32 {
    let [r, g, b, _] = egui::Rgba::from(color).to_array();
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The colour in the middle of a piece of glass over each backdrop.
fn seen(theme: Theme, material: Material) -> Vec<Color32> {
    let size = [CELL * BACKDROPS.len() as f32, CELL];
    let mut harness: Harness<'_> = common::builder(size, theme).build_ui(|ui| {
        for (i, color) in BACKDROPS.into_iter().enumerate() {
            let cell = Rect::from_min_size(pos2(i as f32 * CELL, 0.0), vec2(CELL, CELL));
            ui.painter().rect_filled(cell, 0.0, color);
        }
        for i in 0..BACKDROPS.len() {
            let cell = Rect::from_min_size(pos2(i as f32 * CELL, 0.0), vec2(CELL, CELL));
            Glass::new(material).paint(ui.painter(), cell.shrink(15.0));
        }
    });
    harness.run_steps(3);
    let image = harness.render().expect("render");
    (0..BACKDROPS.len() as u32)
        .map(|i| {
            let [r, g, b, _] = image.get_pixel(i * 200 + 100, 100).0;
            Color32::from_rgb(r, g, b)
        })
        .collect()
}

#[test]
fn text_is_readable_on_glass() {
    let theme = GlassTheme::default();
    let mut failed = Vec::new();
    for mode in [Theme::Light, Theme::Dark] {
        let p: &Palette = theme.palette(mode == Theme::Dark);
        let panel = vec![
            ("text", p.text, 4.5),
            ("muted", p.muted, 4.5),
            ("destructive_text", p.destructive_text, 4.5),
            ("accent_text", p.accent_text, 4.5),
        ];
        let on_accent = vec![("on_accent", p.on_accent, 4.5)];
        let checks = [
            (
                "glass.control",
                p.glass.control,
                vec![("text", p.text, 4.5)],
            ),
            ("glass.panel", p.glass.panel, panel.clone()),
            ("material.surface", p.material.surface, panel),
            (
                "material.edge",
                p.material.edge,
                vec![("text", p.text, 4.5)],
            ),
            (
                "accent",
                p.glass.control.accented(p.accent),
                on_accent.clone(),
            ),
            (
                "destructive",
                p.glass.control.accented(p.destructive),
                on_accent,
            ),
        ];
        for (name, material, texts) in checks {
            for (backdrop, glass) in BACKDROPS.into_iter().zip(seen(mode, material)) {
                if name == "glass.panel" {
                    // A selected row: its label, and its icon, which needs less contrast.
                    let row = glass.blend(p.fill);
                    for (text, color, wanted) in
                        [("text", p.text, 4.5), ("accent_text", p.accent_text, 3.0)]
                    {
                        let ratio = contrast(color, row);
                        if ratio < wanted {
                            failed.push(format!(
                                "{mode:?} selected row: {text} is {ratio:.1} over {backdrop:?}"
                            ));
                        }
                    }
                }
                if name == "glass.control" {
                    let ratio = contrast(p.muted, backdrop.blend(p.field));
                    if ratio < 4.5 {
                        failed.push(format!(
                            "{mode:?} field: a hint is {ratio:.1} over {backdrop:?}"
                        ));
                    }
                }
                for (text, color, wanted) in &texts {
                    let ratio = contrast(*color, glass);
                    if ratio < *wanted {
                        failed.push(format!(
                            "{mode:?} {name}: {text} is {ratio:.1} over {backdrop:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "\n{}", failed.join("\n"));
}

#[test]
fn control_edges_are_visible() {
    let theme = GlassTheme::default();
    let mut failed = Vec::new();
    for mode in [Theme::Light, Theme::Dark] {
        let p = theme.palette(mode == Theme::Dark);
        let page = p.page.to_opaque();
        // What `surface` looks like on a plain page.
        let [r, g, b, a] = p.material.surface.tint.to_srgba_unmultiplied();
        let card = page.blend(Color32::from_rgba_unmultiplied(r, g, b, a));
        for (name, behind) in [("page", page), ("card", card)] {
            let ratio = contrast(behind.blend(p.outline), behind);
            if ratio < 3.0 {
                failed.push(format!("{mode:?}: an outline is {ratio:.1} on the {name}"));
            }
        }
    }
    assert!(failed.is_empty(), "\n{}", failed.join("\n"));
}
