mod common;

use std::cell::{Cell, RefCell};

use egui::{Color32, Key, Rect, Theme, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable as _};
use ferriglass::{
    Glass, GlassTheme,
    components::{
        button::Button, dialog::Dialog, input::Input, popover::Popover, slider::Slider,
        switch::Switch, tabs::Tabs, tooltip::tooltip,
    },
};

#[test]
fn glass_shows_the_content_beneath_it() {
    let below = Cell::new(Color32::from_rgb(220, 30, 30));
    let mut harness: Harness<'_> = common::builder([200.0, 200.0], Theme::Dark).build_ui(|ui| {
        let all = ui.ctx().content_rect();
        ui.painter().rect_filled(all, 0.0, below.get());
        let material = GlassTheme::colors(ui).clear.with_tint(Color32::TRANSPARENT);
        let rect = Rect::from_min_size(pos2(50.0, 50.0), vec2(100.0, 100.0));
        Glass::new(material).paint(ui.painter(), rect);
        // Painted later, so it must cover the glass and not show up inside it.
        let above = Rect::from_min_size(pos2(60.0, 90.0), vec2(20.0, 20.0));
        ui.painter().rect_filled(above, 0.0, Color32::GREEN);
    });
    let mut center = || {
        harness.run_steps(2);
        let image = harness.render().expect("render");
        assert_eq!(image.get_pixel(140, 200).0, [0, 255, 0, 255]);
        image.get_pixel(200, 200).0
    };

    let [r, g, b, _] = center();
    assert!(r > 180 && g < 60 && b < 60, "expected red, got {r} {g} {b}");
    below.set(Color32::from_rgb(30, 30, 220));
    let [r, g, b, _] = center();
    assert!(
        b > 180 && r < 60 && g < 60,
        "expected blue, got {r} {g} {b}"
    );
}

#[test]
fn works_without_a_renderer() {
    let mut harness = Harness::new_ui(|ui| {
        assert!(!ferriglass::is_installed(ui.ctx()));
        ui.add(Button::new("Plain"));
    });
    harness.run();
    harness.get_by_label("Plain");
}

#[test]
fn glass_outside_the_window_is_harmless() {
    let mut harness: Harness<'_> = common::builder([100.0, 100.0], Theme::Light).build_ui(|ui| {
        for x in [-60.0, 70.0, 400.0] {
            let rect = Rect::from_min_size(pos2(x, -20.0), vec2(80.0, 300.0));
            Glass::new(GlassTheme::colors(ui).regular).paint(ui.painter(), rect);
        }
    });
    harness.run_steps(2);
    harness.render().expect("render");
}

#[test]
fn button_clicks() {
    let clicks = Cell::new(0);
    let mut harness = Harness::new_ui(|ui| {
        if ui.add(Button::new("Save")).clicked() {
            clicks.set(clicks.get() + 1);
        }
    });
    harness.get_by_label("Save").click();
    harness.run();
    assert_eq!(clicks.get(), 1);
}

#[test]
fn switch_toggles() {
    let mut harness = Harness::new_ui_state(
        |ui, on| {
            ui.add(Switch::new(on, "Wi-Fi"));
        },
        false,
    );
    harness.get_by_label("Wi-Fi").click();
    harness.run();
    assert!(*harness.state());
}

#[test]
fn slider_moves_with_the_arrow_keys() {
    let mut harness = Harness::new_ui_state(
        |ui, value| {
            ui.add(Slider::new(value, 0.0..=10.0, "Volume"));
        },
        5.0,
    );
    harness.get_by_label("Volume").focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(*harness.state(), 5.5);
}

#[test]
fn tabs_select() {
    let mut harness = Harness::new_ui_state(
        |ui, tab| {
            Tabs::new(tab).tab(0, "Day").tab(1, "Week").show(ui);
        },
        0,
    );
    harness.get_by_label("Week").click();
    harness.run();
    assert_eq!(*harness.state(), 1);
}

#[test]
fn input_takes_text() {
    let text = RefCell::new(String::new());
    let mut harness = Harness::new_ui(|ui| {
        ui.add(Input::new(&mut text.borrow_mut(), "Name"));
    });
    let field = harness.get_by_label("Name");
    field.focus();
    field.type_text("crab");
    harness.run();
    assert_eq!(*text.borrow(), "crab");
}

#[test]
fn popover_opens_and_closes() {
    let mut harness = Harness::new_ui(|ui| {
        let trigger = ui.add(Button::new("Options"));
        Popover::new(&trigger).show(|ui| ui.label("Sort by name"));
    });
    harness.run();
    assert!(harness.query_by_label("Sort by name").is_none());
    harness.get_by_label("Options").click();
    harness.run();
    harness.get_by_label("Sort by name");
    harness.get_by_label("Options").click();
    harness.run();
    assert!(harness.query_by_label("Sort by name").is_none());
}

#[test]
fn dialog_closes_on_escape_and_from_inside() {
    let mut harness = Harness::new_ui_state(
        |ui, open| {
            Dialog::new(open, "Delete?").show(ui.ctx(), |ui| {
                if ui.add(Button::new("Cancel")).clicked() {
                    ui.close();
                }
            });
        },
        true,
    );
    harness.run();
    harness.get_by_label("Cancel").click();
    harness.run();
    assert!(!*harness.state());

    *harness.state_mut() = true;
    harness.run();
    harness.key_press(Key::Escape);
    harness.run();
    assert!(!*harness.state());
}

#[test]
fn tooltip_appears_on_hover() {
    let mut harness = Harness::new_ui(|ui| {
        tooltip(&ui.add(Button::new("Share")), "Send a link");
    });
    harness.run();
    harness.get_by_label("Share").hover();
    harness.run_steps(120);
    harness.get_by_label("Send a link");
}
