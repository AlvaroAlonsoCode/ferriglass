//! A small player that grows into a panel. Its button moves along, and two more split off it.

use backdrop::Wallpaper;
use eframe::egui::{Align, Layout, Rect, RichText, Sense, Ui, Vec2, vec2};
use ferriglass::{
    GlassFlow, GlassTheme,
    components::{button::Button, slider::Slider},
};

use crate::{GAP, fill, padded};

const HEIGHT: f32 = 56.0;

struct Song {
    title: &'static str,
    artist: &'static str,
    seconds: f32,
    cover: Wallpaper,
}

const SONGS: [Song; 3] = [
    Song {
        title: "Sideways",
        artist: "The Crustaceans",
        seconds: 214.0,
        cover: Wallpaper::Dunes,
    },
    Song {
        title: "Low Tide",
        artist: "Ferris and the Shells",
        seconds: 187.0,
        cover: Wallpaper::Lagoon,
    },
    Song {
        title: "Borrowed Light",
        artist: "Lifetimes",
        seconds: 251.0,
        cover: Wallpaper::Valley,
    },
];

#[derive(Default)]
pub struct Player {
    open: bool,
    playing: bool,
    song: usize,
    /// How much of the song has played, from 0 to 1.
    position: f32,
    /// The slider is held.
    seeking: bool,
}

impl Player {
    pub fn ui(&mut self, ui: &mut Ui) {
        if self.playing && !self.seeking {
            self.position += ui.input(|i| i.stable_dt) / SONGS[self.song].seconds;
            if self.position >= 1.0 {
                self.skip(1);
            }
            ui.ctx().request_repaint();
        }
        let window = ui.max_rect();
        let dark = ui.visuals().dark_mode;
        Wallpaper::Dunes.paint(ui.painter(), window, dark, 1.4);

        let center = window.center();
        let open = self.open;
        GlassFlow::new("player", open)
            .material(GlassTheme::colors(ui).glass.panel)
            .show(ui, |flow| {
                let round = |x: f32, y: f32, size: f32| {
                    Rect::from_center_size(center + vec2(x, y), Vec2::splat(size))
                };
                let (panel, play) = if open {
                    let size = vec2(300.0, 156.0);
                    let panel = Rect::from_center_size(center - vec2(0.0, 40.0), size);
                    (panel, round(0.0, 38.0 + GAP + HEIGHT / 2.0, HEIGHT))
                } else {
                    let size = vec2(240.0, HEIGHT);
                    let aside = (HEIGHT + GAP) / 2.0;
                    let panel = Rect::from_center_size(center - vec2(aside, 0.0), size);
                    (panel, round((size.x + GAP) / 2.0, 0.0, HEIGHT))
                };
                flow.shape("player", panel).show(|ui| {
                    if open {
                        padded(ui, 18.0, |ui| self.details(ui));
                    } else {
                        self.seeking = false;
                        padded(ui, 10.0, |ui| self.summary(ui));
                    }
                });

                let button = if self.playing {
                    Button::icon("⏸", "Pause")
                } else {
                    Button::icon("▶", "Play")
                };
                let shape = flow.shape("play", play).content("play");
                if shape.show(|ui| fill(ui, button.ghost())) {
                    self.playing = !self.playing;
                }
                if open {
                    let away = (HEIGHT + 44.0) / 2.0 + GAP;
                    let skips = [(-1, "⏮", "Previous"), (1, "⏭", "Next")];
                    for (by, icon, label) in skips {
                        let rect = Rect::from_center_size(
                            play.center() + vec2(by as f32 * away, 0.0),
                            Vec2::splat(44.0),
                        );
                        let shape = flow.shape(label, rect).from("play");
                        if shape.show(|ui| fill(ui, Button::icon(icon, label).ghost())) {
                            self.skip(by);
                        }
                    }
                }
            });
    }

    fn skip(&mut self, by: isize) {
        let songs = SONGS.len() as isize;
        self.song = (self.song as isize + by).rem_euclid(songs) as usize;
        self.position = 0.0;
    }

    fn summary(&mut self, ui: &mut Ui) {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            cover(ui, 36.0, SONGS[self.song].cover);
            let color = GlassTheme::colors(ui).text;
            ui.label(RichText::new(SONGS[self.song].title).color(color));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(Button::icon("⏶", "Show details").ghost()).clicked() {
                    self.open = true;
                }
            });
        });
    }

    fn details(&mut self, ui: &mut Ui) {
        let song = &SONGS[self.song];
        let colors = GlassTheme::colors(ui);
        let theme = GlassTheme::get(ui.ctx());
        ui.horizontal_top(|ui| {
            cover(ui, 64.0, song.cover);
            ui.vertical(|ui| {
                ui.add_space(10.0);
                let title = RichText::new(song.title).size(theme.text.headline);
                ui.label(title.strong());
                ui.label(RichText::new(song.artist).color(colors.muted));
            });
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                if ui.add(Button::icon("⏷", "Hide details").ghost()).clicked() {
                    self.open = false;
                }
            });
        });
        ui.add_space(6.0);
        let width = ui.available_width();
        let slider = Slider::new(&mut self.position, 0.0..=1.0, "Position").width(width);
        self.seeking = ui.add(slider).is_pointer_button_down_on();
        let played = self.position * song.seconds;
        ui.horizontal(|ui| {
            let time = |seconds: f32| {
                let seconds = seconds as u32;
                let text = format!("{}:{:02}", seconds / 60, seconds % 60);
                RichText::new(text)
                    .size(theme.text.caption)
                    .color(colors.muted)
            };
            ui.label(time(played));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(time(song.seconds));
            });
        });
    }
}

fn cover(ui: &mut Ui, size: f32, picture: Wallpaper) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    picture.paint(ui.painter(), rect, false, 0.0);
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use crate::tests::{click, harness, strip};
    use eframe::egui::Theme;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn flows() {
        let state = || Player {
            position: 0.3,
            ..Default::default()
        };
        strip("player", [400.0, 340.0], Player::ui, state, "Show details");
    }

    #[test]
    fn a_song_leads_to_the_next() {
        let mut harness = harness([760.0, 560.0], Theme::Light, Player::ui, Player::default());
        click(&mut harness, "Play");
        assert!(harness.state().position > 0.0);
        harness.state_mut().position = 1.0;
        harness.run_steps(2);
        assert_eq!(harness.state().song, 1);
        click(&mut harness, "Show details");
        click(&mut harness, "Previous");
        click(&mut harness, "Previous");
        assert_eq!(harness.state().song, 2);
        click(&mut harness, "Hide details");
        assert!(!harness.state().open);
    }

    #[test]
    fn a_song_waits_while_you_hold_the_slider() {
        let state = Player {
            open: true,
            playing: true,
            ..Default::default()
        };
        let mut harness = harness([760.0, 560.0], Theme::Light, Player::ui, state);
        harness.run_steps(4);
        let end = harness.get_by_label("Position").rect().right_center();
        harness.drag_at(end - vec2(1.0, 0.0));
        harness.run_steps(20);
        assert_eq!(harness.state().song, 0);
        harness.drop_at(end - vec2(1.0, 0.0));
        harness.run_steps(3);
        assert_eq!(harness.state().song, 1);
    }
}
