//! An app window: a page beneath a sidebar, a toolbar and an inspector.

use backdrop::{Fold, Scene};
use eframe::egui::{self, Color32, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, vec2};
use ferriglass::{
    GlassTheme,
    components::{
        app_shell::{AppShell, PageUi},
        badge::Badge,
        button::Button,
        expanding_button::ExpandingButton,
        list::{List, ListRow},
        select::Select,
        sidebar::{Sidebar, SidebarCollapse, SidebarItem, sidebar_trigger},
        slider::Slider,
        switch::Switch,
        toolbar::ToolbarAction,
        tooltip::tooltip,
    },
};

struct Place {
    name: &'static str,
    /// In metres.
    height: u32,
    sky: [Color32; 2],
    sun: ([f32; 2], Color32),
    /// The furthest range and the closest one. Those between them are a mix.
    rock: [Color32; 2],
}

const PLACES: [Place; 6] = [
    Place {
        name: "Granite Ridge",
        height: 2430,
        sky: [rgb(92, 104, 190), rgb(255, 190, 150)],
        sun: ([0.62, 0.42], rgb(255, 226, 176)),
        rock: [rgb(238, 150, 146), rgb(66, 44, 104)],
    },
    Place {
        name: "Crab Lagoon",
        height: 12,
        sky: [rgb(54, 148, 226), rgb(206, 240, 248)],
        sun: ([0.25, 0.22], rgb(255, 252, 232)),
        rock: [rgb(122, 206, 214), rgb(10, 92, 122)],
    },
    Place {
        name: "Pine Valley",
        height: 1180,
        sky: [rgb(126, 178, 214), rgb(246, 236, 206)],
        sun: ([0.7, 0.3], rgb(255, 246, 214)),
        rock: [rgb(166, 200, 170), rgb(20, 74, 62)],
    },
    Place {
        name: "Rust Canyon",
        height: 860,
        sky: [rgb(84, 156, 214), rgb(255, 222, 178)],
        sun: ([0.35, 0.3], rgb(255, 238, 200)),
        rock: [rgb(246, 170, 112), rgb(134, 42, 34)],
    },
    Place {
        name: "Glass Peak",
        height: 3105,
        sky: [rgb(40, 92, 176), rgb(190, 220, 246)],
        sun: ([0.8, 0.2], rgb(250, 252, 255)),
        rock: [rgb(172, 200, 236), rgb(38, 58, 112)],
    },
    Place {
        name: "Quiet Fjord",
        height: 240,
        sky: [rgb(112, 118, 178), rgb(244, 206, 214)],
        sun: ([0.3, 0.4], rgb(255, 230, 214)),
        rock: [rgb(172, 158, 200), rgb(24, 48, 88)],
    },
];

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

struct Shell {
    sidebar: bool,
    inspector: bool,
    place: usize,
    favourites: [bool; PLACES.len()],
    offline: bool,
    season: usize,
    distance: f32,
    more: bool,
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default().with_inner_size([1160.0, 760.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ferriglass app shell",
        options,
        Box::new(|cc| Ok(Box::new(Shell::new(cc)))),
    )
}

impl eframe::App for Shell {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        AppShell::new().show(ui, |shell| {
            let sidebar = Sidebar::new(&mut self.sidebar)
                .collapse(SidebarCollapse::Offcanvas)
                .resizable(200.0..=320.0);
            shell.sidebar(sidebar, |bar| {
                bar.content(|bar| {
                    bar.group("Places", |bar| {
                        for (i, place) in PLACES.iter().enumerate() {
                            let item = SidebarItem::new(place.name).icon("🗻");
                            if bar.item(item.selected(self.place == i)).clicked() {
                                self.place = i;
                            }
                        }
                    });
                    bar.group("Collections", |bar| {
                        let count = self.favourites.iter().filter(|f| **f).count();
                        let item = SidebarItem::new("Favourites").icon("★");
                        bar.item(item.badge(count.to_string()));
                    });
                });
            });
            shell.inspector(self.inspector, "Details", |ui| {
                let place = self.place;
                details(
                    ui,
                    place,
                    &mut self.offline,
                    &mut self.season,
                    &mut self.distance,
                );
            });
            shell.toolbar(|bar| {
                bar.group(|ui| sidebar_trigger(ui, &mut self.sidebar));
                bar.title("Places");
                bar.flexible_space();
                let star = if self.favourites[self.place] {
                    "★"
                } else {
                    "☆"
                };
                let actions = [
                    ToolbarAction::new(star, "Favourite"),
                    ToolbarAction::new("📋", "Copy link"),
                    ToolbarAction::new("📷", "Add a photo"),
                ];
                if bar.actions(&actions) == Some(0) {
                    self.favourites[self.place] = !self.favourites[self.place];
                }
                bar.group(|ui| {
                    let button = ui.add(Button::icon("ℹ", "Details").ghost());
                    tooltip(&button, "Details");
                    if button.clicked() {
                        self.inspector = !self.inspector;
                    }
                });
            });
            shell.page(self.place, |page| self.page(page));
        });
    }
}

impl Shell {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(render_state) = &cc.wgpu_render_state {
            ferriglass::install(&cc.egui_ctx, render_state);
        }
        Self {
            sidebar: true,
            inspector: true,
            place: 0,
            favourites: [true, false, false, true, false, false],
            offline: true,
            season: 1,
            distance: 0.4,
            more: true,
        }
    }

    fn page(&mut self, page: &mut PageUi<'_>) {
        let Place { name, height, .. } = PLACES[self.place];
        page.hero(
            360.0,
            |ui, rect| landscape(ui, rect, self.place),
            |ui| {
                let size = GlassTheme::get(ui.ctx()).text.large_title;
                ui.label(RichText::new(name).size(size).strong());
                ui.label(format!("{height} m above the sea"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add(Button::new("Plan a visit").prominent());
                    let more = ExpandingButton::new(&mut self.more, "➕", "More")
                        .action("📷", "Add a photo")
                        .action("✏", "Write a note")
                        .action("📋", "Copy link");
                    more.show(ui);
                });
            },
        );
        page.ui.add_space(18.0);
        page.section(|ui| {
            ui.label(
                "The path starts behind the harbour and climbs through the woods. Take water: \
                 there is none after the second bridge. On a clear day you can see all the way \
                 to the coast from the top.",
            );
        });
        page.ui.add_space(18.0);
        page.shelf("Nearby", |ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            let here = self.place;
            for i in (0..PLACES.len()).filter(|i| *i != here) {
                if thumbnail(ui, i, vec2(200.0, 140.0)).clicked() {
                    self.place = i;
                }
            }
        });
        page.ui.add_space(18.0);
        page.shelf("Highest", |ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            let mut order: Vec<usize> = (0..PLACES.len()).collect();
            order.sort_by_key(|i| std::cmp::Reverse(PLACES[*i].height));
            for i in order {
                if thumbnail(ui, i, vec2(280.0, 190.0)).clicked() {
                    self.place = i;
                }
            }
        });
    }
}

fn details(ui: &mut Ui, place: usize, offline: &mut bool, season: &mut usize, distance: &mut f32) {
    let muted = GlassTheme::colors(ui).muted;
    let Place { name, height, .. } = PLACES[place];
    ui.spacing_mut().item_spacing.y = 12.0;
    let size = GlassTheme::get(ui.ctx()).text.title;
    ui.label(RichText::new(name).size(size).strong());
    ui.horizontal(|ui| {
        ui.add(Badge::new(format!("{height} m")));
        ui.add(Badge::new("Open all year"));
    });
    List::new()
        .footer("Maps are saved the next time you are on Wi-Fi")
        .show(ui, |list| {
            list.row(ListRow::new("Keep offline").icon("💾"), |ui| {
                ui.add(Switch::new(offline, "Keep offline"))
            });
            list.link(ListRow::new("Photos").icon("📷").value("128"));
            list.row(ListRow::new("Season").icon("☀"), |ui| {
                let mut select = Select::new(season, "Season").inline();
                for (i, name) in ["Spring", "Summer", "Autumn"].into_iter().enumerate() {
                    select = select.option(i, name);
                }
                select.show(ui)
            });
        });
    ui.label(RichText::new("Show places within").color(muted));
    ui.add(Slider::new(distance, 0.0..=1.0, "Distance").width(240.0));
    ui.label(format!("{:.0} km", *distance * 100.0));
}

fn thumbnail(ui: &mut Ui, place: usize, size: Vec2) -> egui::Response {
    let name = PLACES[place].name;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        landscape(ui, rect, place);
        // Pictures can't have round corners, so the page covers them.
        let radius = GlassTheme::get(ui.ctx()).radius.card;
        let page = Stroke::new(radius * 0.42, GlassTheme::colors(ui).page);
        ui.painter_at(rect)
            .rect_stroke(rect, radius, page, StrokeKind::Outside);
        if response.hovered() || response.has_focus() {
            let accent = GlassTheme::colors(ui).accent;
            let stroke = Stroke::new(3.0, accent);
            ui.painter()
                .rect_stroke(rect, radius, stroke, StrokeKind::Inside);
        }
        ui.label(name);
        response
    })
    .inner
}

/// Mountains in the haze, different for each place.
fn landscape(ui: &Ui, rect: Rect, place: usize) {
    const RANGES: usize = 5;
    let Place { sky, sun, rock, .. } = PLACES[place];
    let folds: [Fold; RANGES] = std::array::from_fn(|i| {
        let near = i as f32 / (RANGES - 1) as f32;
        let lit = rock[0].lerp_to_gamma(rock[1], near);
        let slope = if i % 2 == 0 { 0.06 } else { -0.06 };
        let edge = 0.46 + 0.42 * near;
        Fold {
            edge: [edge - slope, edge + slope],
            swing: 0.1 - 0.04 * near,
            lit: [lit, lit.lerp_to_gamma(sun.1, 0.12)],
            // The haze is thickest at the foot of the furthest ones.
            deep: lit.lerp_to_gamma(sky[1], 0.55 * (1.0 - near)),
        }
    });
    let scene = Scene {
        sky,
        light: sun,
        folds: &folds,
        rough: 1.0,
        seed: place as f32 * 1.7,
    };
    scene.paint(ui.painter(), rect);
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use eframe::egui::{Theme, pos2};

    #[test]
    fn shell() {
        let mut results = egui_kittest::SnapshotResults::new();
        for (mode, theme) in [("light", Theme::Light), ("dark", Theme::Dark)] {
            let mut harness = egui_kittest::Harness::builder()
                .with_size([1160.0, 760.0])
                .with_pixels_per_point(2.0)
                .with_theme(theme)
                .wgpu()
                .build_eframe(|cc| Shell::new(cc));
            harness.run_steps(4);
            results.add(harness.try_snapshot(format!("shell_{mode}")));
            harness.hover_at(pos2(560.0, 600.0));
            harness.event(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -330.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Default::default(),
            });
            harness.run_steps(60);
            results.add(harness.try_snapshot(format!("shell_{mode}_scrolled")));
        }
        results.unwrap();
    }
}
