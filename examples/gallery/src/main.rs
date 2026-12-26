//! Every component over a background you can change.

use eframe::egui::{
    self, Align2, Area, Color32, Id, Mesh, Pos2, Rect, Shape, Theme, Ui, Vec2, pos2, vec2,
};
use ferriglass::{
    GlassTheme,
    components::{
        button::{Button, ButtonSize},
        card::Card,
        dialog::Dialog,
        input::Input,
        popover::Popover,
        slider::Slider,
        switch::Switch,
        tabs::Tabs,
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
    animate: bool,
    solid: bool,
    dialog: bool,
    volume: f32,
    name: String,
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
        self.toolbar(ui);
        self.controls(ui);
        self.actions(ui);
        Dialog::new(&mut self.dialog, "Delete this photo?")
            .description("You can't undo this.")
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    if ui.add(Button::new("Cancel")).clicked()
                        | ui.add(Button::new("Delete").destructive()).clicked()
                    {
                        ui.close();
                    }
                });
            });
    }
}

impl Gallery {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(render_state) = &cc.wgpu_render_state {
            ferriglass::install(&cc.egui_ctx, render_state);
        }
        Self {
            background: Background::Orbs,
            animate: true,
            solid: false,
            dialog: false,
            volume: 0.4,
            name: String::new(),
            time: 0.0,
        }
    }

    fn toolbar(&mut self, ui: &Ui) {
        Area::new(Id::unique("toolbar"))
            .anchor(Align2::CENTER_TOP, vec2(0.0, 20.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 16.0;
                    Tabs::new(&mut self.background)
                        .tab(Background::Orbs, "Orbs")
                        .tab(Background::Stripes, "Stripes")
                        .tab(Background::Text, "Text")
                        .show(ui);
                    Toolbar::new().show(ui, |ui| {
                        let dark = ui.visuals().dark_mode;
                        let mode = ui.add(Button::new(if dark { "Light" } else { "Dark" }).ghost());
                        tooltip(&mode, "Switch between light and dark");
                        if mode.clicked() {
                            ui.ctx()
                                .set_theme(if dark { Theme::Light } else { Theme::Dark });
                        }
                        let options = ui.add(Button::new("Options").ghost());
                        Popover::new(&options).show(|ui| self.options(ui));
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

    fn controls(&mut self, ui: &Ui) {
        Area::new(Id::unique("controls"))
            .default_pos([90.0, 160.0])
            .movable(true)
            .show(ui.ctx(), |ui| {
                Card::new()
                    .title("Controls")
                    .description("Drag this card around")
                    .width(320.0)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 14.0;
                        ui.add(
                            Input::new(&mut self.name, "Name")
                                .hint("Your name")
                                .width(280.0),
                        );
                        ui.horizontal(|ui| {
                            ui.add(Slider::new(&mut self.volume, 0.0..=1.0, "Volume").width(240.0));
                            ui.label(format!("{:.0}%", self.volume * 100.0));
                        });
                        ui.horizontal(|ui| {
                            ui.add(Switch::new(&mut self.animate, "Animate"));
                            ui.label("Animate");
                        });
                    });
            });
    }

    fn actions(&mut self, ui: &Ui) {
        Area::new(Id::unique("actions"))
            .default_pos([560.0, 260.0])
            .movable(true)
            .show(ui.ctx(), |ui| {
                Card::new().title("Actions").width(300.0).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(12.0);
                    ui.horizontal(|ui| {
                        ui.add(Button::new("Glass"));
                        ui.add(Button::new("Prominent").prominent());
                    });
                    let delete = Button::new("Delete…").destructive().size(ButtonSize::Large);
                    if ui.add(delete).clicked() {
                        self.dialog = true;
                    }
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
