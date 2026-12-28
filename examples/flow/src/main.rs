//! Glass that flows from one step of a task into the next. Each example is a file of its own.

mod player;
mod search;
mod selection;
mod timer;

use eframe::egui::{self, Align, Layout, Ui, UiBuilder};
use ferriglass::components::{button::Button, tabs::Tabs};

/// Between shapes that broke apart.
const GAP: f32 = 12.0;

#[derive(Clone, Copy, PartialEq)]
enum Example {
    Timer,
    Search,
    Player,
    Selection,
}

struct App {
    example: Example,
    timer: timer::Timer,
    search: search::Search,
    player: player::Player,
    selection: selection::Selection,
}

impl Default for App {
    fn default() -> Self {
        Self {
            example: Example::Timer,
            timer: Default::default(),
            search: Default::default(),
            player: Default::default(),
            selection: Default::default(),
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([760.0, 560.0])
            .with_min_inner_size([440.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ferriglass flow",
        options,
        Box::new(|cc| {
            if let Some(render_state) = &cc.wgpu_render_state {
                ferriglass::install(&cc.egui_ctx, render_state);
            }
            Ok(Box::new(App::default()))
        }),
    )
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

impl App {
    fn show(&mut self, ui: &mut Ui) {
        match self.example {
            Example::Timer => self.timer.ui(ui),
            Example::Search => self.search.ui(ui),
            Example::Player => self.player.ui(ui),
            Example::Selection => self.selection.ui(ui),
        }
        // Over the example, which fills the window.
        let top = UiBuilder::new()
            .max_rect(ui.max_rect().shrink(16.0))
            .layout(Layout::top_down(Align::Center));
        ui.scope_builder(top, |ui| {
            Tabs::new(&mut self.example)
                .tab(Example::Timer, "Timer")
                .tab(Example::Search, "Search")
                .tab(Example::Player, "Player")
                .tab(Example::Selection, "Selection")
                .show(ui);
        });
    }
}

/// A button that covers the glass, also while that still grows. Returns whether it was clicked.
fn fill(ui: &mut Ui, button: Button) -> bool {
    let glass = ui.max_rect().intersect(ui.clip_rect());
    ui.put(glass, button.min_size(glass.size())).clicked()
}

fn padded(ui: &mut Ui, padding: f32, content: impl FnOnce(&mut Ui)) {
    let builder = UiBuilder::new()
        .max_rect(ui.max_rect().shrink(padding))
        .layout(Layout::top_down(Align::Min));
    ui.scope_builder(builder, content);
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::App;
    use eframe::egui::{self, Theme, Ui};
    use egui_kittest::{Harness, SnapshotResults, kittest::Queryable, try_image_snapshot};
    use image::{GenericImage, RgbaImage};

    /// One example without the tabs, as an app so that it gets its own renderer.
    pub struct Only<T> {
        ui: fn(&mut T, &mut Ui),
        state: T,
    }

    impl<T> eframe::App for Only<T> {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            (self.ui)(&mut self.state, ui);
        }
    }

    impl<T> std::ops::Deref for Only<T> {
        type Target = T;

        fn deref(&self) -> &T {
            &self.state
        }
    }

    impl<T> std::ops::DerefMut for Only<T> {
        fn deref_mut(&mut self) -> &mut T {
            &mut self.state
        }
    }

    pub fn harness<T: 'static>(
        size: [f32; 2],
        theme: Theme,
        ui: fn(&mut T, &mut Ui),
        state: T,
    ) -> Harness<'static, Only<T>> {
        harness_at(2.0, size, theme, ui, state)
    }

    fn harness_at<T: 'static>(
        scale: f32,
        size: [f32; 2],
        theme: Theme,
        ui: fn(&mut T, &mut Ui),
        state: T,
    ) -> Harness<'static, Only<T>> {
        let harness = Harness::builder()
            .with_size(size)
            .with_pixels_per_point(scale)
            .with_step_dt(1.0 / 60.0)
            .with_theme(theme)
            .wgpu()
            .build_eframe(|cc| {
                let render_state = cc.wgpu_render_state.as_ref().unwrap();
                ferriglass::install(&cc.egui_ctx, render_state);
                Only { ui, state }
            });
        // Off by default in tests.
        let animate = |style: &mut egui::Style| style.animation_time = 0.1;
        harness.ctx.all_styles_mut(animate);
        harness
    }

    pub fn click<T>(harness: &mut Harness<'_, T>, label: &str) {
        harness.get_by_label(label).click();
        harness.run_steps(2);
        harness.remove_cursor();
        harness.run_steps(60);
    }

    #[test]
    fn tabs_lead_to_every_example() {
        let mut results = SnapshotResults::new();
        for (mode, theme) in [("light", Theme::Light), ("dark", Theme::Dark)] {
            let mut harness = harness([760.0, 560.0], theme, App::show, App::default());
            harness.run_steps(4);
            for (tab, shows) in [
                ("Search", "Search"),
                ("Player", "Play"),
                ("Selection", "Pick some photos"),
            ] {
                click(&mut harness, tab);
                assert!(harness.query_all_by_label(shows).next().is_some(), "{tab}");
            }
            click(&mut harness, "Photo 6");
            results.add(harness.try_snapshot(format!("tabs_{mode}")));
            click(&mut harness, "Timer");
            harness.get_by_label("New session");
        }
        results.unwrap();
    }

    /// Five moments of the move that follows a click on `label`, side by side in one picture.
    pub fn strip<T: 'static>(
        name: &str,
        size: [f32; 2],
        ui: fn(&mut T, &mut Ui),
        state: fn() -> T,
        label: &str,
    ) {
        const SPACE: u32 = 12;
        let mut results = SnapshotResults::new();
        for (mode, theme) in [("light", Theme::Light), ("dark", Theme::Dark)] {
            let mut harness = harness_at(1.0, size, theme, ui, state());
            harness.run_steps(4);
            let mut frames = vec![harness.render().unwrap()];
            harness.get_by_label(label).click();
            harness.run_steps(2);
            harness.remove_cursor();
            for steps in [2, 3, 5, 40] {
                harness.run_steps(steps);
                frames.push(harness.render().unwrap());
            }
            let (width, height) = frames[0].dimensions();
            let mut strip = RgbaImage::new(5 * (width + SPACE) - SPACE, height);
            for (i, frame) in frames.iter().enumerate() {
                let left = i as u32 * (width + SPACE);
                strip.copy_from(frame, left, 0).unwrap();
            }
            results.add(try_image_snapshot(&strip, format!("{name}_{mode}")));
        }
        results.unwrap();
    }
}
