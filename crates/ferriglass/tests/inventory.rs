//! Draws the overview image in docs/components.md, so it always shows the real components.
#![cfg(target_os = "macos")]

mod common;

use std::{fs, path::Path};

use egui::{
    Align2, Color32, ColorImage, CornerRadius, FontId, Mesh, Popup, Rect, Shape, TextureOptions,
    Theme, Ui, UiBuilder, Vec2, pos2, vec2,
};
use egui_kittest::{Harness, SnapshotOptions, SnapshotResults, kittest::Queryable as _};
use ferriglass::components::{
    button::Button, card::Card, dialog::Dialog, input::Input, popover::Popover, slider::Slider,
    switch::Switch, tabs::Tabs, toolbar::Toolbar, tooltip::tooltip,
};

const TILE: Vec2 = vec2(400.0, 210.0);
const COLUMNS: usize = 2;
const GAP: f32 = 24.0;
const CAPTION: f32 = 30.0;

/// Paint an example in a space of the given size, centred in the tile.
fn centered(ui: &mut Ui, size: [f32; 2], content: impl FnOnce(&mut Ui)) {
    let rect = Rect::from_center_size(ui.ctx().content_rect().center(), size.into());
    ui.scope_builder(UiBuilder::new().max_rect(rect), content);
}

fn example(name: &str, ui: &mut Ui) {
    match name {
        "button" => centered(ui, [262.0, 36.0], |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                ui.add(Button::new("Glass"));
                ui.add(Button::new("Prominent").prominent());
                ui.add(Button::new("Delete").destructive());
            });
        }),
        "card" => centered(ui, [286.0, 138.0], |ui| {
            Card::new()
                .title("Weekend trip")
                .description("Three nights by the sea")
                .width(250.0)
                .show(ui, |ui| ui.add(Button::new("Book now").prominent()));
        }),
        "dialog" => {
            Dialog::new(&mut true, "Delete this photo?")
                .description("You can't undo this.")
                .width(270.0)
                .show(ui.ctx(), |ui| {
                    ui.horizontal(|ui| {
                        ui.add(Button::new("Cancel"));
                        ui.add(Button::new("Delete").destructive());
                    });
                });
        }
        "input" => centered(ui, [220.0, 84.0], |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;
            ui.add(Input::new(&mut String::new(), "Search").hint("Search"));
            ui.add(Input::new(&mut "ferris".to_owned(), "Name"));
        }),
        "popover" => centered(ui, [140.0, 130.0], |ui| {
            let trigger = ui.add(Button::new("Options"));
            Popup::open_id(ui.ctx(), Popup::default_response_id(&trigger));
            Popover::new(&trigger).show(|ui| {
                ui.label("Sort by name");
                ui.label("Sort by date");
            });
        }),
        "slider" => centered(ui, [260.0, 30.0], |ui| {
            ui.add(Slider::new(&mut 0.6, 0.0..=1.0, "Volume").width(260.0));
        }),
        "switch" => centered(ui, [136.0, 30.0], |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 20.0;
                ui.add(Switch::new(&mut true, "Wi-Fi"));
                ui.add(Switch::new(&mut false, "Bluetooth"));
            });
        }),
        "tabs" => centered(ui, [220.0, 44.0], |ui| {
            Tabs::new(&mut 1)
                .tab(0, "Day")
                .tab(1, "Week")
                .tab(2, "Month")
                .show(ui);
        }),
        "toolbar" => centered(ui, [214.0, 44.0], |ui| {
            Toolbar::new().show(ui, |ui| {
                ui.add(Button::new("Undo").ghost());
                ui.add(Button::new("Redo").ghost());
                ui.add(Button::new("Share").ghost());
            });
        }),
        "tooltip" => centered(ui, [80.0, 76.0], |ui| {
            tooltip(&ui.add(Button::new("Share")), "Send a link");
        }),
        other => panic!("add an example of `{other}` to the inventory"),
    }
}

fn background(ui: &Ui, index: usize) {
    let area = ui.ctx().content_rect();
    let base = if ui.visuals().dark_mode { 24 } else { 226 };
    ui.painter()
        .rect_filled(area, 0.0, Color32::from_gray(base));
    let colors = [
        Color32::from_rgb(255, 94, 87),
        Color32::from_rgb(64, 120, 255),
        Color32::from_rgb(40, 200, 120),
        Color32::from_rgb(255, 189, 46),
        Color32::from_rgb(176, 82, 222),
    ];
    for (i, x) in [0.12, 0.5, 0.88].into_iter().enumerate() {
        let y = if (i + index).is_multiple_of(2) {
            0.3
        } else {
            0.75
        };
        let center = area.min + area.size() * vec2(x, y);
        let mut mesh = Mesh::default();
        mesh.colored_vertex(center, colors[(index + i) % colors.len()]);
        for step in 0..48 {
            let angle = step as f32 / 48.0 * std::f32::consts::TAU;
            mesh.colored_vertex(center + 130.0 * Vec2::angled(angle), Color32::TRANSPARENT);
            mesh.add_triangle(0, 1 + step, 1 + (step + 1) % 48);
        }
        ui.painter().add(Shape::mesh(mesh));
    }
}

fn tile(name: &str, index: usize, theme: Theme) -> ColorImage {
    let mut harness: Harness<'_> = common::builder(TILE.into(), theme).build_ui(|ui| {
        background(ui, index);
        example(name, ui);
    });
    harness.run_steps(4);
    if name == "tooltip" {
        harness.get_by_label("Share").hover();
        harness.run_steps(120);
    }
    let image = harness.render().expect("render");
    let size = [image.width() as usize, image.height() as usize];
    ColorImage::from_rgba_unmultiplied(size, image.as_raw())
}

#[test]
fn inventory() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = fs::read_dir(root.join("src/components"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned())
        .filter(|name| name != "mod")
        .collect();
    names.sort();

    let page = fs::read_to_string(root.join("../../docs/components.md")).unwrap();
    let title = |name: &str| name[..1].to_uppercase() + &name[1..];
    for name in &names {
        let heading = format!("\n## {}\n", title(name));
        assert!(
            page.contains(&heading),
            "add `{name}` to docs/components.md"
        );
    }

    let rows = names.len().div_ceil(COLUMNS) as f32;
    let cell = TILE + vec2(GAP, GAP + CAPTION);
    let size = vec2(COLUMNS as f32, rows) * cell + Vec2::splat(GAP);
    let options = SnapshotOptions::new().output_path(root.join("../../docs/images"));
    let mut results = SnapshotResults::new();
    for theme in [Theme::Light, Theme::Dark] {
        let tiles: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(i, name)| (title(name), tile(name, i, theme)))
            .collect();
        let mut textures = Vec::new();
        let mut harness: Harness<'_> = common::builder(size.into(), theme).build_ui(|ui| {
            if textures.is_empty() {
                textures = tiles
                    .iter()
                    .map(|(name, image)| {
                        ui.ctx()
                            .load_texture(name, image.clone(), TextureOptions::LINEAR)
                    })
                    .collect();
            }
            let dark = ui.visuals().dark_mode;
            // GitHub's own page colours, so the image blends in.
            let (page, ink) = if dark {
                (Color32::from_rgb(13, 17, 23), Color32::from_gray(235))
            } else {
                (Color32::WHITE, Color32::from_gray(30))
            };
            ui.painter().rect_filled(ui.ctx().content_rect(), 0.0, page);
            for (i, texture) in textures.iter().enumerate() {
                let at = vec2((i % COLUMNS) as f32, (i / COLUMNS) as f32) * cell;
                let min = pos2(GAP, GAP) + at;
                ui.painter().text(
                    min,
                    Align2::LEFT_TOP,
                    &tiles[i].0,
                    FontId::proportional(17.0),
                    ink,
                );
                let rect = Rect::from_min_size(min + vec2(0.0, CAPTION), TILE);
                egui::Image::new((texture.id(), TILE))
                    .corner_radius(CornerRadius::same(14))
                    .paint_at(ui, rect);
            }
        });
        harness.run_steps(3);
        let mode = if theme == Theme::Dark {
            "dark"
        } else {
            "light"
        };
        results.add(harness.try_snapshot_options(format!("components_{mode}"), &options));
    }
    results.unwrap();
}
