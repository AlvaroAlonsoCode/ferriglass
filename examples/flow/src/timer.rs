//! A focus timer: the panel where you set it up shrinks into the clock, and opens again as a summary.

use backdrop::Wallpaper;
use eframe::egui::{Align2, Pos2, Rect, RichText, Ui, Vec2, lerp, vec2};
use ferriglass::{
    GlassFlow, GlassTheme,
    components::{
        button::Button,
        input::Input,
        label::Label,
        list::{List, ListRow},
        tabs::Tabs,
        wheel::Wheel,
    },
};

use crate::{GAP, fill, padded};

/// Height of the buttons that break off the panel.
const DROP: f32 = 44.0;
/// Sessions in the summary.
const SHOWN: usize = 3;

#[derive(Clone, Copy, Debug, Hash, PartialEq)]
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

pub struct Timer {
    step: Step,
    wallpaper: Wallpaper,
    task: String,
    minutes: u32,
    /// Seconds before the last pause, and when the clock went on after it.
    counted: f64,
    resumed: Option<f64>,
    sessions: Vec<Session>,
}

impl Default for Timer {
    fn default() -> Self {
        Self {
            step: Step::Idle,
            wallpaper: Wallpaper::Valley,
            task: String::new(),
            minutes: 25,
            counted: 0.0,
            resumed: None,
            sessions: Vec::new(),
        }
    }
}

/// The steps, and the glass that flows through them.
impl Timer {
    pub fn ui(&mut self, ui: &mut Ui) {
        let now = ui.input(|i| i.time);
        if self.step == Step::Running && self.spent(now) >= self.planned() {
            self.finish(now);
        }
        if self.resumed.is_some() {
            let tick = std::time::Duration::from_millis(100);
            ui.ctx().request_repaint_after(tick);
        }
        let window = ui.max_rect();
        let dark = ui.visuals().dark_mode;
        self.wallpaper.paint(ui.painter(), window, dark, 0.0);

        let center = window.center();
        // A click changes the step, but the rest of this frame still belongs to the old one.
        let step = self.step;
        GlassFlow::new("timer", step)
            .material(GlassTheme::colors(ui).glass.panel)
            .show(ui, |flow| match step {
                Step::Idle => {
                    let rect = Rect::from_center_size(center, vec2(150.0, DROP));
                    let new = flow.shape("main", rect);
                    if new.show(|ui| fill(ui, Button::new("New session").ghost())) {
                        self.step = Step::Setup;
                    }
                }
                Step::Setup => {
                    let [panel, left, right] = panel(center, 240.0);
                    let main = flow.shape("main", panel);
                    main.show(|ui| padded(ui, 20.0, |ui| self.setup(ui)));
                    let cancel = Button::icon("✖", "Cancel").ghost();
                    if flow.shape("left", left).show(|ui| fill(ui, cancel)) {
                        self.step = Step::Idle;
                    }
                    let start = Button::new("Start").prominent();
                    if flow.shape("right", right).show(|ui| fill(ui, start)) {
                        self.counted = 0.0;
                        self.resumed = Some(now);
                        self.step = Step::Running;
                    }
                }
                Step::Running => {
                    let size = vec2(200.0, 64.0);
                    let round = |x: f32| {
                        let x = x * ((size.x + size.y) / 2.0 + GAP);
                        Rect::from_center_size(center + vec2(x, 0.0), Vec2::splat(size.y))
                    };
                    let main = flow.shape("main", Rect::from_center_size(center, size));
                    main.show(|ui| self.clock(ui, now));
                    let pause = match self.resumed {
                        Some(_) => Button::icon("⏸", "Pause"),
                        None => Button::icon("▶", "Resume"),
                    };
                    let left = flow.shape("left", round(-1.0));
                    if left.show(|ui| fill(ui, pause.ghost())) {
                        self.pause_or_resume(now);
                    }
                    let finish = Button::icon("⏹", "Finish").ghost();
                    if flow.shape("right", round(1.0)).show(|ui| fill(ui, finish)) {
                        self.finish(now);
                    }
                }
                Step::Done => {
                    let rows = self.sessions.len().min(SHOWN) as f32;
                    let [panel, left, right] = panel(center, 94.0 + 38.0 * rows);
                    let main = flow.shape("main", panel);
                    main.show(|ui| padded(ui, 20.0, |ui| self.summary(ui)));
                    let close = Button::icon("✖", "Close").ghost();
                    if flow.shape("left", left).show(|ui| fill(ui, close)) {
                        self.step = Step::Idle;
                    }
                    let new = Button::new("New session").prominent();
                    if flow.shape("right", right).show(|ui| fill(ui, new)) {
                        self.step = Step::Setup;
                    }
                }
            });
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
        self.step = Step::Done;
    }

    fn planned(&self) -> f64 {
        f64::from(self.minutes) * 60.0
    }

    fn spent(&self, now: f64) -> f64 {
        let running = self.resumed.map_or(0.0, |since| now - since);
        (self.counted + running).min(self.planned())
    }
}

/// A panel with a round button and a wide one beneath it.
fn panel(center: Pos2, height: f32) -> [Rect; 3] {
    let all = Rect::from_center_size(center, vec2(340.0, height + GAP + DROP));
    let round = Align2::LEFT_BOTTOM.align_size_within_rect(Vec2::splat(DROP), all);
    let wide = Rect::from_min_max(round.right_top() + vec2(GAP, 0.0), all.max);
    [all.with_max_y(all.top() + height), round, wide]
}

/// What is on the glass.
impl Timer {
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
    use crate::tests::{Only, click, harness, strip};
    use eframe::egui::Theme;
    use egui_kittest::{Harness, SnapshotResults, kittest::Queryable};

    fn timer(theme: Theme) -> Harness<'static, Only<Timer>> {
        harness([760.0, 560.0], theme, Timer::ui, Timer::default())
    }

    #[test]
    fn steps() {
        let mut results = SnapshotResults::new();
        for (mode, theme) in [("light", Theme::Light), ("dark", Theme::Dark)] {
            let mut harness = timer(theme);
            harness.run_steps(4);
            results.add(harness.try_snapshot(format!("idle_{mode}")));
            click(&mut harness, "New session");
            harness.state_mut().task = "Write the report".into();
            harness.run_steps(2);
            results.add(harness.try_snapshot(format!("setup_{mode}")));
            click(&mut harness, "Start");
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
    fn flows() {
        let state = || Timer {
            step: Step::Setup,
            task: "Write the report".into(),
            ..Default::default()
        };
        strip("timer", [400.0, 340.0], Timer::ui, state, "Start");
    }

    #[test]
    fn a_pause_stops_the_clock() {
        let mut harness = timer(Theme::Light);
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
        let mut harness = timer(Theme::Light);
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
