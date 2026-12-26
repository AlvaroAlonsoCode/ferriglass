#![allow(dead_code)]

use std::cell::Cell;

use egui::{Color32, Rect, Theme, Ui, pos2, vec2};
use egui_kittest::{Harness, HarnessBuilder, wgpu::WgpuTestRenderer};

pub fn builder<S>(size: [f32; 2], theme: Theme) -> HarnessBuilder<S> {
    let render_state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        ferriglass::egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let for_glass = render_state.clone();
    HarnessBuilder::default()
        .with_size(size)
        .with_pixels_per_point(2.0)
        .with_theme(theme)
        .with_context_setup(move |ctx| {
            ferriglass::install_with(
                ctx,
                &for_glass,
                ferriglass::egui_wgpu::RendererOptions::PREDICTABLE,
            );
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

/// Snapshot in light and dark mode.
pub fn both_modes(name: &str, size: [f32; 2], ui: impl Fn(&mut Ui)) {
    let failed = Cell::new(Vec::new());
    for theme in [Theme::Light, Theme::Dark] {
        let mut harness: Harness<'_> = builder(size, theme).build_ui(|root| {
            busy_background(root);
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
