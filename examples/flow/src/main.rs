//! A focus timer in one piece of glass, which flows from each step into the next.

use backdrop::Wallpaper;
use eframe::egui::{
    self, Align, Layout, Pos2, Rect, RichText, Ui, UiBuilder, Vec2, emath::easing::cubic_out, lerp,
    pos2, vec2,
};
use ferriglass::{
    GlassContainer, GlassTheme,
    components::{
        button::Button,
        input::Input,
        label::Label,
        list::{List, ListRow},
        tabs::Tabs,
        wheel::Wheel,
    },
};

/// Height of the drops that come out of the main shape.
const DROP: f32 = 44.0;
/// Between the main shape and its drops once they are out.
const GAP: f32 = 12.0;
/// How far the glass stretches before a drop breaks off.
const STRETCH: f32 = 28.0;
/// Sessions in the summary.
const SHOWN: usize = 3;

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Idle,
    Setup,
    Running,
    Done,
}

struct Session {
    task: String,
    seconds: f64,
}

struct Flow {
    step: Step,
    /// Where the shapes were when this step began, and when that was.
    from: [Rect; 3],
    since: f64,
    /// How long the glass takes to get to its new shape.
    duration: f64,
    wallpaper: Wallpaper,
    task: String,
    minutes: u32,
    /// Seconds before the last pause, and when the clock went on after it.
    counted: f64,
    resumed: Option<f64>,
    sessions: Vec<Session>,
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([760.0, 560.0])
            .with_min_inner_size([420.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ferriglass flow",
        options,
        Box::new(|cc| Ok(Box::new(Flow::new(cc)))),
    )
}

impl eframe::App for Flow {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let now = ui.input(|i| i.time);
        self.duration = f64::from(ui.style().animation_time) * 5.0;
        if self.step == Step::Running && self.spent(now) >= self.planned() {
            self.finish(now);
        }

        let window = ui.max_rect();
        let dark = ui.visuals().dark_mode;
        self.wallpaper.paint(ui.painter(), window, dark, 0.0);

        let progress = self.progress(now);
        let center = window.center().to_vec2();
        let shapes = self.shapes(now).map(|shape| shape.translate(center));
        let targets = self.targets().map(|shape| shape.translate(center));
        let radius = GlassTheme::get(ui.ctx()).radius.modal;
        // Loose while it moves, and apart at rest, so that the drops are round again.
        let stretch = STRETCH * (4.0 * progress * (1.0 - progress)).sqrt();
        GlassContainer::new(GlassTheme::colors(ui).glass.panel)
            .spacing(stretch)
            .show(ui, |ui, glass| {
                for shape in shapes {
                    glass.add(shape, radius);
                }
                // Laid out where it ends up, and uncovered as the glass gets there.
                for (i, (shape, target)) in shapes.into_iter().zip(targets).enumerate() {
                    let builder = UiBuilder::new()
                        .id_salt((self.step as u8, i))
                        .max_rect(target)
                        .layout(Layout::top_down(Align::Center));
                    let mut ui = ui.new_child(builder);
                    ui.shrink_clip_rect(shape);
                    ui.multiply_opacity(progress.powi(2));
                    match i {
                        0 => self.main(&mut ui, now),
                        _ => self.drop(&mut ui, i == 1, now),
                    }
                }
            });

        if progress < 1.0 {
            ui.ctx().request_repaint();
        } else if self.resumed.is_some() {
            let tick = std::time::Duration::from_millis(100);
            ui.ctx().request_repaint_after(tick);
        }
    }
}

/// The steps, and how they lead to each other.
impl Flow {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(render_state) = &cc.wgpu_render_state {
            ferriglass::install(&cc.egui_ctx, render_state);
        }
        let mut flow = Self {
            step: Step::Idle,
            from: [Rect::ZERO; 3],
            since: f64::NEG_INFINITY,
            duration: 0.0,
            wallpaper: Wallpaper::Valley,
            task: String::new(),
            minutes: 25,
            counted: 0.0,
            resumed: None,
            sessions: Vec::new(),
        };
        flow.from = flow.targets();
        flow
    }

    fn go(&mut self, step: Step, now: f64) {
        self.from = self.shapes(now);
        self.since = now;
        self.step = step;
    }

    fn start(&mut self, now: f64) {
        self.counted = 0.0;
        self.resumed = Some(now);
        self.go(Step::Running, now);
    }

    fn pause_or_resume(&mut self, now: f64) {
        self.counted = self.spent(now);
        self.resumed = match self.resumed {
            Some(_) => None,
            None => Some(now),
        };
    }

    fn finish(&mut self, now: f64) {
        let task = match self.task.trim() {
            "" => "Untitled",
            task => task,
        };
        self.sessions.push(Session {
            task: task.to_owned(),
            seconds: self.spent(now),
        });
        self.resumed = None;
        self.go(Step::Done, now);
    }

    fn planned(&self) -> f64 {
        f64::from(self.minutes) * 60.0
    }

    fn spent(&self, now: f64) -> f64 {
        let running = self.resumed.map_or(0.0, |since| now - since);
        (self.counted + running).min(self.planned())
    }
}

/// The glass.
impl Flow {
    fn progress(&self, now: f64) -> f32 {
        if self.duration <= 0.0 {
            return 1.0;
        }
        cubic_out(((now - self.since) / self.duration).clamp(0.0, 1.0) as f32)
    }

    /// The main shape and two drops as they are now, around the middle of the window.
    fn shapes(&self, now: f64) -> [Rect; 3] {
        let (progress, targets) = (self.progress(now), self.targets());
        std::array::from_fn(|i| self.from[i].lerp_towards(&targets[i], progress))
    }

    /// Where they end up in this step.
    fn targets(&self) -> [Rect; 3] {
        let around = |x: f32, y: f32, size: Vec2| Rect::from_center_size(pos2(x, y), size);
        let panel = |height: f32| {
            let size = vec2(340.0, height);
            let y = (size.y + GAP) / 2.0;
            let wide = size.x - DROP - GAP;
            [
                around(0.0, -(DROP + GAP) / 2.0, size),
                around(-(size.x - DROP) / 2.0, y, Vec2::splat(DROP)),
                around((size.x - wide) / 2.0, y, vec2(wide, DROP)),
            ]
        };
        match self.step {
            Step::Idle => {
                let hidden = Rect::from_center_size(Pos2::ZERO, Vec2::splat(DROP));
                [around(0.0, 0.0, vec2(150.0, DROP)), hidden, hidden]
            }
            Step::Setup => panel(240.0),
            Step::Running => {
                let size = vec2(200.0, 64.0);
                let x = (size.x + size.y) / 2.0 + GAP;
                let drop = Vec2::splat(size.y);
                [
                    around(0.0, 0.0, size),
                    around(-x, 0.0, drop),
                    around(x, 0.0, drop),
                ]
            }
            Step::Done => panel(94.0 + 38.0 * self.sessions.len().min(SHOWN) as f32),
        }
    }
}

/// What is on the glass.
impl Flow {
    fn main(&mut self, ui: &mut Ui, now: f64) {
        match self.step {
            Step::Idle => {
                let button = Button::new("New session").ghost();
                if ui.add(button.min_size(ui.max_rect().size())).clicked() {
                    self.go(Step::Setup, now);
                }
            }
            Step::Setup => padded(ui, |ui| self.setup(ui)),
            Step::Running => self.clock(ui, now),
            Step::Done => padded(ui, |ui| self.summary(ui)),
        }
    }

    fn drop(&mut self, ui: &mut Ui, first: bool, now: f64) {
        let size = ui.max_rect().size();
        let icon = |icon: &str, label: &str| Button::icon(icon, label).ghost().min_size(size);
        let next = |text: &str| Button::new(text).prominent().min_size(size);
        match (self.step, first) {
            (Step::Idle, _) => {}
            (Step::Setup, true) => {
                if ui.add(icon("✖", "Cancel")).clicked() {
                    self.go(Step::Idle, now);
                }
            }
            (Step::Setup, false) => {
                if ui.add(next("Start")).clicked() {
                    self.start(now);
                }
            }
            (Step::Running, true) => {
                let button = match self.resumed {
                    Some(_) => icon("⏸", "Pause"),
                    None => icon("▶", "Resume"),
                };
                if ui.add(button).clicked() {
                    self.pause_or_resume(now);
                }
            }
            (Step::Running, false) => {
                if ui.add(icon("⏹", "Finish")).clicked() {
                    self.finish(now);
                }
            }
            (Step::Done, true) => {
                if ui.add(icon("✖", "Close")).clicked() {
                    self.go(Step::Idle, now);
                }
            }
            (Step::Done, false) => {
                if ui.add(next("New session")).clicked() {
                    self.go(Step::Setup, now);
                }
            }
        }
    }

    fn setup(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        Label::new("Task").show(ui, |ui| {
            let input = Input::new(&mut self.task, "Task").hint("What will you work on?");
            ui.add(input.width(width))
        });
        ui.add_space(10.0);
        ui.vertical_centered(|ui| {
            Wheel::new(&mut self.minutes, "Minutes")
                .options([1, 5, 10, 15, 25, 40, 60], |m| format!("{m} min"))
                .width(width)
                .show(ui);
            ui.add_space(10.0);
            let tabs = Tabs::new(&mut self.wallpaper)
                .tab(Wallpaper::Dunes, "Dunes")
                .tab(Wallpaper::Valley, "Valley")
                .tab(Wallpaper::Lagoon, "Lagoon");
            tabs.show(ui);
        });
    }

    fn clock(&mut self, ui: &mut Ui, now: f64) {
        let colors = GlassTheme::colors(ui);
        let rect = ui.max_rect();
        let spent = self.spent(now);
        let left = (self.planned() - spent).ceil() as u64;
        let text = RichText::new(format!("{:02}:{:02}", left / 60, left % 60))
            .size(GlassTheme::get(ui.ctx()).text.large_title)
            .color(if self.resumed.is_some() {
                colors.text
            } else {
                colors.muted
            });
        ui.add_space(8.0);
        ui.label(text);

        let track =
            Rect::from_center_size(rect.center_bottom() - vec2(0.0, 12.0), vec2(120.0, 4.0));
        let mut done = track;
        done.set_width(lerp(0.0..=track.width(), (spent / self.planned()) as f32));
        ui.painter().rect_filled(track, 2.0, colors.track);
        ui.painter().rect_filled(done, 2.0, colors.accent);
    }

    fn summary(&mut self, ui: &mut Ui) {
        let theme = GlassTheme::get(ui.ctx());
        let total: f64 = self.sessions.iter().map(|session| session.seconds).sum();
        ui.label(
            RichText::new("Well done")
                .size(theme.text.headline)
                .strong(),
        );
        let muted = GlassTheme::colors(ui).muted;
        ui.label(RichText::new(format!("{} of focus so far", length(total))).color(muted));
        ui.add_space(10.0);
        List::new().show(ui, |list| {
            for session in self.sessions.iter().rev().take(SHOWN) {
                list.text(ListRow::new(&session.task).value(length(session.seconds)));
            }
        });
    }
}

fn padded(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    let builder = UiBuilder::new()
        .max_rect(ui.max_rect().shrink(20.0))
        .layout(Layout::top_down(Align::Min));
    ui.scope_builder(builder, content);
}

fn length(seconds: f64) -> String {
    let seconds = seconds.round() as u64;
    match seconds / 60 {
        0 => format!("{seconds} s"),
        minutes => format!("{minutes} min"),
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use eframe::egui::Theme;
    use egui_kittest::{Harness, SnapshotResults, kittest::Queryable};

    fn harness(theme: Theme) -> Harness<'static, Flow> {
        let harness = Harness::builder()
            .with_size([760.0, 560.0])
            .with_pixels_per_point(2.0)
            .with_step_dt(1.0 / 60.0)
            .with_theme(theme)
            .wgpu()
            .build_eframe(|cc| Flow::new(cc));
        // Off by default in tests.
        let animate = |style: &mut egui::Style| style.animation_time = 0.1;
        harness.ctx.all_styles_mut(animate);
        harness
    }

    fn click(harness: &mut Harness<'_, Flow>, label: &str) {
        harness.get_by_label(label).click();
        harness.run_steps(2);
        harness.remove_cursor();
        harness.run_steps(60);
    }

    /// Every step, and the glass on its way between two of them.
    #[test]
    fn steps() {
        let mut results = SnapshotResults::new();
        for (mode, theme) in [("light", Theme::Light), ("dark", Theme::Dark)] {
            let mut harness = harness(theme);
            harness.run_steps(4);
            results.add(harness.try_snapshot(format!("idle_{mode}")));
            click(&mut harness, "New session");
            harness.state_mut().task = "Write the report".into();
            harness.run_steps(2);
            results.add(harness.try_snapshot(format!("setup_{mode}")));
            harness.get_by_label("Start").click();
            harness.run_steps(2);
            harness.remove_cursor();
            harness.run_steps(5);
            results.add(harness.try_snapshot(format!("flowing_{mode}")));
            harness.run_steps(60);
            harness.state_mut().counted = 600.0;
            harness.run_steps(2);
            results.add(harness.try_snapshot(format!("running_{mode}")));
            harness.state_mut().sessions.push(Session {
                task: "Read the paper".into(),
                seconds: 1500.0,
            });
            click(&mut harness, "Finish");
            results.add(harness.try_snapshot(format!("done_{mode}")));
        }
        results.unwrap();
    }

    #[test]
    fn a_pause_stops_the_clock() {
        let mut harness = harness(Theme::Light);
        click(&mut harness, "New session");
        click(&mut harness, "Start");
        click(&mut harness, "Pause");
        let spent = harness.state().counted;
        assert!(spent > 0.0);
        harness.run_steps(120);
        click(&mut harness, "Resume");
        let running = harness.state().spent(harness.ctx.input(|i| i.time));
        assert!(running < spent + 1.5, "{running} after {spent}");
    }

    #[test]
    fn a_session_ends_by_itself_and_leads_to_the_next() {
        let mut harness = harness(Theme::Light);
        click(&mut harness, "New session");
        click(&mut harness, "Start");
        harness.state_mut().counted = 25.0 * 60.0;
        harness.run_steps(60);
        assert_eq!(harness.state().sessions.len(), 1);
        harness.get_by_label("Well done");
        click(&mut harness, "New session");
        click(&mut harness, "Cancel");
        assert!(harness.state().step == Step::Idle);
        assert_eq!(harness.state().sessions.len(), 1);
    }
}
