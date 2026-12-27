//! Every component over a background you can change.

use eframe::egui::{
    self, Align2, Area, Color32, Id, Key, KeyboardShortcut, Mesh, Modifiers, Pos2, Rect, Shape,
    Theme, Ui, Vec2, pos2, vec2,
};
use ferriglass::{
    GlassTheme,
    components::{
        avatar::Avatar,
        badge::{Badge, BadgeVariant},
        button::Button,
        card::Card,
        checkbox::Checkbox,
        dialog::Dialog,
        dropdown_menu::{DropdownMenu, MenuItem},
        input::Input,
        label::Label,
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
        toolbar::Toolbar,
        tooltip::tooltip,
    },
};

#[derive(Clone, Copy, PartialEq)]
enum Background {
    Orbs,
    Stripes,
    Text,
}

struct Gallery {
    background: Background,
    sidebar: bool,
    animate: bool,
    solid: bool,
    dialog: bool,
    sheet: bool,
    volume: f32,
    name: String,
    notes: String,
    search: String,
    role: usize,
    range: usize,
    updates: bool,
    time: f32,
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 680.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ferriglass gallery",
        options,
        Box::new(|cc| Ok(Box::new(Gallery::new(cc)))),
    )
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        if self.animate {
            self.time += ui.input(|i| i.stable_dt).min(0.1);
            ui.ctx().request_repaint();
        }
        self.paint_background(ui);
        self.sidebar(ui);
        self.toolbar(ui);
        self.form(ui);
        self.actions(ui);
        Sheet::new(&mut self.sheet, "Filters")
            .description("Choose what to show")
            .show(ui.ctx(), |ui| {
                ui.add(Checkbox::new(&mut self.updates, "Only updates"));
                ui.add_space(8.0);
                if ui.add(Button::new("Done").prominent()).clicked() {
                    ui.close();
                }
            });
        Dialog::new(&mut self.dialog, "Delete this photo?")
            .description("You can't undo this.")
            .actions(|actions| {
                actions.cancel("Cancel");
                actions.destructive("Delete");
            })
            .show(ui.ctx(), |_| ());
    }
}

impl Gallery {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(render_state) = &cc.wgpu_render_state {
            ferriglass::install(&cc.egui_ctx, render_state);
        }
        Self {
            background: Background::Orbs,
            sidebar: true,
            animate: true,
            solid: false,
            dialog: false,
            sheet: false,
            volume: 0.4,
            name: String::new(),
            notes: String::new(),
            search: String::new(),
            role: 0,
            range: 1,
            updates: true,
            time: 0.0,
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        let sidebar = Sidebar::new(&mut self.sidebar).resizable(200.0..=320.0);
        sidebar.show(ui, |bar| {
            if bar.expanded() >= 1.0 {
                bar.header(|bar| {
                    let width = bar.ui.available_width();
                    bar.ui.add(SearchField::new(&mut self.search).width(width));
                });
            }
            bar.content(|bar| {
                bar.group("Background", |bar| {
                    for (value, icon, name) in [
                        (Background::Orbs, "🎨", "Orbs"),
                        (Background::Stripes, "📊", "Stripes"),
                        (Background::Text, "📖", "Text"),
                    ] {
                        let selected = self.background == value;
                        let item = SidebarItem::new(name).icon(icon).selected(selected);
                        if bar.item(item).clicked() {
                            self.background = value;
                        }
                    }
                });
                bar.group("Overlays", |bar| {
                    bar.submenu(SidebarItem::new("Open").icon("🗖"), |bar| {
                        if bar.item(SidebarItem::new("Dialog")).clicked() {
                            self.dialog = true;
                        }
                        if bar.item(SidebarItem::new("Sheet")).clicked() {
                            self.sheet = true;
                        }
                    });
                    bar.item(SidebarItem::new("Inbox").icon("✉").badge("12"));
                });
            });
            bar.footer(|bar| {
                bar.ui.horizontal(|ui| {
                    ui.add(Avatar::new("Ferris Crab"));
                    ui.label("Ferris");
                });
            });
        });
    }

    fn toolbar(&mut self, ui: &mut Ui) {
        let page = ui.available_rect_before_wrap();
        Area::new(Id::unique("toolbar"))
            .fixed_pos(page.min + vec2(20.0, 14.0))
            .show(ui.ctx(), |ui| {
                Toolbar::new().show(ui, |ui| {
                    sidebar_trigger(ui, &mut self.sidebar);
                    ui.add(Separator::vertical());
                    let dark = ui.visuals().dark_mode;
                    let mode = ui.add(Button::new(if dark { "Light" } else { "Dark" }).ghost());
                    tooltip(&mode, "Switch between light and dark");
                    if mode.clicked() {
                        ui.ctx()
                            .set_theme(if dark { Theme::Light } else { Theme::Dark });
                    }
                    let options = ui.add(Button::new("Options").ghost());
                    Popover::new(&options).show(|ui| self.options(ui));
                    let file = ui.add(Button::new("File").ghost());
                    DropdownMenu::new(&file).show(|menu| {
                        let keys = |key| KeyboardShortcut::new(Modifiers::COMMAND, key);
                        menu.item(MenuItem::new("Rename").icon("✏"));
                        menu.item(MenuItem::new("Copy").icon("📋").shortcut(keys(Key::C)));
                        menu.item(MenuItem::new("Paste").enabled(false).shortcut(keys(Key::V)));
                        menu.separator();
                        let delete = MenuItem::new("Delete…").icon("🗑").destructive();
                        if menu.item(delete).clicked() {
                            self.dialog = true;
                        }
                    });
                });
            });
    }

    fn options(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.add(Switch::new(&mut self.animate, "Animate background"));
            ui.label("Animate background");
        });
        ui.horizontal(|ui| {
            let solid = ui.add(Switch::new(&mut self.solid, "Reduce transparency"));
            ui.label("Reduce transparency");
            if solid.changed() {
                GlassTheme {
                    reduce_transparency: self.solid,
                    ..Default::default()
                }
                .apply(ui.ctx());
            }
        });
    }

    fn form(&mut self, ui: &Ui) {
        Area::new(Id::unique("form"))
            .default_pos([290.0, 96.0])
            .default_width(320.0)
            .movable(true)
            .show(ui.ctx(), |ui| {
                Card::new()
                    .title("Profile")
                    .description("Drag this card around")
                    .width(280.0)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 14.0;
                        Label::new("Name").required().show(ui, |ui| {
                            ui.add(
                                Input::new(&mut self.name, "Name")
                                    .hint("Your name")
                                    .width(280.0),
                            )
                        });
                        Label::new("Role").show(ui, |ui| {
                            Select::new(&mut self.role, "Role")
                                .option(0, "Designer")
                                .option(1, "Engineer")
                                .option(2, "Crab")
                                .width(280.0)
                                .show(ui)
                        });
                        Label::new("Notes")
                            .help("Only you can see this")
                            .show(ui, |ui| {
                                ui.add(Textarea::new(&mut self.notes, "Notes").width(280.0))
                            });
                        ui.add(Checkbox::new(&mut self.updates, "Send me updates"));
                        ui.add(Button::new("Save").prominent());
                    });
            });
    }

    fn actions(&mut self, ui: &Ui) {
        Area::new(Id::unique("actions"))
            .default_pos([660.0, 150.0])
            .default_width(310.0)
            .movable(true)
            .show(ui.ctx(), |ui| {
                Card::new().title("Activity").width(270.0).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 16.0;
                    Tabs::new(&mut self.range)
                        .tab(0, "Day")
                        .tab(1, "Week")
                        .tab(2, "Month")
                        .show(ui);
                    ui.horizontal(|ui| {
                        ui.add(Badge::new("New").variant(BadgeVariant::Accent));
                        ui.add(Badge::new("Draft"));
                        ui.add(Badge::new("v0.1").variant(BadgeVariant::Outline));
                    });
                    ui.horizontal(|ui| {
                        ui.add(Slider::new(&mut self.volume, 0.0..=1.0, "Volume").width(220.0));
                        ui.label(format!("{:.0}%", self.volume * 100.0));
                    });
                    ui.add(Separator::horizontal());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        ui.add(Skeleton::circle(40.0));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 8.0;
                            ui.add_space(4.0);
                            ui.add(Skeleton::new([170.0, 12.0]));
                            ui.add(Skeleton::new([110.0, 12.0]));
                        });
                    });
                    ui.horizontal(|ui| {
                        if ui.add(Button::new("Filters")).clicked() {
                            self.sheet = true;
                        }
                        if ui.add(Button::new("Delete…").destructive()).clicked() {
                            self.dialog = true;
                        }
                    });
                });
            });
    }

    fn paint_background(&self, ui: &Ui) {
        let area = ui.ctx().content_rect();
        let dark = ui.visuals().dark_mode;
        let painter = ui.painter();
        let base = Color32::from_gray(if dark { 16 } else { 238 });
        painter.rect_filled(area, 0.0, base);
        let colors = [
            Color32::from_rgb(255, 94, 87),
            Color32::from_rgb(64, 120, 255),
            Color32::from_rgb(40, 200, 120),
            Color32::from_rgb(255, 189, 46),
            Color32::from_rgb(176, 82, 222),
        ];
        match self.background {
            Background::Orbs => {
                for (i, color) in colors.iter().enumerate() {
                    let phase = self.time * 0.25 + i as f32 * 1.3;
                    let center = area.center()
                        + vec2(phase.cos() * 0.36, (phase * 1.4).sin() * 0.34) * area.size();
                    painter.add(orb(center, 210.0, *color));
                }
            }
            Background::Stripes => {
                let mut x = area.left() - 80.0 + (self.time * 20.0) % 400.0 - 400.0;
                for color in colors.iter().cycle() {
                    if x > area.right() {
                        break;
                    }
                    let bar = Rect::from_min_size(pos2(x, area.top()), vec2(40.0, area.height()));
                    painter.rect_filled(bar, 0.0, *color);
                    x += 80.0;
                }
            }
            Background::Text => {
                let ink = Color32::from_gray(if dark { 225 } else { 40 });
                let mut y = area.top() - (self.time * 20.0) % 34.0;
                while y < area.bottom() {
                    painter.text(
                        pos2(area.left() + 16.0, y),
                        Align2::LEFT_TOP,
                        "Ferris swims sideways through the liquid glass. ".repeat(5),
                        egui::FontId::proportional(20.0),
                        ink,
                    );
                    y += 34.0;
                }
            }
        }
    }
}

fn orb(center: Pos2, radius: f32, color: Color32) -> Shape {
    const STEPS: u32 = 48;
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color);
    for i in 0..STEPS {
        let angle = i as f32 / STEPS as f32 * std::f32::consts::TAU;
        mesh.colored_vertex(center + radius * Vec2::angled(angle), Color32::TRANSPARENT);
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % STEPS);
    }
    Shape::mesh(mesh)
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn gallery() {
        let mut results = egui_kittest::SnapshotResults::new();
        for theme in [Theme::Light, Theme::Dark] {
            let mut harness = egui_kittest::Harness::builder()
                .with_size([1000.0, 680.0])
                .with_pixels_per_point(2.0)
                .with_theme(theme)
                .wgpu()
                .build_eframe(|cc| Gallery {
                    animate: false,
                    time: 3.0,
                    ..Gallery::new(cc)
                });
            harness.run_steps(4);
            let mode = if theme == Theme::Dark {
                "dark"
            } else {
                "light"
            };
            results.add(harness.try_snapshot(format!("gallery_{mode}")));
        }
        results.unwrap();
    }
}
