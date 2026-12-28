mod common;

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use egui::{Color32, Direction, Key, Modifiers, Rect, Shape, Theme, Ui, pos2, vec2};
use egui_kittest::{
    Harness, HarnessBuilder,
    kittest::{NodeT as _, Queryable as _},
};
use ferriglass::{
    Glass, GlassContainer, GlassFlow, GlassTheme, Ground,
    components::{
        app_shell::AppShell,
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
        sheet::Sheet,
        sidebar::{
            Sidebar, SidebarCollapse, SidebarItem, SidebarSide, SidebarVariant, sidebar_trigger,
        },
        slider::Slider,
        switch::Switch,
        tabs::Tabs,
        textarea::Textarea,
        toolbar::{Toolbar, ToolbarAction},
        tooltip::tooltip,
        wheel::Wheel,
    },
};

#[test]
fn glass_shows_the_content_beneath_it() {
    let below = Cell::new(Color32::from_rgb(220, 30, 30));
    let mut harness: Harness<'_> = common::builder([200.0, 200.0], Theme::Dark).build_ui(|ui| {
        let all = ui.ctx().content_rect();
        ui.painter().rect_filled(all, 0.0, below.get());
        let material = GlassTheme::colors(ui)
            .glass
            .clear
            .with_tint(Color32::TRANSPARENT);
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
fn close_shapes_merge() {
    // The pixel halfway between two discs, and one just outside the first.
    let look = |gap: f32, inner: bool| {
        let mut harness: Harness<'_> =
            common::builder([200.0, 200.0], Theme::Dark).build_ui(move |ui| {
                let all = ui.ctx().content_rect();
                ui.painter().rect_filled(all, 0.0, Color32::WHITE);
                let mut material = GlassTheme::colors(ui).glass.clear;
                material.shadow = 0.0;
                material = material.with_tint(Color32::BLACK);
                let mut glass = GlassContainer::new(material).spacing(12.0);
                let disc = Rect::from_min_size(pos2(20.0, 80.0), vec2(40.0, 40.0));
                glass.add(disc, 20.0);
                let shift = if inner { 0.0 } else { 40.0 + gap };
                glass.add(disc.translate(vec2(shift, 0.0)), 20.0);
                glass.paint(ui.painter());
            });
        harness.run_steps(2);
        let image = harness.render().expect("render");
        let dark = |x: f32, y: f32| image.get_pixel((x * 2.0) as u32, (y * 2.0) as u32).0[0] < 128;
        (dark(60.0 + gap / 2.0, 100.0), dark(40.0, 78.0))
    };
    assert_eq!(look(10.0, false), (true, false));
    assert_eq!(look(16.0, false), (false, false));
    // One on top of the other stays as it is.
    assert_eq!(look(4.0, true), (false, false));
}

#[test]
fn many_shapes_are_all_drawn() {
    let mut harness: Harness<'_> = common::builder([460.0, 100.0], Theme::Dark).build_ui(|ui| {
        let all = ui.ctx().content_rect();
        ui.painter().rect_filled(all, 0.0, Color32::WHITE);
        let material = GlassTheme::colors(ui).glass.clear;
        let mut glass = GlassContainer::new(material.with_tint(Color32::BLACK));
        for i in 0..11 {
            let at = pos2(10.0 + 40.0 * i as f32, 40.0);
            glass.add(Rect::from_min_size(at, vec2(20.0, 20.0)), 10.0);
        }
        glass.paint(ui.painter());
    });
    harness.run_steps(2);
    let image = harness.render().expect("render");
    for i in 0..11 {
        let pixel = image.get_pixel(40 + 80 * i, 100).0;
        assert!(pixel[0] < 128, "shape {i} is missing");
    }
}

/// Where the glass of each shape is, in the order they were added. `None` for one that wasn't.
type Seen = Rc<RefCell<[Option<Rect>; 2]>>;

const BEFORE: Rect = Rect::from_min_max(pos2(100.0, 100.0), pos2(140.0, 140.0));
const AFTER: Rect = Rect::from_min_max(pos2(60.0, 60.0), pos2(260.0, 160.0));
const DROP: Rect = Rect::from_min_max(pos2(60.0, 180.0), pos2(100.0, 220.0));

/// Shapes that don't move leave room for a focus ring.
fn at_rest(rect: Rect) -> Rect {
    rect.expand(4.0)
}

/// A shape that grows, and a drop that comes out of it. The state is whether they're open and how far
/// everything is moved to the right.
fn flow(animation_time: f32) -> (Harness<'static, (bool, f32)>, Seen) {
    let seen = Seen::default();
    let shared = seen.clone();
    let mut harness = Harness::builder().with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, (open, x): &mut (bool, f32)| {
            let was_open = *open;
            let mut seen = [None; 2];
            GlassFlow::new("flow", was_open).show(ui, |flow| {
                let main = if was_open { AFTER } else { BEFORE };
                let main = main.translate(vec2(*x, 0.0));
                flow.shape("main", main).show(|ui| {
                    seen[0] = Some(ui.clip_rect());
                    let label = if was_open { "Close" } else { "Open" };
                    if ui.add(Button::new(label).ghost()).clicked() {
                        *open = !was_open;
                    }
                });
                if was_open {
                    let drop = DROP.translate(vec2(*x, 0.0));
                    flow.shape("drop", drop).show(|ui| {
                        seen[1] = Some(ui.clip_rect());
                        ui.add(Button::icon("a", "Drop").ghost());
                    });
                }
            });
            *shared.borrow_mut() = seen;
        },
        (false, 0.0),
    );
    let animate = |style: &mut egui::Style| style.animation_time = animation_time;
    harness.ctx.all_styles_mut(animate);
    harness.run_steps(3);
    (harness, seen)
}

#[test]
fn flow_moves_shapes_to_the_next_step() {
    let (mut harness, seen) = flow(0.1);
    assert_eq!(
        *seen.borrow(),
        [Some(at_rest(BEFORE)), None],
        "nothing moves at first"
    );
    harness.state_mut().0 = true;
    harness.step();
    let [Some(main), Some(drop)] = *seen.borrow() else {
        panic!("both are there from the start")
    };
    assert_eq!(main, BEFORE);
    assert!(BEFORE.contains_rect(drop), "it starts inside: {drop}");
    harness.run_steps(6);
    let main = seen.borrow()[0].unwrap();
    assert!(main.width() > BEFORE.width() && main.width() < AFTER.width());
    harness.run_steps(40);
    assert_eq!(*seen.borrow(), [Some(at_rest(AFTER)), Some(at_rest(DROP))]);
}

#[test]
fn flow_goes_on_from_where_it_was_interrupted() {
    let (mut harness, seen) = flow(0.1);
    harness.state_mut().0 = true;
    harness.run_steps(5);
    let before = seen.borrow()[0].unwrap();
    harness.state_mut().0 = false;
    harness.step();
    let after = seen.borrow()[0].unwrap();
    assert!((before.width() - after.width()).abs() < 0.1);
    harness.run_steps(40);
    assert_eq!(*seen.borrow(), [Some(at_rest(BEFORE)), None]);
}

#[test]
fn flow_follows_at_once_within_a_step() {
    let (mut harness, seen) = flow(0.1);
    harness.state_mut().1 = 50.0;
    harness.step();
    assert_eq!(
        seen.borrow()[0],
        Some(at_rest(BEFORE.translate(vec2(50.0, 0.0))))
    );
}

#[test]
fn flow_takes_no_room() {
    let mut harness = Harness::new_ui(|ui| {
        let before = ui.cursor();
        GlassFlow::new("flow", 0).show(ui, |flow| flow.shape("main", AFTER).show(|_| {}));
        assert_eq!(ui.cursor(), before);
    });
    harness.run();
}

#[test]
fn flow_jumps_without_animations() {
    let (mut harness, seen) = flow(0.0);
    harness.state_mut().0 = true;
    harness.step();
    assert_eq!(*seen.borrow(), [Some(at_rest(AFTER)), Some(at_rest(DROP))]);
}

#[test]
fn flow_keeps_the_focus_on_what_takes_a_buttons_place() {
    let (mut harness, _) = flow(0.1);
    harness.get_by_label("Open").focus();
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(40);
    assert!(harness.state().0);
    assert!(harness.get_by_label("Close").is_focused());
}

/// The glass of a shape that is no longer added has no content, so look at the pixels.
#[test]
fn flow_takes_a_shape_back() {
    let mut harness = common::builder([300.0, 240.0], Theme::Light)
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            |ui, open: &mut bool| {
                let all = ui.ctx().content_rect();
                ui.painter().rect_filled(all, 0.0, Color32::WHITE);
                let mut material = GlassTheme::colors(ui).glass.clear;
                material.shadow = 0.0;
                let material = material.with_tint(Color32::BLACK);
                let flow = GlassFlow::new("flow", *open).material(material);
                flow.show(ui, |flow| {
                    flow.shape("main", AFTER).show(|_| {});
                    if *open {
                        flow.shape("drop", DROP).show(|_| {});
                    }
                });
            },
            true,
        );
    let animate = |style: &mut egui::Style| style.animation_time = 0.1;
    harness.ctx.all_styles_mut(animate);
    harness.run_steps(3);
    let dark = |harness: &mut Harness<'_, bool>| {
        let image = harness.render().expect("render");
        let at = DROP.center();
        image.get_pixel(at.x as u32 * 2, at.y as u32 * 2).0[0] < 128
    };
    assert!(dark(&mut harness));
    *harness.state_mut() = false;
    harness.run_steps(2);
    assert!(dark(&mut harness), "still on its way");
    harness.run_steps(40);
    assert!(!dark(&mut harness));
}

/// Flat shapes and solid ones each look like one where they overlap.
#[test]
fn overlapping_shapes_look_like_one_without_glass() {
    let look = |ground: Ground, reduce_transparency: bool| {
        let mut harness: Harness<'_> =
            common::builder([200.0, 200.0], Theme::Light).build_ui(move |ui| {
                let theme = GlassTheme {
                    reduce_transparency,
                    ..Default::default()
                };
                theme.apply(ui.ctx());
                let all = ui.ctx().content_rect();
                ui.painter().rect_filled(all, 0.0, Color32::WHITE);
                ground.scope(ui, |ui| {
                    let mut glass = GlassContainer::control(ui).spacing(0.0);
                    let rect = Rect::from_min_size(pos2(20.0, 60.0), vec2(100.0, 60.0));
                    glass.add(rect, 20.0);
                    glass.add(rect.translate(vec2(50.0, 0.0)), 20.0);
                    glass.paint(ui.painter());
                });
            });
        harness.run_steps(3);
        let image = harness.render().expect("render");
        // Across both, clear of their outer edges.
        let across: Vec<_> = (60..320).map(|x| image.get_pixel(x, 180).0).collect();
        assert_ne!(across[0], [255; 4], "nothing was painted");
        across
    };
    for (ground, reduce_transparency) in [(Ground::Open, true), (Ground::Page, false)] {
        let across = look(ground, reduce_transparency);
        for pixel in &across {
            let off = pixel.iter().zip(across[0]).map(|(a, b)| a.abs_diff(b));
            assert!(
                off.max() <= Some(2),
                "{ground:?}: {pixel:?} in {:?}",
                across[0]
            );
        }
    }
}

fn hold(harness: &mut Harness<'_, (bool, f32)>, pressed: bool) {
    harness.event(egui::Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    });
    harness.step();
}

#[test]
fn flow_takes_one_step_while_a_key_is_held() {
    let (mut harness, _) = flow(0.1);
    harness.get_by_label("Open").focus();
    harness.run_steps(2);
    for _ in 0..61 {
        hold(&mut harness, true);
        assert!(harness.state().0);
    }
    hold(&mut harness, false);
    hold(&mut harness, true);
    assert!(!harness.state().0, "a new press counts again");
}

#[test]
fn flow_goes_on_with_a_fade_that_was_interrupted() {
    let opacity = Rc::new(Cell::new(0.0));
    let shared = opacity.clone();
    let mut harness = Harness::builder().with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, step: &mut i32| {
            GlassFlow::new("flow", *step).show(ui, |flow| {
                let content = if *step == 0 { "before" } else { "after" };
                let shape = flow.shape("main", BEFORE).content(content);
                shape.show(|ui| shared.set(ui.opacity()));
            });
        },
        0,
    );
    let animate = |style: &mut egui::Style| style.animation_time = 0.1;
    harness.ctx.all_styles_mut(animate);
    harness.run_steps(3);
    *harness.state_mut() = 1;
    harness.run_steps(5);
    let before = opacity.get();
    assert!(before > 0.0 && before < 0.9, "{before}");
    *harness.state_mut() = 2;
    harness.step();
    assert!((opacity.get() - before).abs() < 0.01);
    harness.run_steps(40);
    assert_eq!(opacity.get(), 1.0);
}

#[test]
fn expanding_button_shows_its_focus() {
    let mut harness = common::builder([200.0, 80.0], Theme::Light).build_ui_state(
        |ui, open| {
            ui.add_space(20.0);
            ExpandingButton::new(open, "+", "Add")
                .action("a", "Photo")
                .show(ui);
        },
        true,
    );
    for label in ["Add", "Photo"] {
        harness.get_by_label(label).focus();
        harness.run_steps(3);
        let rect = harness.get_by_label(label).rect();
        let image = harness.render().expect("render");
        let at = rect.center_top() - vec2(0.0, 1.0);
        let [r, _, b, _] = image.get_pixel(at.x as u32 * 2, (at.y * 2.0) as u32).0;
        assert!(b > r.saturating_add(80), "no ring around {label}: {r} {b}");
    }
}

#[test]
fn expanding_button_stays_in_its_room() {
    let left = Rc::new(Cell::new(0.0));
    let shared = left.clone();
    let mut harness = Harness::builder().with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, open| {
            ui.horizontal(|ui| {
                ui.add_space(150.0);
                shared.set(ui.cursor().left());
                ExpandingButton::new(open, "+", "Add")
                    .direction(Direction::RightToLeft)
                    .action("a", "Photo")
                    .action("b", "Note")
                    .show(ui);
            });
        },
        false,
    );
    let animate = |style: &mut egui::Style| style.animation_time = 0.1;
    harness.ctx.all_styles_mut(animate);
    harness.run_steps(3);
    // Closed again while it's still opening.
    for (open, steps) in [(true, 40), (false, 40), (true, 6), (false, 40)] {
        *harness.state_mut() = open;
        for _ in 0..steps {
            harness.step();
            for label in ["Add", "Photo", "Note"] {
                if let Some(button) = harness.query_by_label(label) {
                    let off = left.get() - button.rect().left();
                    assert!(off < 0.5, "{label} is {off} outside, open: {open}");
                }
            }
        }
    }
}

#[test]
fn expanding_button_reports_the_action() {
    let picked = Cell::new(None);
    let mut harness = Harness::new_ui_state(
        |ui, open| {
            let button = ExpandingButton::new(open, "+", "Add")
                .action("a", "Photo")
                .action("b", "Note");
            if let Some(i) = button.show(ui) {
                picked.set(Some(i));
            }
        },
        false,
    );
    harness.run();
    assert!(harness.query_by_label("Note").is_none());
    harness.get_by_label("Add").click();
    harness.run();
    let (add, note) = (harness.get_by_label("Add"), harness.get_by_label("Note"));
    assert!(note.rect().left() > add.rect().right() + 28.0);
    note.click();
    harness.run();
    assert_eq!(picked.get(), Some(1));
    assert!(!*harness.state());
    assert!(harness.query_by_label("Note").is_none());
}

#[test]
fn wheel_turns_in_every_way() {
    let mut harness = Harness::new_ui_state(
        |ui, value| {
            Wheel::new(value, "Seconds")
                .options(0..10, |v| format!("{v} s"))
                .show(ui);
        },
        4,
    );
    harness.run();
    let wheel = harness.get_by_label("Seconds").rect();
    let at = |rows: f32| wheel.center() + vec2(0.0, rows * 25.0);

    harness.get_by_label("Seconds").focus();
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert_eq!(*harness.state(), 5);

    harness.drag_at(at(-1.0));
    harness.drop_at(at(-1.0));
    harness.run();
    assert_eq!(*harness.state(), 4, "a click on the value above");

    harness.drag_at(at(1.0));
    harness.run_steps(2);
    harness.hover_at(at(-1.0));
    harness.run_steps(2);
    harness.drop_at(at(-1.0));
    harness.run();
    assert_eq!(*harness.state(), 6, "dragged up by two rows");

    for _ in 0..12 {
        harness.key_press(Key::ArrowDown);
        harness.run();
    }
    assert_eq!(*harness.state(), 9, "stops at the last value");
}

#[test]
fn wheel_keeps_the_page_still() {
    let top = Cell::new(0.0);
    let mut harness = Harness::builder().with_size([200.0, 200.0]).build_ui_state(
        |ui, value| {
            let area = egui::ScrollArea::vertical().show(ui, |ui| {
                Wheel::new(value, "Seconds")
                    .options(0..40, |v| format!("{v} s"))
                    .show(ui);
                ui.add_space(900.0);
            });
            top.set(area.state.clamped_offset().y);
        },
        0,
    );
    let scroll = |harness: &mut Harness<'_, i32>, at| {
        harness.hover_at(at);
        harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -80.0),
            source: egui::MouseWheelSource::Wheel,
            phase: egui::TouchPhase::Move,
            modifiers: Default::default(),
        });
        harness.run_steps(20);
    };
    harness.run();
    let wheel = harness.get_by_label("Seconds").rect();
    scroll(&mut harness, wheel.center());
    assert!(*harness.state() > 0);
    assert_eq!(top.get(), 0.0);
    scroll(&mut harness, wheel.center_bottom() + vec2(0.0, 40.0));
    assert!(top.get() > 0.0, "elsewhere the page does scroll");
}

/// How many pieces of glass `ui` paints on a given ground.
fn glass_on(ground: Ground, ui: impl Fn(&mut Ui)) -> usize {
    fn count(shape: &Shape) -> usize {
        match shape {
            Shape::Callback(_) => 1,
            Shape::Vec(shapes) => shapes.iter().map(count).sum(),
            _ => 0,
        }
    }
    let found = Cell::new(0);
    let mut harness: Harness<'_> = common::builder([400.0, 300.0], Theme::Light).build_ui(|root| {
        let before = root.painter().add(Shape::Noop);
        ground.scope(root, |root| ui(root));
        let layer = root.layer_id();
        let after = root.painter().add(Shape::Noop);
        found.set(root.ctx().graphics(|graphics| {
            let shapes = graphics.get(layer).unwrap().all_entries();
            let painted = shapes
                .enumerate()
                .filter(|(i, _)| (before.0..after.0).contains(i));
            painted.map(|(_, clipped)| count(&clipped.shape)).sum()
        }));
    });
    harness.run_steps(3);
    drop(harness);
    found.get()
}

#[test]
fn controls_are_only_glass_on_open_ground() {
    type Paint = fn(&mut Ui);
    let controls: [(&str, Paint); 6] = [
        ("button", |ui| {
            ui.add(Button::new("Save"));
        }),
        ("prominent button", |ui| {
            ui.add(Button::new("Save").prominent());
        }),
        ("tabs", |ui| {
            Tabs::new(&mut 0).tab(0, "Day").tab(1, "Week").show(ui);
        }),
        ("select", |ui| {
            Select::new(&mut 0, "Fruit").option(0, "Apple").show(ui);
        }),
        ("toolbar", |ui| {
            Toolbar::new().show(ui, |ui| ui.add(Button::new("Undo").ghost()));
        }),
        ("expanding button", |ui| {
            let mut open = true;
            let button = ExpandingButton::new(&mut open, "+", "Add").action("a", "Photo");
            button.show(ui);
        }),
    ];
    for (name, control) in controls {
        assert_eq!(glass_on(Ground::Open, control), 1, "{name}");
        assert_eq!(glass_on(Ground::Page, control), 0, "{name} on a page");
        assert_eq!(glass_on(Ground::Surface, control), 0, "{name} on a surface");
    }
    // Frosted, except where that wouldn't show.
    let card: Paint = |ui| {
        Card::new().show(ui, |ui| ui.label("Text"));
    };
    assert_eq!(glass_on(Ground::Open, card), 1);
    assert_eq!(glass_on(Ground::Page, card), 1);
    assert_eq!(glass_on(Ground::Surface, card), 0);
}

#[test]
fn the_nearest_ground_counts() {
    let harness = Harness::new_ui(|ui| {
        assert_eq!(Ground::of(ui), Ground::Open);
        Card::new().show(ui, |ui| {
            assert_eq!(Ground::of(ui), Ground::Surface);
            Ground::Open.scope(ui, |ui| {
                assert_eq!(Ground::of(ui), Ground::Open);
                assert!(!Glass::is_under(ui));
                Card::new().show(ui, |ui| assert_eq!(Ground::of(ui), Ground::Surface));
            });
            assert_eq!(Ground::of(ui), Ground::Surface);
        });
    });
    drop(harness);
}

#[test]
fn app_shell_sets_the_ground_of_its_parts() {
    let mut harness: Harness<'_> = common::builder([900.0, 500.0], Theme::Light).build_ui(|ui| {
        AppShell::new().show(ui, |shell| {
            shell.sidebar(Sidebar::new(&mut true), |bar| {
                assert_eq!(Ground::of(bar.ui), Ground::Surface);
            });
            shell.inspector(true, "Details", |ui| {
                assert_eq!(Ground::of(ui), Ground::Surface);
            });
            shell.toolbar(|bar| {
                bar.group(|ui| assert_eq!(Ground::of(ui), Ground::Surface));
            });
            shell.page("page", |page| {
                page.hero(
                    200.0,
                    |_, _| {},
                    |ui| assert_eq!(Ground::of(ui), Ground::Open),
                );
                page.section(|ui| assert_eq!(Ground::of(ui), Ground::Page));
                page.shelf("Shelf", |ui| assert_eq!(Ground::of(ui), Ground::Page));
            });
        });
    });
    harness.run_steps(3);
}

#[test]
fn controls_know_when_they_are_on_a_surface() {
    let mut harness: Harness<'_> = common::builder([400.0, 400.0], Theme::Light).build_ui(|ui| {
        assert!(!Glass::is_under(ui));
        Card::new().show(ui, |ui| assert!(Glass::is_under(ui)));
        List::new().show(ui, |list| assert!(Glass::is_under(list.ui)));
        Toolbar::new().show(ui, |ui| assert!(Glass::is_under(ui)));
        Sidebar::new(&mut true).show(ui, |bar| assert!(Glass::is_under(bar.ui)));
        Dialog::new(&mut true, "Delete?").show(ui.ctx(), |ui| {
            Card::new().show(ui, |ui| assert!(Glass::is_under(ui)));
        });
    });
    harness.run_steps(2);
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
            Glass::new(GlassTheme::colors(ui).glass.control).paint(ui.painter(), rect);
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

#[test]
fn checkbox_toggles_from_its_label() {
    let mut harness = Harness::new_ui_state(
        |ui, on| {
            ui.add(Checkbox::new(on, "Remember me"));
        },
        false,
    );
    harness.get_by_label("Remember me").click();
    harness.run();
    assert!(*harness.state());
}

#[test]
fn select_picks_an_option_and_closes() {
    let mut harness = Harness::new_ui_state(
        |ui, fruit| {
            Select::new(fruit, "Fruit")
                .option(0, "Apple")
                .option(1, "Pear")
                .show(ui);
        },
        0,
    );
    harness.get_by_label("Fruit").click();
    harness.run();
    harness.get_by_label("Pear").click();
    harness.run();
    assert_eq!(*harness.state(), 1);
    assert!(harness.query_by_label("Pear").is_none());
}

#[test]
fn list_keeps_its_title_above_in_a_horizontal_layout() {
    let harness = Harness::new_ui(|ui| {
        ui.horizontal(|ui| {
            List::new().title("Order").width(200.0).show(ui, |list| {
                list.text("Fruit");
            });
        });
    });
    let title = harness.get_by_label("Order").rect();
    let row = harness.get_by_label("Fruit").rect();
    assert!(title.bottom() <= row.top(), "{title} and {row}");
}

#[test]
fn inline_select_is_as_wide_as_its_value() {
    let mut harness = Harness::new_ui_state(
        |ui, fruit| {
            Select::new(fruit, "Fruit")
                .option(0, "Fig")
                .option(1, "Pomegranate")
                .inline()
                .show(ui);
        },
        0,
    );
    let before = harness.get_by_label("Fruit").rect().width();
    harness.get_by_label("Fruit").click();
    harness.run();
    harness.get_by_label("Pomegranate").click();
    harness.run();
    assert_eq!(*harness.state(), 1);
    let after = harness.get_by_label("Fruit").rect().width();
    assert!(after > before && after < 200.0, "{before} and {after}");
}

#[test]
fn dropdown_menu_reports_the_click() {
    let deleted = Cell::new(false);
    let mut harness = Harness::new_ui(|ui| {
        let trigger = ui.add(Button::new("File"));
        DropdownMenu::new(&trigger).show(|menu| {
            menu.item("Rename");
            menu.separator();
            if menu.destructive("Delete").clicked() {
                deleted.set(true);
            }
        });
    });
    harness.get_by_label("File").click();
    harness.run();
    harness.get_by_label("Delete").click();
    harness.run();
    assert!(deleted.get());
    assert!(harness.query_by_label("Rename").is_none());
}

#[test]
fn label_focuses_its_field() {
    let text = RefCell::new(String::new());
    let mut harness = Harness::new_ui(|ui| {
        Label::new("Email address")
            .show(ui, |ui| ui.add(Input::new(&mut text.borrow_mut(), "Email")));
    });
    harness
        .get_by_role_and_label(egui::Role::Label, "Email address")
        .click();
    harness.run();
    assert!(harness.get_by_role(egui::Role::TextInput).is_focused());
}

#[test]
fn textarea_keeps_line_breaks() {
    let text = RefCell::new(String::new());
    let mut harness = Harness::new_ui(|ui| {
        ui.add(Textarea::new(&mut text.borrow_mut(), "Notes"));
    });
    harness.get_by_label("Notes").focus();
    harness.run();
    harness.get_by_label("Notes").type_text("one");
    harness.key_press(Key::Enter);
    harness.run();
    harness.get_by_label("Notes").type_text("two");
    harness.run();
    assert_eq!(*text.borrow(), "one\ntwo");
}

#[test]
fn sheet_opens_and_closes_on_escape() {
    let mut harness = Harness::new_ui_state(
        |ui, open| {
            Sheet::new(open, "Filters").show(ui.ctx(), |ui| ui.label("Only favourites"));
        },
        false,
    );
    harness.run();
    assert!(harness.query_by_label("Only favourites").is_none());
    *harness.state_mut() = true;
    harness.run();
    harness.get_by_label("Only favourites");
    harness.key_press(Key::Escape);
    harness.run();
    assert!(!*harness.state());
    assert!(harness.query_by_label("Only favourites").is_none());
}

struct Nav {
    open: bool,
    collapse: SidebarCollapse,
    picked: &'static str,
    page_left: f32,
    footer: Rect,
}

/// Space the test harness leaves around the page.
const EDGE: f32 = 8.0;

fn nav(collapse: SidebarCollapse) -> Harness<'static, Nav> {
    Harness::builder().with_size([700.0, 400.0]).build_ui_state(
        |ui, nav| {
            let mut picked = None;
            Sidebar::new(&mut nav.open)
                .collapse(nav.collapse)
                .show(ui, |bar| {
                    bar.content(|bar| {
                        bar.group("Library", |bar| {
                            for name in ["Photos", "Albums"] {
                                if bar.item(SidebarItem::new(name).icon("★")).clicked() {
                                    picked = Some(name);
                                }
                            }
                            bar.submenu(SidebarItem::new("Shared"), |bar| {
                                bar.item(SidebarItem::new("Family"));
                            });
                        });
                    });
                    nav.footer = bar.footer(|bar| bar.item(SidebarItem::new("Account")).rect);
                });
            nav.picked = picked.unwrap_or(nav.picked);
            nav.page_left = ui.available_rect_before_wrap().left();
            sidebar_trigger(ui, &mut nav.open);
        },
        Nav {
            open: true,
            collapse,
            picked: "",
            page_left: 0.0,
            footer: Rect::NOTHING,
        },
    )
}

#[test]
fn sidebar_navigates_and_collapses_to_icons() {
    let mut harness = nav(SidebarCollapse::Icons);
    harness.run();
    assert_eq!(harness.state().page_left, EDGE + 240.0);
    let footer = harness.state().footer;
    assert!(
        footer.bottom() > 375.0 && footer.bottom() <= 385.0,
        "{footer}"
    );
    harness.get_by_label("Albums").click();
    harness.run();
    assert_eq!(harness.state().picked, "Albums");

    harness.get_by_label("Toggle sidebar").click();
    harness.run();
    assert_eq!(harness.state().page_left, EDGE + 56.0);
    assert!(harness.query_by_label("Family").is_none());
    harness.get_by_label("Photos").click();
    harness.run();
    assert_eq!(harness.state().picked, "Photos");
}

#[test]
fn sidebar_items_can_have_a_second_line() {
    let mut harness = Harness::new_ui_state(
        |ui, (open, heights): &mut (bool, [f32; 2])| {
            Sidebar::new(open).show(ui, |bar| {
                let long = "A camera with a name that is far too long for one line";
                heights[0] = bar.item(SidebarItem::new("Plain")).rect.height();
                heights[1] = bar.item(SidebarItem::new(long).help("Live")).rect.height();
            });
        },
        (true, [0.0; 2]),
    );
    harness.run();
    let [plain, helped] = harness.state().1;
    assert!(helped > plain, "{helped} and {plain}");
    let item = harness.get_by_label_contains("A camera");
    assert_eq!(item.accesskit_node().description().as_deref(), Some("Live"));
    // In the strip of icons there is no text left.
    harness.state_mut().0 = false;
    harness.run();
    let [plain, helped] = harness.state().1;
    assert_eq!(helped, plain);
}

#[test]
fn number_field_waits_for_the_whole_number() {
    let changes = Cell::new(0);
    let mut harness = Harness::new_ui_state(
        |ui, value: &mut f64| {
            let field = NumberField::new(value, 1.0..=60.0, "Rate").suffix(" fps");
            if ui.add(field.decimals(1)).changed() {
                changes.set(changes.get() + 1);
            }
        },
        10.0,
    );
    harness.run();
    harness.get_by_label("Rate").click();
    harness.run();
    harness.get_by_label("Rate").type_text("25");
    harness.run();
    assert_eq!((*harness.state(), changes.get()), (10.0, 0));
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!((*harness.state(), changes.get()), (25.0, 1));

    harness.get_by_label("Rate").click();
    harness.run();
    harness.get_by_label("Rate").type_text("999");
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(*harness.state(), 60.0);
}

#[test]
fn sidebar_submenus_fold() {
    let mut harness = nav(SidebarCollapse::Icons);
    harness.run();
    harness.get_by_label("Family");
    harness.get_by_label("Shared").click();
    harness.run();
    assert!(harness.query_by_label("Family").is_none());
}

#[test]
fn sidebar_shortcut_hides_it() {
    let mut harness = nav(SidebarCollapse::Offcanvas);
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, Key::B);
    harness.run();
    assert_eq!(harness.state().page_left, EDGE);
    assert!(harness.query_by_label("Photos").is_none());
    harness.key_press_modifiers(egui::Modifiers::COMMAND, Key::B);
    harness.run();
    harness.get_by_label("Photos");
}

#[test]
fn sidebar_that_never_collapses_ignores_the_shortcut() {
    let mut harness = nav(SidebarCollapse::Never);
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, Key::B);
    harness.run();
    assert_eq!(harness.state().page_left, EDGE + 240.0);
}

/// Red on the left half and blue on the right one.
fn flag(ui: &egui::Ui, rect: Rect) {
    let (left, right) = rect.split_left_right_at_fraction(0.5);
    ui.painter()
        .rect_filled(left, 0.0, Color32::from_rgb(220, 30, 30));
    ui.painter()
        .rect_filled(right, 0.0, Color32::from_rgb(30, 30, 220));
}

#[test]
fn mirrored_glass_reflects_only_what_was_painted_before_it() {
    let mut harness: Harness<'_> = common::builder([300.0, 100.0], Theme::Dark).build_ui(|ui| {
        let picture = Rect::from_min_max(pos2(100.0, 0.0), pos2(300.0, 100.0));
        flag(ui, picture);
        let material = GlassTheme::colors(ui)
            .glass
            .clear
            .with_tint(Color32::TRANSPARENT);
        let beside = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));
        Glass::new(material)
            .radius(0.0)
            .mirror(100.0)
            .paint(ui.painter(), beside);
        let label = Rect::from_min_size(pos2(130.0, 30.0), vec2(40.0, 40.0));
        ui.painter().rect_filled(label, 0.0, Color32::GREEN);
    });
    harness.run_steps(3);
    let image = harness.render().expect("render");
    assert_eq!(image.get_pixel(300, 100).0, [0, 255, 0, 255]);
    // Its reflection would be here.
    let [r, g, b, _] = image.get_pixel(100, 100).0;
    assert!(r > 180 && g < 60 && b < 60, "expected red, got {r} {g} {b}");
}

struct Shell {
    sidebar: bool,
    variant: SidebarVariant,
    inspector: bool,
    window: bool,
    clicked: u32,
    safe: Rect,
    row: f32,
}

fn shell(size: [f32; 2]) -> Harness<'static, Shell> {
    shell_in(Harness::builder().with_size(size))
}

/// Draws glass, too. Software renderers are slow, so keep it small and to a few frames.
fn drawn_shell(size: [f32; 2]) -> Harness<'static, Shell> {
    shell_in(common::builder(size, Theme::Light).with_pixels_per_point(1.0))
}

fn shell_in(builder: HarnessBuilder<Shell>) -> Harness<'static, Shell> {
    builder.build_ui_state(
        |ui, state: &mut Shell| {
            let all = ui.ctx().content_rect();
            let builder = egui::UiBuilder::new().max_rect(all);
            ui.scope_builder(builder, |ui| {
                AppShell::new().show(ui, |shell| {
                    let sidebar = Sidebar::new(&mut state.sidebar).variant(state.variant);
                    shell.sidebar(sidebar.collapse(SidebarCollapse::Offcanvas), |bar| {
                        bar.item(SidebarItem::new("Photos"));
                    });
                    shell.inspector(state.inspector, "Details", |ui| ui.label("12 MB"));
                    shell.toolbar(|bar| {
                        bar.title("Library");
                        bar.flexible_space();
                        bar.group(|ui| ui.add(Button::icon("★", "Favourite").ghost()));
                    });
                    state.safe = shell.safe_area();
                    shell.page("library", |page| {
                        page.hero(
                            200.0,
                            |ui, rect| {
                                let red = Color32::from_rgb(220, 30, 30);
                                ui.painter().rect_filled(rect, 0.0, red);
                            },
                            |_| {},
                        );
                        // As wide as the window, so it goes on beneath the sidebar.
                        let wide = ui_button(page.ui, "Wide");
                        state.clicked += u32::from(wide.clicked());
                        state.row = wide.rect.top();
                        page.section(|ui| {
                            for i in 0..60 {
                                ui.label(format!("Row {i}"));
                            }
                        });
                    });
                });
            });
            if state.window {
                egui::Window::new("Floating")
                    .fixed_pos([20.0, 220.0])
                    .show(ui.ctx(), |ui| ui.label("On top"));
            }
        },
        Shell {
            sidebar: true,
            variant: SidebarVariant::default(),
            inspector: false,
            window: false,
            clicked: 0,
            safe: Rect::NOTHING,
            row: 0.0,
        },
    )
}

fn ui_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let size = vec2(ui.available_width(), 40.0);
    ui.add(egui::Button::new(text).min_size(size))
}

fn click(harness: &mut Harness<'_, Shell>, x: f32, y: f32) {
    harness.hover_at(pos2(x, y));
    harness.drag_at(pos2(x, y));
    harness.drop_at(pos2(x, y));
    harness.run();
}

fn scroll(harness: &mut Harness<'_, Shell>, x: f32) {
    harness.hover_at(pos2(x, 350.0));
    harness.run();
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -100.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Default::default(),
    });
    harness.run();
}

#[test]
fn shell_keeps_a_safe_area_between_its_panels() {
    let mut harness = shell([1000.0, 600.0]);
    harness.run();
    let toolbar = 56.0;
    let safe = |left: f32, right: f32| Rect::from_min_max(pos2(left, toolbar), pos2(right, 600.0));
    assert_eq!(harness.state().safe, safe(240.0, 1000.0));
    harness.state_mut().inspector = true;
    harness.run();
    assert_eq!(harness.state().safe, safe(240.0, 720.0));
    harness.get_by_label("12 MB");
    let star = harness.get_by_label("Favourite").rect();
    assert_eq!(star.right(), 720.0 - 10.0 - 4.0);
    harness.state_mut().sidebar = false;
    harness.run();
    assert_eq!(harness.state().safe, safe(0.0, 720.0));
}

#[test]
fn shell_toolbar_keeps_its_distance_from_either_sidebar() {
    for (variant, page) in [
        (SidebarVariant::Docked, 240.0_f32),
        (SidebarVariant::Floating, 260.0),
    ] {
        for side in [SidebarSide::Left, SidebarSide::Right] {
            let bar = Cell::new(Rect::NOTHING);
            let safe = Cell::new(Rect::NOTHING);
            let mut harness = Harness::builder()
                .with_size([1000.0, 400.0])
                .build_ui(|ui| {
                    let builder = egui::UiBuilder::new().max_rect(ui.ctx().content_rect());
                    ui.scope_builder(builder, |ui| {
                        AppShell::new().show(ui, |shell| {
                            let mut open = true;
                            let sidebar = Sidebar::new(&mut open).side(side).variant(variant);
                            shell.sidebar(sidebar, |bar| bar.item(SidebarItem::new("Photos")));
                            shell.toolbar(|row| bar.set(row.ui.max_rect()));
                            safe.set(shell.safe_area());
                        });
                    });
                });
            harness.run();
            // 10 pt from what is painted, whether or not there is a gap around it.
            let painted = page.min(250.0) + 10.0;
            let (near, far, edge) = match side {
                SidebarSide::Left => (bar.get().left(), bar.get().right(), safe.get().left()),
                SidebarSide::Right => (
                    1000.0 - bar.get().right(),
                    1000.0 - bar.get().left(),
                    1000.0 - safe.get().right(),
                ),
            };
            assert_eq!(
                (near, far, edge),
                (painted, 990.0, page),
                "{variant:?} {side:?}"
            );
        }
    }
}

#[test]
fn shell_panels_cover_a_page_that_is_too_narrow_for_them() {
    for width in [160.0, 420.0, 560.0] {
        let mut harness = shell([width, 500.0]);
        harness.state_mut().inspector = true;
        harness.run();
        let safe = harness.state().safe;
        assert!(safe.width() >= width.min(320.0), "{width}: {safe}");
    }
    // Nothing left for the toolbar and the picture must not upset the renderer.
    let mut harness = drawn_shell([160.0, 200.0]);
    harness.run_steps(2);
    harness.render().expect("render");
}

#[test]
fn shell_page_gets_no_clicks_or_scrolling_through_the_sidebar() {
    let mut harness = shell([1000.0, 600.0]);
    harness.run();
    let top = harness.state().row;
    click(&mut harness, 120.0, top + 20.0);
    assert_eq!(harness.state().clicked, 0);
    click(&mut harness, 600.0, top + 20.0);
    assert_eq!(harness.state().clicked, 1);

    scroll(&mut harness, 120.0);
    assert_eq!(harness.state().row, top);
    scroll(&mut harness, 600.0);
    assert!(harness.state().row < top - 50.0);
}

#[test]
fn shell_stays_under_windows() {
    let mut harness = shell([1000.0, 600.0]);
    harness.state_mut().window = true;
    harness.run();
    // A click brings a layer to the front, but only among those of its kind.
    click(&mut harness, 120.0, 500.0);
    let label = harness.get_by_label("On top").rect().center();
    let layer = harness.ctx.layer_id_at(label).expect("a layer");
    assert_eq!(layer.order, egui::Order::Middle);
}

#[test]
fn shell_reflects_the_picture_beneath_the_sidebar() {
    let mut harness = drawn_shell([640.0, 300.0]);
    harness.run_steps(3);
    // It shows through a docked one.
    let image = harness.render().expect("render");
    let [r, g, b, _] = image.get_pixel(200, 140).0;
    assert!(r > g + 10 && r > b + 10, "expected red, got {r} {g} {b}");

    harness.state_mut().variant = SidebarVariant::Floating;
    harness.run_steps(3);
    // In the gap beside the sidebar and in its shadow, below the toolbar.
    let image = harness.render().expect("render");
    let [r, g, b, _] = image.get_pixel(4, 140).0;
    assert!(r > 120 && g < 60 && b < 60, "expected red, got {r} {g} {b}");
}

#[test]
fn shell_darkens_a_white_picture_behind_its_text() {
    let mut harness: Harness<'_> = common::builder([400.0, 340.0], Theme::Light).build_ui(|ui| {
        AppShell::new().show(ui, |shell| {
            shell.page("photo", |page| {
                page.hero(
                    300.0,
                    |ui, rect| {
                        ui.painter().rect_filled(rect, 0.0, Color32::WHITE);
                    },
                    |ui| ui.label("Snow"),
                );
            });
        });
    });
    harness.run_steps(4);
    let text = harness.get_by_label("Snow").rect();
    let image = harness.render().expect("render");
    let (x, y) = (2.0 * (text.right() + 20.0), 2.0 * text.center().y);
    // White on this gray is 4.6:1.
    assert!(image.get_pixel(x as u32, y as u32).0[0] <= 118);
}

#[test]
fn shell_works_without_transparency() {
    let mut harness = drawn_shell([640.0, 300.0]);
    harness.state_mut().variant = SidebarVariant::Floating;
    GlassTheme {
        reduce_transparency: true,
        ..Default::default()
    }
    .apply(&harness.ctx);
    harness.run_steps(3);
    let image = harness.render().expect("render");
    let page = GlassTheme::default().light.page;
    assert_eq!(image.get_pixel(4, 140).0[..3], page.to_array()[..3]);
}

#[test]
fn icon_buttons_are_round_and_have_a_name() {
    let mut harness = Harness::new_ui(|ui| {
        ui.add(Button::icon("★", "Favourite"));
    });
    harness.run();
    let size = harness.get_by_label("Favourite").rect().size();
    assert_eq!(size.x, size.y);
}

#[test]
fn sidebar_takes_the_clicks_on_its_empty_part() {
    let clicks = Cell::new(0);
    let mut harness = Harness::builder().with_size([500.0, 300.0]).build_ui(|ui| {
        // A background that reacts to clicks, painted before the sidebar as its docs ask.
        let all = ui.ctx().content_rect();
        let id = egui::Id::unique("background");
        if ui.interact(all, id, egui::Sense::click()).clicked() {
            clicks.set(clicks.get() + 1);
        }
        Sidebar::new(&mut true).show(ui, |bar| bar.item(SidebarItem::new("Photos")));
    });
    harness.run();
    for (x, expected) in [(120.0, 0), (400.0, 1)] {
        harness.hover_at(pos2(x, 200.0));
        harness.drag_at(pos2(x, 200.0));
        harness.drop_at(pos2(x, 200.0));
        harness.run();
        assert_eq!(clicks.get(), expected);
    }
}

#[test]
fn sidebar_lists_do_not_fade_to_grey() {
    let ends = |rows: usize| {
        let mut harness: Harness<'_> =
            common::builder([300.0, 240.0], Theme::Light).build_ui(move |ui| {
                let all = ui.ctx().content_rect();
                ui.painter().rect_filled(all, 0.0, Color32::RED);
                Sidebar::new(&mut true).show(ui, |bar| {
                    bar.content(|bar| {
                        for _ in 0..rows {
                            bar.ui.add_space(20.0);
                        }
                    });
                });
            });
        harness.run_steps(3);
        let image = harness.render().expect("render");
        image.get_pixel(2 * 130, 2 * 208).0
    };
    assert_eq!(ends(1), ends(60));
}

const SMALL: egui::Vec2 = vec2(300.0, 300.0);

#[test]
fn long_menus_scroll_inside_the_window() {
    let picked = Cell::new(None);
    let mut harness = Harness::builder().with_size(SMALL).build_ui(|ui| {
        let trigger = ui.add(Button::new("File"));
        DropdownMenu::new(&trigger).show(|menu| {
            for i in 0..30 {
                if menu.item(format!("Item {i}")).clicked() {
                    picked.set(Some(i));
                }
            }
        });
    });
    harness.get_by_label("File").click();
    harness.run();
    harness.get_by_label("Item 29").scroll_to_me();
    harness.run();
    let last = harness.get_by_label("Item 29").rect();
    assert!(last.bottom() <= SMALL.y, "the last item is at {last}");
    harness.get_by_label("Item 29").click();
    harness.run();
    assert_eq!(picked.get(), Some(29));
}

#[test]
fn tall_modals_scroll_inside_the_window() {
    for sheet in [false, true] {
        let mut harness = Harness::builder().with_size(SMALL).build_ui_state(
            |ui, open| {
                let content = |ui: &mut egui::Ui| {
                    for i in 0..20 {
                        ui.label(format!("Line {i}"));
                    }
                    if ui.add(Button::new("Done")).clicked() {
                        ui.close();
                    }
                };
                if sheet {
                    Sheet::new(open, "Terms")
                        .width(240.0)
                        .show(ui.ctx(), content);
                } else {
                    Dialog::new(open, "Terms")
                        .width(200.0)
                        .show(ui.ctx(), content);
                }
            },
            true,
        );
        harness.run();
        let title = harness
            .get_by_role_and_label(egui::Role::Label, "Terms")
            .rect();
        harness.get_by_label("Done").scroll_to_me();
        harness.run();
        let done = harness.get_by_label("Done").rect();
        assert!(
            done.bottom() <= SMALL.y,
            "sheet {sheet}: the button is at {done}"
        );
        assert_eq!(
            harness
                .get_by_role_and_label(egui::Role::Label, "Terms")
                .rect(),
            title
        );
        harness.get_by_label("Done").click();
        harness.run();
        assert!(!*harness.state());
    }
}

#[test]
fn a_dialog_can_ignore_clicks_outside() {
    for dismissible in [true, false] {
        let mut harness = Harness::builder().with_size([600.0, 400.0]).build_ui_state(
            |ui, open| {
                Dialog::new(open, "Edit")
                    .dismissible(dismissible)
                    .show(ui.ctx(), |ui| ui.label("Half-typed"));
            },
            true,
        );
        harness.run();
        let outside = pos2(20.0, 20.0);
        harness.drag_at(outside);
        harness.drop_at(outside);
        harness.run();
        assert_eq!(*harness.state(), !dismissible);
        harness.key_press(Key::Escape);
        harness.run();
        assert!(!*harness.state());
    }
}

#[test]
fn checkbox_labels_wrap() {
    let text = "Send me an email whenever somebody replies to one of my comments";
    let mut harness = Harness::builder().with_size([200.0, 200.0]).build_ui(|ui| {
        ui.add(Checkbox::new(&mut true, text));
    });
    harness.run();
    let rect = harness.get_by_label(text).rect();
    assert!(rect.right() <= 200.0 && rect.height() > 40.0, "{rect}");
}

#[test]
fn tabs_are_one_stop_and_follow_the_arrow_keys() {
    let mut harness = Harness::new_ui_state(
        |ui, tab| {
            Tabs::new(tab)
                .tab(0, "Day")
                .tab(1, "Week")
                .tab(2, "Month")
                .show(ui);
            ui.add(Button::new("After"));
        },
        0,
    );
    harness.key_press(Key::Tab);
    harness.run();
    for expected in [1, 2, 2] {
        harness.key_press(Key::ArrowRight);
        harness.run();
        assert_eq!(*harness.state(), expected);
    }
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert_eq!(*harness.state(), 1);
    assert!(harness.get_by_label("Week").is_focused());
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label("After").is_focused());
}

/// Everything painted in the last frame. Unlike a picture it needs no GPU.
fn painted(harness: &Harness<'_>) -> String {
    format!("{:?}", harness.output().shapes)
}

#[test]
fn controls_react_to_the_pointer() {
    type Show = fn(&mut egui::Ui);
    let controls: [(&str, Show); 9] = [
        ("Button", |ui| drop(ui.add(Button::new("Button")))),
        ("Checkbox", |ui| {
            drop(ui.add(Checkbox::new(&mut false, "Checkbox")));
        }),
        ("Input", |ui| {
            drop(ui.add(Input::new(&mut String::new(), "Input")));
        }),
        ("Textarea", |ui| {
            drop(ui.add(Textarea::new(&mut String::new(), "Textarea")));
        }),
        ("Select", |ui| {
            Select::new(&mut 0, "Select").option(0, "Pear").show(ui);
        }),
        ("Slider", |ui| {
            drop(ui.add(Slider::new(&mut 0.5, 0.0..=1.0, "Slider")));
        }),
        ("Switch", |ui| {
            drop(ui.add(Switch::new(&mut false, "Switch")));
        }),
        ("Week", |ui| {
            Tabs::new(&mut 0).tab(0, "Day").tab(1, "Week").show(ui);
        }),
        ("Row", |ui| {
            Sidebar::new(&mut true).show(ui, |bar| bar.item(SidebarItem::new("Row")));
        }),
    ];
    for (label, show) in controls {
        let mut harness = Harness::builder().with_size([400.0, 140.0]).build_ui(show);
        harness.run_steps(4);
        let point = harness.get_by_label(label).rect().center();
        let resting = painted(&harness);
        harness.hover_at(point);
        harness.run_steps(20);
        let hovered = painted(&harness);
        harness.drag_at(point);
        // Not longer, because egui stops counting it as a click after 0.8 seconds.
        harness.run_steps(3);
        let pressed = painted(&harness);
        assert!(resting != hovered, "{label} looks the same when hovered");
        assert!(pressed != hovered, "{label} looks the same when pressed");
        assert!(pressed != resting, "{label} looks at rest when pressed");
    }
}

struct Ask {
    open: bool,
    picked: &'static str,
    valid: bool,
}

fn ask(size: egui::Vec2, lines: usize, delete: &'static str) -> Harness<'static, Ask> {
    let mut harness = Harness::builder().with_size(size).build_ui_state(
        move |ui, state: &mut Ask| {
            let mut picked = "";
            let valid = state.valid;
            Dialog::new(&mut state.open, "Terms")
                .width(240.0)
                .actions(|actions| {
                    if !delete.is_empty() && actions.destructive(delete) {
                        picked = "delete";
                    }
                    if delete.is_empty() && actions.confirm("Save") {
                        picked = "save";
                        if !valid {
                            actions.keep_open();
                        }
                    }
                    if actions.cancel("Cancel") {
                        picked = "cancel";
                    }
                })
                .show(ui.ctx(), |ui| {
                    for i in 0..lines {
                        ui.label(format!("Line {i}"));
                    }
                });
            if !picked.is_empty() {
                state.picked = picked;
            }
        },
        Ask {
            open: true,
            picked: "",
            valid: true,
        },
    );
    harness.run();
    harness
}

#[test]
fn dialog_buttons_have_a_fixed_order_and_stay_in_view() {
    let mut harness = ask(vec2(400.0, 300.0), 40, "");
    let cancel = harness.get_by_label("Cancel").rect();
    let save = harness.get_by_label("Save").rect();
    // Cancel was added last, and still comes first.
    assert!(cancel.right() < save.left(), "{cancel} {save}");
    assert_eq!(cancel.top(), save.top());
    assert_eq!(cancel.width(), save.width());
    assert!(save.bottom() <= 300.0, "{save}");
    harness.get_by_label("Cancel").click();
    harness.run();
    assert_eq!(harness.state().picked, "cancel");
    assert!(!harness.state().open);
}

#[test]
fn long_dialog_buttons_go_above_each_other() {
    let harness = ask(vec2(400.0, 300.0), 1, "Delete everything in this folder");
    let cancel = harness.get_by_label("Cancel").rect();
    let delete = harness
        .get_by_label("Delete everything in this folder")
        .rect();
    assert!(delete.bottom() < cancel.top(), "{delete} {cancel}");
    assert_eq!(delete.width(), 240.0);
}

#[test]
fn enter_picks_the_main_action_but_never_a_destructive_one() {
    let mut harness = ask(vec2(400.0, 300.0), 1, "");
    harness.state_mut().valid = false;
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().picked, "save");
    assert!(harness.state().open, "keep_open was ignored");
    harness.state_mut().valid = true;
    harness.key_press(Key::Enter);
    harness.run();
    assert!(!harness.state().open);

    let mut harness = ask(vec2(400.0, 300.0), 1, "Delete");
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().picked, "");
    assert!(harness.state().open);
}

#[test]
fn enter_works_in_a_dialog_opened_with_the_keyboard() {
    let mut harness = Harness::builder().with_size([400.0, 300.0]).build_ui_state(
        |ui, (open, saved): &mut (bool, bool)| {
            if ui.add(Button::new("Open")).clicked() {
                *open = true;
            }
            Dialog::new(open, "Name")
                .actions(|actions| *saved |= actions.confirm("Save"))
                .show(ui.ctx(), |_| ());
        },
        (false, false),
    );
    harness.run();
    harness.get_by_label("Open").focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(*harness.state(), (true, false));
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(*harness.state(), (false, true));
}

#[test]
fn menu_items_can_be_disabled_and_have_icons_and_shortcuts() {
    let picked = Cell::new("");
    let mut harness = Harness::builder().with_size([400.0, 300.0]).build_ui(|ui| {
        let trigger = ui.add(Button::new("Edit"));
        let keys = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, Key::C);
        DropdownMenu::new(&trigger).show(|menu| {
            if menu
                .item(MenuItem::new("Copy").icon("📋").shortcut(keys))
                .clicked()
            {
                picked.set("copy");
            }
            if menu.item(MenuItem::new("Paste").enabled(false)).clicked() {
                picked.set("paste");
            }
        });
    });
    harness.run();
    let open = |harness: &mut Harness<'_>| {
        harness.get_by_label("Edit").click();
        harness.run();
    };
    open(&mut harness);
    // Both names start after the icon, also the one that has none.
    let texts: Vec<_> = harness
        .output()
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(text) => Some((text.galley.text().to_owned(), text.pos)),
            _ => None,
        })
        .collect();
    let left = |name: &str| texts.iter().find(|t| t.0 == name).expect(name).1.x;
    assert_eq!(left("Copy"), left("Paste"));
    assert!(texts.iter().any(|t| t.0.ends_with('C') && t.0 != "C"));
    harness.get_by_label("Paste").click();
    harness.run();
    assert_eq!(picked.get(), "");
    if harness.query_by_label("Copy").is_none() {
        open(&mut harness);
    }
    harness.get_by_label("Copy").click();
    harness.run();
    assert_eq!(picked.get(), "copy");
}

#[test]
fn sidebar_can_be_resized_within_limits() {
    let left = Cell::new(0.0);
    let mut harness = Harness::builder().with_size([700.0, 300.0]).build_ui(|ui| {
        Sidebar::new(&mut true)
            .resizable(180.0..=300.0)
            .show(ui, |bar| bar.item(SidebarItem::new("Photos")));
        left.set(ui.available_rect_before_wrap().left());
    });
    harness.run();
    let start = left.get();
    let edge = start;
    let mut drag = |to: f32| {
        harness.hover_at(pos2(left.get(), 150.0));
        harness.run_steps(2);
        harness.drag_at(pos2(left.get(), 150.0));
        harness.run_steps(2);
        harness.hover_at(pos2(to, 150.0));
        harness.run_steps(3);
        harness.drop_at(pos2(to, 150.0));
        harness.run_steps(3);
        left.get()
    };
    assert_eq!(drag(edge + 30.0), start + 30.0);
    assert_eq!(drag(690.0), start + 60.0);
    assert_eq!(drag(20.0), start - 60.0);
}

#[test]
fn shell_closes_its_sidebar_when_the_window_gets_narrow() {
    let mut harness = shell([1000.0, 500.0]);
    harness.run();
    assert!(harness.state().sidebar);
    harness.set_size(vec2(500.0, 500.0));
    harness.run();
    assert!(!harness.state().sidebar);
    harness.set_size(vec2(1000.0, 500.0));
    harness.run();
    assert!(harness.state().sidebar, "it should come back");

    // Someone who opens it in a narrow window, or closes it in a wide one, keeps that.
    harness.set_size(vec2(500.0, 500.0));
    harness.run();
    harness.state_mut().sidebar = true;
    harness.run();
    assert!(harness.state().sidebar);
    harness.state_mut().sidebar = false;
    harness.run();
    harness.set_size(vec2(1000.0, 500.0));
    harness.run();
    assert!(!harness.state().sidebar);
}

#[test]
fn toolbar_actions_that_do_not_fit_move_into_a_menu() {
    const NAMES: [&str; 4] = ["Favourite", "Copy", "Print", "Export"];
    let picked = Cell::new(None);
    let mut harness = Harness::builder().with_size([700.0, 400.0]).build_ui(|ui| {
        Toolbar::row(ui, |bar| {
            bar.title("A rather long title for a page");
            bar.flexible_space();
            let actions = NAMES.map(|name| ToolbarAction::new("★", name));
            if let Some(i) = bar.actions(&actions) {
                picked.set(Some(NAMES[i]));
            }
            bar.main_action("Share");
        });
    });
    harness.run();
    assert!(harness.query_by_label("More").is_none());
    let mut before = NAMES.len();
    for width in [400.0, 330.0, 280.0] {
        harness.set_size(vec2(width, 400.0));
        harness.run();
        let shown = NAMES
            .iter()
            .filter(|name| harness.query_by_label(name).is_some())
            .count();
        assert!(shown <= before, "{width}: {shown} after {before}");
        before = shown;
        let share = harness.get_by_label("Share").rect();
        assert!(share.right() <= width, "{width}: {share}");
    }
    assert!(before < NAMES.len());
    harness.get_by_label("More").click();
    harness.run();
    harness.get_by_label("Export").click();
    harness.run();
    assert_eq!(picked.get(), Some("Export"));
}

#[test]
fn search_field_can_be_cleared() {
    let mut harness = Harness::builder().with_size([300.0, 100.0]).build_ui_state(
        |ui, text| {
            ui.add(SearchField::new(text).hint("Search mail"));
        },
        "crab".to_owned(),
    );
    harness.run();
    harness.get_by_label("Clear").click();
    harness.run();
    assert_eq!(harness.state(), "");
    assert!(harness.query_by_label("Clear").is_none());
    // The field has the focus, ready for another word.
    harness.event(egui::Event::Text("reef".into()));
    harness.run();
    assert_eq!(harness.state(), "reef");
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(harness.state(), "");
    assert!(harness.get_by_label("Search mail").is_focused());
}

#[test]
fn list_rows_hold_controls_and_lead_to_more() {
    let clicked = Cell::new(false);
    let mut harness = Harness::builder().with_size([300.0, 400.0]).build_ui_state(
        |ui, on| {
            List::new().title("Network").show(ui, |list| {
                let help = "Turn it off to save battery when you are away from home for long";
                list.row(ListRow::new("Wi-Fi").help(help), |ui| {
                    ui.add(Switch::new(on, "Use Wi-Fi"))
                });
                clicked.set(
                    clicked.get() | list.link(ListRow::new("Storage").value("12 GB")).clicked(),
                );
            });
        },
        false,
    );
    harness.run();
    let row = harness.get_by_label("Wi-Fi").rect();
    let switch = harness.get_by_label("Use Wi-Fi").rect();
    assert!(row.contains_rect(switch), "{row} {switch}");
    assert!((row.center().y - switch.center().y).abs() < 1.0);
    // The help text goes over several lines instead of under the switch.
    assert!(row.height() > 60.0, "{row}");
    harness.get_by_label("Use Wi-Fi").click();
    harness.run();
    assert!(*harness.state());
    harness.get_by_label("Storage").click();
    harness.run();
    assert!(clicked.get());
}

#[test]
fn controls_grow_with_the_control_height() {
    let sizes = |control_height: f32| {
        let mut harness = Harness::builder().with_size([400.0, 300.0]).build_ui(|ui| {
            ui.add(Button::icon("★", "Star"));
            ui.add(Switch::new(&mut true, "Wi-Fi"));
            ui.add(Slider::new(&mut 0.5, 0.0..=1.0, "Volume"));
        });
        let theme = GlassTheme {
            control_height,
            ..Default::default()
        };
        theme.apply(&harness.ctx);
        harness.run();
        ["Star", "Wi-Fi", "Volume"].map(|label| harness.get_by_label(label).rect().height())
    };
    for (small, large) in sizes(28.0).into_iter().zip(sizes(56.0)) {
        assert!((large - 2.0 * small).abs() < 0.1, "{small} and {large}");
    }
}
