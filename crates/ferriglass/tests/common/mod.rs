#![allow(dead_code)]

use std::{
    cell::Cell,
    sync::{Arc, OnceLock},
};

use backdrop::Wallpaper;
use egui::{Color32, Rect, Theme, Ui, mutex::RwLock, pos2, vec2};
use egui_kittest::{Harness, HarnessBuilder, wgpu::WgpuTestRenderer};
use ferriglass::egui_wgpu::{RenderState, Renderer, RendererOptions};

/// Tests run in parallel, and software drivers can crash when many devices come and go at once.
/// So they all share one, each with a renderer of its own.
pub fn render_state() -> RenderState {
    static SHARED: OnceLock<RenderState> = OnceLock::new();
    let shared = SHARED.get_or_init(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            RendererOptions::PREDICTABLE,
        )
    });
    let renderer = Renderer::new(
        &shared.device,
        shared.target_format,
        RendererOptions::PREDICTABLE,
    );
    RenderState {
        renderer: Arc::new(RwLock::new(renderer)),
        ..shared.clone()
    }
}

pub fn builder<S>(size: [f32; 2], theme: Theme) -> HarnessBuilder<S> {
    builder_with(render_state(), size, theme)
}

pub fn builder_with<S>(
    render_state: RenderState,
    size: [f32; 2],
    theme: Theme,
) -> HarnessBuilder<S> {
    let for_glass = render_state.clone();
    HarnessBuilder::default()
        .with_size(size)
        .with_pixels_per_point(2.0)
        .with_theme(theme)
        .with_context_setup(move |ctx| {
            ferriglass::install_with(ctx, &for_glass, RendererOptions::PREDICTABLE);
        })
        .renderer(WgpuTestRenderer::from_render_state(render_state))
}

/// Coloured stripes with text, so blur and refraction are easy to see.
pub fn busy_background(ui: &Ui) {
    let area = ui.ctx().content_rect();
    let dark = ui.visuals().dark_mode;
    let painter = ui.painter();
    painter.rect_filled(area, 0.0, Color32::from_gray(if dark { 18 } else { 236 }));
    let colors = [
        Color32::from_rgb(255, 94, 87),
        Color32::from_rgb(255, 189, 46),
        Color32::from_rgb(40, 200, 120),
        Color32::from_rgb(64, 120, 255),
        Color32::from_rgb(176, 82, 222),
    ];
    let mut x = area.left() - 20.0;
    let mut i = 0;
    while x < area.right() {
        let bar = Rect::from_min_size(pos2(x, area.top()), vec2(26.0, area.height()));
        painter.rect_filled(bar, 0.0, colors[i % colors.len()]);
        x += 52.0;
        i += 1;
    }
}

/// Snapshot in light and dark mode, over the stripes.
pub fn both_modes(name: &str, size: [f32; 2], ui: impl Fn(&mut Ui)) {
    snapshot(name, size, busy_background, ui);
}

/// The same over a picture, for the images in the documentation.
pub fn both_modes_over(wallpaper: Wallpaper, name: &str, size: [f32; 2], ui: impl Fn(&mut Ui)) {
    let picture = |ui: &Ui| {
        let dark = ui.visuals().dark_mode;
        wallpaper.paint(ui.painter(), ui.ctx().content_rect(), dark, 0.0);
    };
    snapshot(name, size, picture, ui);
}

fn snapshot(name: &str, size: [f32; 2], background: impl Fn(&Ui), ui: impl Fn(&mut Ui)) {
    let failed = Cell::new(Vec::new());
    for theme in [Theme::Light, Theme::Dark] {
        let mut harness: Harness<'_> = builder(size, theme).build_ui(|root| {
            background(root);
            egui::Frame::NONE
                .inner_margin(20.0)
                .show(root, |root| ui(root));
        });
        harness.run_steps(4);
        let mode = if theme == Theme::Dark {
            "dark"
        } else {
            "light"
        };
        if let Err(error) = harness.try_snapshot(format!("{name}_{mode}")) {
            let mut all = failed.take();
            all.push(error.to_string());
            failed.set(all);
        }
    }
    let failed = failed.take();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
