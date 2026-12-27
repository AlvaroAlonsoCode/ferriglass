//! An app window: a page beneath a sidebar, a toolbar and an inspector.

use eframe::egui::{
    self, Color32, Mesh, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};
use ferriglass::{
    GlassTheme,
    components::{
        app_shell::{AppShell, PageUi},
        badge::Badge,
        button::Button,
        expanding_button::ExpandingButton,
        list::{List, ListRow},
        sidebar::{Sidebar, SidebarCollapse, SidebarItem, sidebar_trigger},
        slider::Slider,
        switch::Switch,
        toolbar::ToolbarAction,
        tooltip::tooltip,
    },
};

/// Name, height in metres, and the colours of its sky and rock.
const PLACES: [(&str, u32, [Color32; 2], Color32); 6] = [
    ("Granite Ridge", 2430, SUNSET, rgb(70, 52, 92)),
    ("Crab Lagoon", 12, NOON, rgb(22, 104, 128)),
    ("Pine Valley", 1180, MORNING, rgb(34, 92, 70)),
    ("Rust Canyon", 860, SUNSET, rgb(150, 58, 34)),
    ("Glass Peak", 3105, NOON, rgb(66, 86, 130)),
    ("Quiet Fjord", 240, MORNING, rgb(40, 66, 96)),
];
const SUNSET: [Color32; 2] = [rgb(255, 122, 92), rgb(255, 208, 122)];
const NOON: [Color32; 2] = [rgb(58, 146, 236), rgb(176, 224, 250)];
const MORNING: [Color32; 2] = [rgb(120, 170, 220), rgb(252, 226, 190)];

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

struct Shell {
    sidebar: bool,
    inspector: bool,
    place: usize,
    favourites: [bool; PLACES.len()],
    offline: bool,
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
                        for (i, (name, ..)) in PLACES.iter().enumerate() {
                            let item = SidebarItem::new(*name).icon("🗻");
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
                details(ui, self.place, &mut self.offline, &mut self.distance);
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
            distance: 0.4,
            more: true,
        }
    }

    fn page(&mut self, page: &mut PageUi<'_>) {
        let (name, height, ..) = PLACES[self.place];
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
            order.sort_by_key(|i| std::cmp::Reverse(PLACES[*i].1));
            for i in order {
                if thumbnail(ui, i, vec2(280.0, 190.0)).clicked() {
                    self.place = i;
                }
            }
        });
    }
}

fn details(ui: &mut Ui, place: usize, offline: &mut bool, distance: &mut f32) {
    let muted = GlassTheme::colors(ui).muted;
    let (name, height, ..) = PLACES[place];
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
            list.text(ListRow::new("Best season").icon("☀").value("June"));
        });
    ui.label(RichText::new("Show places within").color(muted));
    ui.add(Slider::new(distance, 0.0..=1.0, "Distance").width(240.0));
    ui.label(format!("{:.0} km", *distance * 100.0));
}

fn thumbnail(ui: &mut Ui, place: usize, size: Vec2) -> egui::Response {
    let name = PLACES[place].0;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        landscape(ui, rect, place);
        if response.hovered() || response.has_focus() {
            let accent = GlassTheme::colors(ui).accent;
            let stroke = Stroke::new(3.0, accent);
            ui.painter()
                .rect_stroke(rect, 0.0, stroke, StrokeKind::Inside);
        }
        ui.label(name);
        response
    })
    .inner
}

/// A sky with a sun and three ranges of mountains, different for each place.
fn landscape(ui: &Ui, rect: Rect, place: usize) {
    let (_, _, [top, bottom], rock) = PLACES[place];
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let mut sky = Mesh::default();
    for (y, color) in [(rect.top(), top), (rect.bottom(), bottom)] {
        sky.colored_vertex(pos2(rect.left(), y), color);
        sky.colored_vertex(pos2(rect.right(), y), color);
    }
    sky.add_triangle(0, 1, 2);
    sky.add_triangle(1, 2, 3);
    painter.add(Shape::mesh(sky));
    let at = |x: f32, y: f32| rect.lerp_inside(vec2(x, y));
    let sun = at(0.12 + 0.13 * place as f32, 0.3);
    let light = Color32::from_rgb(255, 246, 220);
    painter.circle_filled(sun, rect.height() * 0.09, light);

    for range in 0..3 {
        let color = bottom.lerp_to_gamma(rock, 0.45 + 0.275 * range as f32);
        let mut hills = Mesh::default();
        const STEPS: u32 = 96;
        for i in 0..=STEPS {
            let x = i as f32 / STEPS as f32;
            let phase = place as f32 * 1.7 + range as f32 * 2.3;
            let wave = (x * 5.0 + phase).sin() * 0.09
                + (x * 13.0 + phase * 2.0).sin() * 0.04
                + (x * 31.0 + phase * 3.0).sin() * 0.012;
            hills.colored_vertex(at(x, 0.5 + 0.15 * range as f32 + wave), color);
            hills.colored_vertex(at(x, 1.0), color);
            if i > 0 {
                let i = 2 * i;
                hills.add_triangle(i - 2, i - 1, i);
                hills.add_triangle(i - 1, i, i + 1);
            }
        }
        painter.add(Shape::mesh(hills));
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use eframe::egui::Theme;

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
