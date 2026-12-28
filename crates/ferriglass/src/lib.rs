//! Liquid glass components for egui.
//!
//! Call [`install`] once at startup, then use the components like any other egui widget.
//! Each component sits behind a Cargo feature of the same name and only uses this crate's
//! public API, so its file can also be copied into an app and changed there.
//!
//! ```no_run
//! use ferriglass::components::{button::Button, card::Card};
//!
//! fn ui(ui: &mut egui::Ui) {
//!     Card::new().title("Hello").show(ui, |ui| {
//!         if ui.add(Button::new("Continue")).clicked() {
//!             println!("clicked");
//!         }
//!     });
//! }
//! ```

mod batch;
pub mod components;
mod flow;
mod glass;
pub mod parts;
mod render;
mod theme;

pub use egui;
pub use egui_wgpu;
pub use flow::{FlowShape, FlowUi, GlassFlow};
pub use glass::{Glass, GlassContainer, Ground};
pub use render::{install, install_with, is_installed, share_texture, unshare_texture};
pub use theme::{
    FrostedMaterials, GlassMaterials, GlassTheme, Material, Palette, Radii, TypeScale,
};
