//! Draws the overview image in docs/components.md, so it always shows the real components.
#![cfg(target_os = "macos")]

mod common;

use std::{fs, path::Path};

use egui::{
    Align2, Color32, ColorImage, CornerRadius, FontId, Key, KeyboardShortcut, Modifiers, Popup,
    Rect, TextureOptions, Theme, Ui, UiBuilder, Vec2, pos2, vec2,
};
use egui_kittest::{Harness, SnapshotOptions, SnapshotResults, kittest::Queryable as _};
use ferriglass::components::{
    app_shell::AppShell,
    avatar::Avatar,
    badge::{Badge, BadgeVariant},
    button::Button,
    card::Card,
    checkbox::Checkbox,
    dialog::Dialog,
    dropdown_menu::{DropdownMenu, MenuItem},
    expanding_button::ExpandingButton,
    input::Input,
    label::Label,
    list::{List, ListRow},
    number_field::NumberField,
    popover::Popover,
    search_field::SearchField,
    select::Select,
    separator::Separator,
    sheet::Sheet,
    sidebar::{Sidebar, SidebarItem, sidebar_trigger},
    skeleton::Skeleton,
    slider::Slider,
    switch::Switch,
    tabs::Tabs,
    textarea::Textarea,
    toolbar::{Toolbar, ToolbarAction},
    tooltip::tooltip,
    wheel::Wheel,
};

const TILE: Vec2 = vec2(400.0, 210.0);
const COLUMNS: usize = 3;
const GAP: f32 = 24.0;
const CAPTION: f32 = 30.0;

/// Paint an example in a space of the given size, centred in the tile.
fn centered(ui: &mut Ui, size: [f32; 2], content: impl FnOnce(&mut Ui)) {
    let rect = Rect::from_center_size(ui.ctx().content_rect().center(), size.into());
    ui.scope_builder(UiBuilder::new().max_rect(rect), content);
}

/// Without the margin that the test harness leaves around everything.
fn in_window(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    let builder = UiBuilder::new().max_rect(ui.ctx().content_rect());
    ui.scope_builder(builder, content);
}

fn example(name: &str, ui: &mut Ui) {
    match name {
        "app_shell" => in_window(ui, |ui| {
            AppShell::new().show(ui, |shell| {
                shell.sidebar(Sidebar::new(&mut false), |bar| {
                    for (icon, name) in [("🏠", "Home"), ("🔍", "Search"), ("✉", "Inbox")] {
                        bar.item(SidebarItem::new(name).icon(icon).selected(name == "Home"));
                    }
                });
                shell.toolbar(|bar| {
                    bar.group(|ui| sidebar_trigger(ui, &mut false));
                    bar.flexible_space();
                    bar.group(|ui| {
                        ui.add(Button::icon("★", "Favourite").ghost());
                        ui.add(Button::icon("📋", "Copy").ghost());
                    });
                });
                shell.page("home", |page| {
                    page.hero(
                        TILE.y,
                        |ui, rect| {
                            let sky = Color32::from_rgb(64, 120, 255);
                            ui.painter().rect_filled(rect, 0.0, sky);
                            for (x, size, color) in [
                                (0.12, 60.0, Color32::from_rgb(255, 189, 46)),
                                (0.45, 90.0, Color32::from_rgb(255, 94, 87)),
                                (0.9, 110.0, Color32::from_rgb(40, 200, 120)),
                            ] {
                                let center = rect.lerp_inside(vec2(x, 0.55));
                                ui.painter().circle_filled(center, size / 2.0, color);
                            }
                        },
                        |_| {},
                    );
                });
            });
        }),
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
                .actions(|actions| {
                    actions.cancel("Cancel");
                    actions.destructive("Delete");
                })
                .show(ui.ctx(), |_| ());
        }
        "input" => centered(ui, [220.0, 84.0], |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;
            ui.add(Input::new(&mut String::new(), "Search").hint("Search"));
            ui.add(Input::new(&mut "ferris".to_owned(), "Name"));
        }),
        "number_field" => centered(ui, [204.0, 30.0], |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                ui.add(
                    NumberField::new(&mut 29.97, 1.0..=60.0, "Rate")
                        .suffix(" fps")
                        .decimals(2),
                );
                ui.add(NumberField::new(&mut 640, 1..=1920, "Width").suffix(" px"));
            });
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
        "toolbar" => centered(ui, [340.0, 112.0], |ui| {
            ui.spacing_mut().item_spacing.y = 24.0;
            Toolbar::new().show(ui, |ui| {
                ui.add(Button::new("Undo").ghost());
                ui.add(Button::new("Redo").ghost());
                ui.add(Button::new("Share").ghost());
            });
            Toolbar::row(ui, |bar| {
                bar.title("Photos");
                bar.flexible_space();
                bar.actions(&[
                    ToolbarAction::new("★", "Favourite"),
                    ToolbarAction::new("📋", "Copy"),
                    ToolbarAction::new("📷", "Add a photo"),
                    ToolbarAction::new("🗑", "Delete"),
                ]);
                bar.main_action("Share");
            });
        }),
        "list" => centered(ui, [280.0, 154.0], |ui| {
            List::new().title("Network").show(ui, |list| {
                let wifi = ListRow::new("Wi-Fi").icon("📶");
                list.row(wifi, |ui| ui.add(Switch::new(&mut true, "Wi-Fi")));
                list.link(ListRow::new("Storage").icon("💾").value("12 GB"));
                list.text(ListRow::new("Version").icon("ℹ").value("0.1"));
            });
        }),
        "search_field" => centered(ui, [220.0, 84.0], |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;
            ui.add(SearchField::new(&mut String::new()).hint("Search mail"));
            ui.add(SearchField::new(&mut "ferris".to_owned()).hint("Search people"));
        }),
        "expanding_button" => centered(ui, [174.0, 90.0], |ui| {
            ui.spacing_mut().item_spacing.y = 18.0;
            for mut open in [false, true] {
                ui.push_id(open, |ui| {
                    ExpandingButton::new(&mut open, "➕", "Add")
                        .action("📷", "Photo")
                        .action("📋", "Note")
                        .action("★", "Favourite")
                        .show(ui)
                });
            }
        }),
        "wheel" => centered(ui, [320.0, 152.0], |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                for (title, mut value, unit) in [("Every", 30, "s"), ("Distance", 20, "px")] {
                    Card::new().title(title).width(116.0).show(ui, |ui| {
                        Wheel::new(&mut value, title)
                            .options((0..12).map(|i| i * 5), |v| format!("{v} {unit}"))
                            .width(116.0)
                            .show(ui)
                    });
                }
            });
        }),
        "tooltip" => centered(ui, [80.0, 76.0], |ui| {
            tooltip(&ui.add(Button::new("Share")), "Send a link");
        }),
        "avatar" => centered(ui, [176.0, 48.0], |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                for name in ["Ferris Crab", "Ada Lovelace", "Grace Hopper"] {
                    ui.add(Avatar::new(name).size(48.0));
                }
            });
        }),
        "badge" => centered(ui, [236.0, 22.0], |ui| {
            ui.horizontal(|ui| {
                ui.add(Badge::new("Draft"));
                ui.add(Badge::new("New").variant(BadgeVariant::Accent));
                ui.add(Badge::new("Failed").variant(BadgeVariant::Destructive));
                ui.add(Badge::new("v0.1").variant(BadgeVariant::Outline));
            });
        }),
        "checkbox" => centered(ui, [130.0, 62.0], |ui| {
            ui.add(Checkbox::new(&mut true, "Remember me"));
            ui.add(Checkbox::new(&mut false, "Send updates"));
        }),
        "dropdown_menu" => centered(ui, [190.0, 176.0], |ui| {
            let trigger = ui.add(Button::new("File"));
            Popup::open_id(ui.ctx(), Popup::default_response_id(&trigger));
            DropdownMenu::new(&trigger).show(|menu| {
                let copy = KeyboardShortcut::new(Modifiers::CTRL, Key::C);
                menu.item(MenuItem::new("Copy").icon("📋").shortcut(copy));
                menu.item(MenuItem::new("Paste").enabled(false));
                menu.separator();
                menu.item(MenuItem::new("Delete").icon("🗑").destructive());
            });
        }),
        "label" => centered(ui, [220.0, 84.0], |ui| {
            Label::new("Email")
                .required()
                .help("We only use it to sign you in")
                .show(ui, |ui| {
                    ui.add(Input::new(&mut "ferris@example.com".to_owned(), "Email"))
                });
        }),
        "select" => centered(ui, [200.0, 130.0], |ui| {
            let id = ui.next_auto_id();
            Popup::open_id(ui.ctx(), id.with("popup"));
            Select::new(&mut 1, "Fruit")
                .option(0, "Apple")
                .option(1, "Pear")
                .show(ui);
        }),
        "separator" => centered(ui, [240.0, 80.0], |ui| {
            ui.visuals_mut().override_text_color = Some(ferriglass::GlassTheme::colors(ui).text);
            ui.label("ferriglass");
            ui.add(Separator::horizontal());
            ui.horizontal(|ui| {
                ui.label("Docs");
                ui.add(Separator::vertical());
                ui.label("Source");
                ui.add(Separator::vertical());
                ui.label("Decisions");
            });
        }),
        "sheet" => {
            Sheet::new(&mut true, "Filters")
                .description("Choose what to show")
                .width(230.0)
                .show(ui.ctx(), |ui| {
                    ui.add(Checkbox::new(&mut true, "Favourites"));
                    ui.add(Checkbox::new(&mut false, "Archived"));
                });
        }
        "sidebar" => {
            Sidebar::new(&mut true).width(180.0).show(ui, |bar| {
                bar.group("Library", |bar| {
                    bar.item(SidebarItem::new("Home").icon("🏠").selected(true));
                    bar.item(SidebarItem::new("Search").icon("🔍"));
                    let inbox = SidebarItem::new("Inbox").icon("✉").badge("12");
                    bar.item(inbox.help("2 new today"));
                });
            });
            let rect = ui.available_rect_before_wrap();
            ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                Sidebar::new(&mut false)
                    .id(egui::Id::unique("closed"))
                    .show(ui, |bar| {
                        for (icon, name) in [
                            ("🏠", "Home"),
                            ("🔍", "Search"),
                            ("✉", "Inbox"),
                            ("⚙", "Settings"),
                        ] {
                            bar.item(SidebarItem::new(name).icon(icon).selected(name == "Home"));
                        }
                    });
            });
        }
        "skeleton" => centered(ui, [236.0, 56.0], |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                ui.add(Skeleton::circle(56.0));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 10.0;
                    ui.add_space(6.0);
                    ui.add(Skeleton::new([164.0, 16.0]));
                    ui.add(Skeleton::new([110.0, 16.0]));
                });
            });
        }),
        "textarea" => centered(ui, [260.0, 84.0], |ui| {
            let mut text = "Ferris swims sideways\nthrough the liquid glass.".to_owned();
            ui.add(Textarea::new(&mut text, "Notes"));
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
    // Flat shapes show the blur well and keep the image small.
    for (i, x) in [0.12, 0.5, 0.88].into_iter().enumerate() {
        let y = if (i + index).is_multiple_of(2) {
            0.25
        } else {
            0.8
        };
        let center = area.min + area.size() * vec2(x, y);
        let color = colors[(index + i) % colors.len()];
        ui.painter().circle_filled(center, 62.0, color);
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
    let title = |name: &str| name[..1].to_uppercase() + &name[1..].replace('_', " ");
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
        let mut harness: Harness<'_> = common::builder(size.into(), theme)
            .with_pixels_per_point(1.5)
            .build_ui(|ui| {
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
