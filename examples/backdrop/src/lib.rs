//! Backgrounds for the examples and the screenshots, in the style of a desktop wallpaper: a few large
//! folds of colour with soft light on their edges. Glass needs something like this behind it, and flat
//! shapes don't show how it treats a real picture.

use egui::{Color32, Mesh, Painter, Rect, Rgba, Shape, pos2, vec2};

/// Ready-made scenes, each with a light and a dark version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wallpaper {
    /// Warm folds under a blue sky.
    Dunes,
    /// Violet slopes in a pink haze.
    Valley,
    /// Green and blue water.
    Lagoon,
}

impl Wallpaper {
    pub const ALL: [Self; 3] = [Self::Dunes, Self::Valley, Self::Lagoon];

    pub fn scene(self, dark: bool) -> Scene<'static> {
        match (self, dark) {
            (Self::Dunes, false) => DUNES,
            (Self::Dunes, true) => DUNES_AT_NIGHT,
            (Self::Valley, false) => VALLEY,
            (Self::Valley, true) => VALLEY_AT_NIGHT,
            (Self::Lagoon, false) => LAGOON,
            (Self::Lagoon, true) => LAGOON_AT_NIGHT,
        }
    }

    /// `drift` moves the folds. Raise it slowly to animate them.
    pub fn paint(self, painter: &Painter, rect: Rect, dark: bool, drift: f32) {
        let mut scene = self.scene(dark);
        scene.seed += drift;
        scene.paint(painter, rect);
    }
}

/// One fold, from its edge down to the bottom of the picture.
#[derive(Clone, Copy, Debug)]
pub struct Fold {
    /// Where the edge starts and ends, from 0 at the top to 1 at the bottom.
    pub edge: [f32; 2],
    /// How far the edge swings around that line.
    pub swing: f32,
    /// Colours along the edge, from left to right.
    pub lit: [Color32; 2],
    /// What they fade into further down.
    pub deep: Color32,
}

/// A sky with folds in front of it, the furthest one first.
#[derive(Clone, Copy, Debug)]
pub struct Scene<'a> {
    pub sky: [Color32; 2],
    /// Where the light comes from, and its colour.
    pub light: ([f32; 2], Color32),
    pub folds: &'a [Fold],
    /// How jagged the edges are: 0 for dunes, 1 for mountains.
    pub rough: f32,
    /// Any number. The same folds look different with another one.
    pub seed: f32,
}

impl Scene<'_> {
    pub fn paint(&self, painter: &Painter, rect: Rect) {
        let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
        painter.add(self.sky(rect));
        painter.add(self.glow(rect));
        for (i, fold) in self.folds.iter().enumerate() {
            painter.add(self.fold(rect, fold, self.seed + i as f32 * 1.9));
        }
    }

    fn sky(&self, rect: Rect) -> Shape {
        const STEPS: u32 = 16;
        let mut mesh = Mesh::default();
        for i in 0..=STEPS {
            let v = i as f32 / STEPS as f32;
            let color = mix(self.sky[0], self.sky[1], v);
            mesh.colored_vertex(rect.lerp_inside(vec2(0.0, v)), color);
            mesh.colored_vertex(rect.lerp_inside(vec2(1.0, v)), color);
            if i > 0 {
                let i = 2 * i;
                mesh.add_triangle(i - 2, i - 1, i);
                mesh.add_triangle(i - 1, i, i + 1);
            }
        }
        Shape::mesh(mesh)
    }

    fn glow(&self, rect: Rect) -> Shape {
        const STEPS: u32 = 64;
        let ([x, y], color) = self.light;
        let center = rect.lerp_inside(vec2(x, y));
        let radius = rect.width().max(rect.height()) * 0.55;
        let mut mesh = Mesh::default();
        mesh.colored_vertex(center, color);
        // Falls off quickly at first, like light in haze.
        let rings = [(0.12, 0.55), (0.3, 0.22), (0.6, 0.06), (1.0, 0.0)];
        for (ring, (distance, strength)) in rings.into_iter().enumerate() {
            let start = 1 + ring as u32 * STEPS;
            for i in 0..STEPS {
                let angle = i as f32 / STEPS as f32 * std::f32::consts::TAU;
                let at = center + egui::Vec2::angled(angle) * radius * distance;
                mesh.colored_vertex(at, color.gamma_multiply(strength));
                let next = (i + 1) % STEPS;
                if ring == 0 {
                    mesh.add_triangle(0, start + i, start + next);
                } else {
                    let inner = start - STEPS;
                    mesh.add_triangle(inner + i, inner + next, start + i);
                    mesh.add_triangle(inner + next, start + i, start + next);
                }
            }
        }
        Shape::mesh(mesh)
    }

    fn fold(&self, rect: Rect, fold: &Fold, phase: f32) -> Shape {
        const COLUMNS: u32 = 128;
        // Close together at the edge, where the light changes fastest.
        const DEPTHS: [f32; 8] = [0.0, 0.03, 0.08, 0.16, 0.28, 0.45, 0.7, 1.0];
        let rows = DEPTHS.len() as u32 + 1;
        let mut mesh = Mesh::default();
        for i in 0..=COLUMNS {
            let x = i as f32 / COLUMNS as f32;
            let edge = egui::lerp(fold.edge[0]..=fold.edge[1], x);
            let y = edge + fold.swing * self.wave(x, phase);
            let top = rect.lerp_inside(vec2(x, y));
            let lit = mix(fold.lit[0], fold.lit[1], x);
            // Meshes aren't smoothed, so the edge fades out over a point.
            mesh.colored_vertex(top - vec2(0.0, 1.0), Color32::TRANSPARENT);
            for depth in DEPTHS {
                let at = pos2(top.x, top.y + depth * rect.height());
                mesh.colored_vertex(at, mix(lit, fold.deep, 1.0 - (1.0 - depth).powi(3)));
            }
            if i > 0 {
                for row in 0..rows - 1 {
                    let (right, left) = (i * rows + row, (i - 1) * rows + row);
                    mesh.add_triangle(left, right, left + 1);
                    mesh.add_triangle(right, left + 1, right + 1);
                }
            }
        }
        Shape::mesh(mesh)
    }

    /// Between about -1 and 1.
    fn wave(&self, x: f32, phase: f32) -> f32 {
        let smooth = (x * 3.6 + phase).sin() * 0.8 + (x * 6.1 + phase * 2.3).sin() * 0.2;
        let rough = (x * 13.0 + phase * 1.7).sin() * 0.3
            + (x * 29.0 + phase * 3.1).sin() * 0.13
            + (x * 61.0 + phase * 0.7).sin() * 0.05;
        smooth + rough * self.rough
    }
}

/// In linear light, so that the middle of two bright colours isn't muddy.
fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    egui::lerp(Rgba::from(a)..=Rgba::from(b), t).into()
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

const fn fold(edge: [f32; 2], swing: f32, lit: [Color32; 2], deep: Color32) -> Fold {
    Fold {
        edge,
        swing,
        lit,
        deep,
    }
}

const DUNES: Scene<'static> = Scene {
    sky: [rgb(124, 196, 244), rgb(211, 236, 250)],
    light: ([0.72, 0.18], rgb(255, 243, 214)),
    folds: &[
        fold(
            [0.34, 0.30],
            0.07,
            [rgb(159, 212, 246), rgb(95, 168, 236)],
            rgb(63, 134, 220),
        ),
        fold(
            [0.30, 0.62],
            0.09,
            [rgb(255, 196, 107), rgb(255, 154, 90)],
            rgb(242, 89, 63),
        ),
        fold(
            [0.62, 0.42],
            0.10,
            [rgb(255, 138, 92), rgb(255, 180, 94)],
            rgb(232, 56, 92),
        ),
        fold(
            [0.66, 0.86],
            0.08,
            [rgb(240, 82, 122), rgb(255, 125, 85)],
            rgb(138, 47, 156),
        ),
        fold(
            [1.02, 0.74],
            0.07,
            [rgb(122, 79, 208), rgb(79, 125, 240)],
            rgb(42, 63, 176),
        ),
    ],
    rough: 0.0,
    seed: 0.6,
};

const DUNES_AT_NIGHT: Scene<'static> = Scene {
    sky: [rgb(11, 18, 48), rgb(31, 42, 92)],
    light: ([0.72, 0.18], rgb(91, 111, 196)),
    folds: &[
        fold(
            [0.34, 0.30],
            0.07,
            [rgb(43, 74, 148), rgb(31, 63, 140)],
            rgb(20, 36, 92),
        ),
        fold(
            [0.30, 0.62],
            0.09,
            [rgb(217, 113, 58), rgb(184, 68, 60)],
            rgb(92, 24, 56),
        ),
        fold(
            [0.62, 0.42],
            0.10,
            [rgb(184, 56, 63), rgb(217, 104, 60)],
            rgb(74, 18, 64),
        ),
        fold(
            [0.66, 0.86],
            0.08,
            [rgb(143, 42, 94), rgb(176, 64, 63)],
            rgb(44, 16, 72),
        ),
        fold(
            [1.02, 0.74],
            0.07,
            [rgb(70, 48, 154), rgb(47, 76, 172)],
            rgb(18, 26, 80),
        ),
    ],
    rough: 0.0,
    seed: 0.6,
};

const VALLEY: Scene<'static> = Scene {
    sky: [rgb(207, 216, 247), rgb(248, 220, 234)],
    light: ([0.45, 0.25], rgb(255, 246, 242)),
    folds: &[
        fold(
            [0.30, 0.40],
            0.06,
            [rgb(230, 196, 238), rgb(247, 192, 214)],
            rgb(215, 154, 224),
        ),
        fold(
            [0.26, 0.70],
            0.06,
            [rgb(215, 154, 240), rgb(243, 162, 204)],
            rgb(165, 99, 224),
        ),
        fold(
            [0.78, 0.40],
            0.07,
            [rgb(181, 122, 240), rgb(229, 138, 208)],
            rgb(122, 69, 214),
        ),
        fold(
            [0.62, 0.92],
            0.05,
            [rgb(140, 98, 240), rgb(125, 92, 240)],
            rgb(74, 53, 192),
        ),
        fold(
            [1.00, 0.78],
            0.05,
            [rgb(90, 72, 220), rgb(106, 85, 238)],
            rgb(47, 42, 150),
        ),
    ],
    rough: 0.0,
    seed: 2.4,
};

const VALLEY_AT_NIGHT: Scene<'static> = Scene {
    sky: [rgb(21, 18, 46), rgb(59, 33, 80)],
    light: ([0.45, 0.25], rgb(164, 92, 152)),
    folds: &[
        fold(
            [0.30, 0.40],
            0.06,
            [rgb(86, 51, 110), rgb(116, 54, 95)],
            rgb(56, 33, 92),
        ),
        fold(
            [0.26, 0.70],
            0.06,
            [rgb(106, 58, 146), rgb(140, 63, 120)],
            rgb(51, 29, 102),
        ),
        fold(
            [0.78, 0.40],
            0.07,
            [rgb(91, 51, 152), rgb(138, 61, 134)],
            rgb(40, 26, 92),
        ),
        fold(
            [0.62, 0.92],
            0.05,
            [rgb(69, 48, 156), rgb(74, 48, 160)],
            rgb(28, 22, 76),
        ),
        fold(
            [1.00, 0.78],
            0.05,
            [rgb(47, 40, 136), rgb(58, 47, 152)],
            rgb(17, 15, 54),
        ),
    ],
    rough: 0.0,
    seed: 2.4,
};

const LAGOON: Scene<'static> = Scene {
    sky: [rgb(191, 233, 245), rgb(233, 247, 234)],
    light: ([0.25, 0.20], rgb(255, 251, 226)),
    folds: &[
        fold(
            [0.36, 0.28],
            0.06,
            [rgb(165, 227, 224), rgb(131, 211, 234)],
            rgb(79, 180, 220),
        ),
        fold(
            [0.48, 0.38],
            0.09,
            [rgb(111, 216, 180), rgb(76, 199, 214)],
            rgb(31, 149, 196),
        ),
        fold(
            [0.42, 0.74],
            0.08,
            [rgb(166, 224, 106), rgb(69, 199, 154)],
            rgb(21, 154, 140),
        ),
        fold(
            [0.86, 0.58],
            0.07,
            [rgb(53, 185, 142), rgb(46, 166, 220)],
            rgb(20, 103, 184),
        ),
        fold(
            [0.84, 1.00],
            0.05,
            [rgb(35, 137, 216), rgb(47, 111, 224)],
            rgb(23, 63, 156),
        ),
    ],
    rough: 0.0,
    seed: 4.1,
};

const LAGOON_AT_NIGHT: Scene<'static> = Scene {
    sky: [rgb(7, 24, 42), rgb(18, 56, 74)],
    light: ([0.25, 0.20], rgb(74, 166, 160)),
    folds: &[
        fold(
            [0.36, 0.28],
            0.06,
            [rgb(28, 90, 106), rgb(26, 80, 120)],
            rgb(14, 48, 80),
        ),
        fold(
            [0.48, 0.38],
            0.09,
            [rgb(31, 122, 104), rgb(26, 106, 132)],
            rgb(11, 53, 88),
        ),
        fold(
            [0.42, 0.74],
            0.08,
            [rgb(76, 138, 52), rgb(28, 122, 96)],
            rgb(10, 64, 72),
        ),
        fold(
            [0.86, 0.58],
            0.07,
            [rgb(22, 104, 88), rgb(26, 92, 144)],
            rgb(8, 44, 84),
        ),
        fold(
            [0.84, 1.00],
            0.05,
            [rgb(23, 79, 140), rgb(31, 67, 148)],
            rgb(10, 28, 72),
        ),
    ],
    rough: 0.0,
    seed: 4.1,
};
