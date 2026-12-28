//! Screenshots of every component. GPU output differs between platforms, so the
//! reference images are only compared on macOS.
#![cfg(target_os = "macos")]

mod common;

use backdrop::Wallpaper;
use common::{both_modes, both_modes_over};
use egui::{Popup, Rect, Sense, Theme, Vec2, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable as _};
use ferriglass::components::{
    button::{Button, ButtonSize},
    card::Card,
    dialog::Dialog,
    expanding_button::ExpandingButton,
    input::Input,
    list::{List, ListRow},
    number_field::NumberField,
    popover::Popover,
    select::Select,
    sidebar::{Sidebar, SidebarItem, SidebarSide, SidebarVariant},
    slider::Slider,
    switch::Switch,
    tabs::Tabs,
    toolbar::Toolbar,
    wheel::Wheel,
};
use ferriglass::{GlassContainer, GlassTheme, Ground};

#[test]
fn button() {
    both_modes("button", [460.0, 140.0], |ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(12.0);
        ui.horizontal(|ui| {
            ui.add(Button::new("Glass"));
            ui.add(Button::new("Prominent").prominent());
            ui.add(Button::new("Delete").destructive());
        });
        ui.horizontal(|ui| {
            ui.add(Button::new("Small").size(ButtonSize::Small));
            ui.add(Button::new("Large").size(ButtonSize::Large));
            ui.add_enabled(false, Button::new("Disabled"));
        });
    });
}

#[test]
fn card() {
    both_modes("card", [380.0, 220.0], |ui| {
        Card::new()
            .title("Weekend trip")
            .description("Three nights by the sea")
            .width(280.0)
            .show(ui, |ui| ui.add(Button::new("Book now").prominent()));
    });
}

#[test]
fn switch() {
    both_modes("switch", [200.0, 70.0], |ui| {
        ui.horizontal(|ui| {
            ui.add(Switch::new(&mut true, "Wi-Fi"));
            ui.add(Switch::new(&mut false, "Bluetooth"));
        });
    });
}

#[test]
fn slider() {
    both_modes("slider", [260.0, 70.0], |ui| {
        ui.add(Slider::new(&mut 0.4, 0.0..=1.0, "Volume"));
    });
}

#[test]
fn tabs() {
    both_modes("tabs", [360.0, 80.0], |ui| {
        Tabs::new(&mut 1)
            .tab(0, "Day")
            .tab(1, "Week")
            .tab(2, "Month")
            .show(ui);
    });
}

#[test]
fn input() {
    both_modes("input", [300.0, 130.0], |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 12.0);
        ui.add(Input::new(&mut String::new(), "Search").hint("Search"));
        ui.add(Input::new(&mut "ferris".to_owned(), "Name"));
    });
}

#[test]
fn number_field() {
    both_modes("number_field", [240.0, 70.0], |ui| {
        ui.horizontal(|ui| {
            ui.add(
                NumberField::new(&mut 29.97, 1.0..=60.0, "Rate")
                    .suffix(" fps")
                    .decimals(2),
            );
            let typing = ui.add(NumberField::new(&mut 640, 1..=1920, "Width").suffix(" px"));
            typing.request_focus();
        });
    });
}

#[test]
fn wheel() {
    both_modes_over(Wallpaper::Valley, "wheel", [340.0, 130.0], |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 20.0;
            for mut minutes in [15, 90] {
                Wheel::new(&mut minutes, "Stop after")
                    .options((1..96).map(|i| i * 15), |m| match (m / 60, m % 60) {
                        (0, m) => format!("{m} min"),
                        (h, 0) => format!("{h} h"),
                        (h, m) => format!("{h} h {m} min"),
                    })
                    .show(ui);
            }
        });
    });
}

#[test]
fn toolbar() {
    both_modes("toolbar", [320.0, 90.0], |ui| {
        Toolbar::new().show(ui, |ui| {
            ui.add(Button::new("Undo").ghost());
            ui.add(Button::new("Redo").ghost());
            ui.add(Button::new("Share").ghost());
        });
    });
}

#[test]
fn popover() {
    both_modes("popover", [320.0, 200.0], |ui| {
        let trigger = ui.add(Button::new("Options"));
        Popup::open_id(ui.ctx(), Popup::default_response_id(&trigger));
        Popover::new(&trigger).show(|ui| {
            ui.label("Sort by name");
            ui.label("Sort by date");
        });
    });
}

/// Straight on a picture, on a card, and in a row of a list.
#[test]
fn select() {
    both_modes_over(Wallpaper::Valley, "select", [560.0, 190.0], |ui| {
        let select = |ui: &mut egui::Ui, inline: bool| {
            let mut fruit = 1;
            let select = Select::new(&mut fruit, "Fruit")
                .option(0, "Apple")
                .option(1, "Pear")
                .width(180.0);
            if inline { select.inline() } else { select }.show(ui)
        };
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 24.0;
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 16.0;
                select(ui, false);
                Card::new().title("Order").width(180.0).show(ui, |ui| {
                    select(ui, false);
                });
            });
            List::new().title("Order").width(250.0).show(ui, |list| {
                list.row("Fruit", |ui| select(ui, true));
                list.text(ListRow::new("Price").value("€2"));
            });
        });
    });
}

/// The same controls floating, on a plain page, on a card, and on a picture within a card.
#[test]
fn grounds() {
    fn controls(ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing.y = 12.0;
        ui.horizontal(|ui| {
            ui.add(Button::new("Edit"));
            ui.add(Button::new("Save").prominent());
        });
        Tabs::new(&mut 0).tab(0, "Day").tab(1, "Week").show(ui);
        Select::new(&mut 0, "Fruit")
            .option(0, "Apple")
            .width(150.0)
            .show(ui);
        Toolbar::new().show(ui, |ui| {
            ui.add(Button::new("Undo").ghost());
            ui.add(Button::new("Redo").ghost());
        });
    }
    both_modes_over(Wallpaper::Dunes, "grounds", [860.0, 260.0], |ui| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 20.0;
            ui.vertical(|ui| {
                ui.add_space(18.0);
                controls(ui);
            });
            let page = egui::Frame::NONE
                .fill(GlassTheme::colors(ui).page)
                .inner_margin(18.0);
            page.show(ui, |ui| {
                Ground::Page.scope(ui, |ui| ui.vertical(controls));
            });
            Card::new().show(ui, controls);
            Card::new().show(ui, |ui| {
                let dark = ui.visuals().dark_mode;
                let (rect, _) = ui.allocate_exact_size([170.0, 180.0].into(), Sense::hover());
                Wallpaper::Lagoon.paint(ui.painter(), rect, dark, 0.0);
                let inside = egui::UiBuilder::new().max_rect(rect.shrink(12.0));
                ui.scope_builder(inside, |ui| Ground::Open.scope(ui, controls));
            });
        });
    });
}

#[test]
fn dialog() {
    both_modes("dialog", [460.0, 280.0], |ui| {
        Dialog::new(&mut true, "Delete this photo?")
            .description("You can't undo this.")
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.add(Button::new("Cancel"));
                    ui.add(Button::new("Delete").destructive());
                });
            });
    });
}

#[test]
fn merging() {
    both_modes_over(Wallpaper::Lagoon, "merging", [560.0, 170.0], |ui| {
        let material = GlassTheme::colors(ui).glass.control;
        for (i, gap) in [28.0, 14.0, 9.0, 0.0, -24.0].into_iter().enumerate() {
            let mut glass = GlassContainer::new(material);
            let top = Rect::from_min_size(pos2(28.0 + 80.0 * i as f32, 14.0), Vec2::splat(56.0));
            glass.add(top, 28.0);
            glass.add(top.translate(vec2(0.0, 56.0 + gap)), 28.0);
            glass.paint(ui.painter());
        }
        let mut glass = GlassContainer::new(material);
        let button = Rect::from_min_size(pos2(436.0, 14.0), vec2(100.0, 36.0));
        glass.add(button, 18.0);
        glass.add(
            Rect::from_min_size(pos2(454.0, 44.0), vec2(64.0, 100.0)),
            18.0,
        );
        glass.paint(ui.painter());
    });
}

/// Halfway, which is the part that settled screenshots don't show.
#[test]
fn opening() {
    let mut harness: Harness<'_, bool> = common::builder([460.0, 190.0], Theme::Light)
        .with_step_dt(0.02)
        .build_ui_state(
            |ui, open| {
                common::busy_background(ui);
                egui::Frame::NONE.inner_margin(20.0).show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        let trigger = ui.add(Button::new("Options"));
                        Popover::new(&trigger).show(|ui| {
                            ui.set_min_size(vec2(150.0, 90.0));
                            ui.label("Sort by name");
                        });
                        ui.add_space(100.0);
                        ExpandingButton::new(open, "➕", "Add")
                            .action("📷", "Photo")
                            .action("📋", "Note")
                            .action("★", "Favourite")
                            .show(ui);
                    });
                });
            },
            false,
        );
    // The harness turns animations off.
    harness
        .ctx
        .all_styles_mut(|style| style.animation_time = 0.1);
    harness.run_steps(8);
    harness.get_by_label("Options").click();
    *harness.state_mut() = true;
    harness.run_steps(3);
    harness.snapshot("opening");
}

#[test]
fn slider_held() {
    let mut harness: Harness<'_> = common::builder([260.0, 70.0], Theme::Light).build_ui(|ui| {
        common::busy_background(ui);
        egui::Frame::NONE.inner_margin(20.0).show(ui, |ui| {
            ui.add(Slider::new(&mut 0.4, 0.0..=1.0, "Volume"));
        });
    });
    harness.run_steps(2);
    let knob = harness.get_by_label("Volume").rect().center();
    harness.drag_at(knob);
    harness.run_steps(30);
    harness.snapshot("slider_held");
}

/// Open on the left, and closed to a strip of icons on the right.
fn sidebars(ui: &mut egui::Ui, variant: SidebarVariant) {
    let window = ui.ctx().content_rect();
    ui.scope_builder(egui::UiBuilder::new().max_rect(window), |ui| {
        Sidebar::new(&mut true)
            .variant(variant)
            .width(210.0)
            .show(ui, |bar| {
                bar.content(|bar| {
                    bar.group("Library", |bar| {
                        bar.item(SidebarItem::new("Home").icon("🏠").selected(true));
                        bar.item(SidebarItem::new("Search").icon("🔍"));
                        let inbox = SidebarItem::new("Inbox").icon("✉").badge("12");
                        bar.item(inbox.help("2 new today"));
                    });
                });
                bar.footer(|bar| bar.item(SidebarItem::new("Settings").icon("⚙")));
            });
        Sidebar::new(&mut false)
            .id(egui::Id::unique("closed"))
            .side(SidebarSide::Right)
            .variant(variant)
            .show(ui, |bar| {
                for (icon, name) in [("🏠", "Home"), ("🔍", "Search"), ("✉", "Inbox")] {
                    bar.item(SidebarItem::new(name).icon(icon).selected(name == "Home"));
                }
            });
    });
}

#[test]
fn sidebar() {
    both_modes_over(Wallpaper::Dunes, "sidebar", [560.0, 280.0], |ui| {
        sidebars(ui, SidebarVariant::Docked);
    });
}

#[test]
fn floating_sidebar() {
    both_modes_over(Wallpaper::Dunes, "floating_sidebar", [560.0, 280.0], |ui| {
        sidebars(ui, SidebarVariant::Floating);
    });
}

#[test]
fn sidebar_with_increased_contrast() {
    both_modes("sidebar_increased_contrast", [560.0, 280.0], |ui| {
        GlassTheme {
            increase_contrast: true,
            ..Default::default()
        }
        .apply(ui.ctx());
        sidebars(ui, SidebarVariant::Docked);
    });
}

#[test]
fn increased_contrast() {
    both_modes("increased_contrast", [460.0, 280.0], |ui| {
        GlassTheme {
            increase_contrast: true,
            ..Default::default()
        }
        .apply(ui.ctx());
        ui.spacing_mut().item_spacing.y = 12.0;
        Tabs::new(&mut 0).tab(0, "Day").tab(1, "Week").show(ui);
        ui.add(Input::new(&mut String::new(), "Search").hint("Search"));
        Card::new()
            .title("Weekend trip")
            .description("Three nights by the sea")
            .show(ui, |ui| ui.add(Button::new("Book now").prominent()));
    });
}
