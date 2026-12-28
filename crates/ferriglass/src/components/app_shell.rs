use egui::{
    AreaState, AsIdSalt, Color32, Id, IdSalt, InnerResponse, LayerId, Mesh, Rangef, Rect, RichText,
    Role, ScrollArea, Sense, Shape, Stroke, Ui, UiBuilder, pos2, vec2,
};

use super::sidebar::{Sidebar, SidebarUi};
use super::toolbar::{Toolbar, ToolbarRow};
use crate::{Glass, GlassTheme, Ground, Material};

/// Around the toolbar.
const GAP: f32 = 10.0;
/// In a window too narrow for this, the sidebar and the inspector go over the page.
const MIN_PAGE: f32 = 320.0;

/// The frame of an app: a page that fills the window, with a sidebar, a toolbar and an inspector
/// over it. Add those first and the page last, as with egui's panels.
///
/// Each part has its own material. The toolbar groups are liquid glass that floats; the sidebar and
/// the inspector are frosted panes at the edges of the window; the page is plain, and blurs where it
/// scrolls under the toolbar.
#[must_use = "call show"]
pub struct AppShell {
    id: Id,
    inspector_width: f32,
}

impl Default for AppShell {
    fn default() -> Self {
        Self {
            id: Id::unique("ferriglass app shell"),
            inspector_width: 280.0,
        }
    }
}

impl AppShell {
    pub fn new() -> Self {
        Self::default()
    }

    /// Needed when there is more than one shell.
    pub fn id(mut self, id: Id) -> Self {
        self.id = id;
        self
    }

    pub fn inspector_width(mut self, width: f32) -> Self {
        self.inspector_width = width;
        self
    }

    /// Fills the space that is left in `ui`, usually the whole window.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut ShellUi<'_>) -> R) -> R {
        let window = ui.available_rect_before_wrap();
        let colors = GlassTheme::colors(ui);
        ui.painter().rect_filled(window, 0.0, colors.page);
        let builder = UiBuilder::new().max_rect(window);
        ui.scope_builder(builder, |ui| {
            ui.set_min_size(window.size());
            ui.visuals_mut().override_text_color = Some(colors.text);
            content(&mut ShellUi {
                ui,
                id: self.id,
                inspector_width: self.inspector_width,
                window,
                safe: window,
                bar: window.x_range().shrink(GAP),
                titled: false,
            })
        })
        .inner
    }
}

/// Adds the parts of an [`AppShell`].
pub struct ShellUi<'u> {
    pub ui: &'u mut Ui,
    id: Id,
    inspector_width: f32,
    window: Rect,
    safe: Rect,
    /// Room for the toolbar. It never goes under the sidebar, not even in a narrow window.
    bar: Rangef,
    titled: bool,
}

impl ShellUi<'_> {
    /// The part of the window for content that has to stay visible.
    pub fn safe_area(&self) -> Rect {
        self.safe
    }

    /// App navigation, over the page. It closes on its own in a narrow window.
    pub fn sidebar<R>(
        &mut self,
        sidebar: Sidebar<'_>,
        content: impl FnOnce(&mut SidebarUi<'_>) -> R,
    ) -> Option<InnerResponse<R>> {
        let sidebar = sidebar.min_page_width(MIN_PAGE);
        let gap = GAP - sidebar.margin();
        let result = self.layer("sidebar", self.safe, |ui| {
            let result = sidebar.show(ui, content);
            let rect = result.as_ref().map(|r| r.response.rect);
            (rect.unwrap_or(Rect::ZERO), result)
        });
        if let Some(result) = &result {
            self.cover(result.response.rect, gap);
        }
        result
    }

    /// Details of what is selected, at the trailing edge. `name` is what screen readers announce.
    /// Call it also while closed, so it can slide; it returns `None` once it's gone.
    pub fn inspector<R>(
        &mut self,
        open: bool,
        name: &str,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        let id = self.id.with("inspector");
        let shown = self.ui.ctx().animate_bool_responsive(id, open);
        if shown <= 0.0 {
            return None;
        }
        let left = self.window.right() - self.inspector_width * shown;
        let size = vec2(self.inspector_width, self.window.height());
        let rect = Rect::from_min_size(pos2(left, self.window.top()), size);
        let result = self.layer("inspector", rect, |ui| {
            // Clicks must not reach the page beneath.
            ui.interact(rect, id.with("background"), Sense::CLICK | Sense::DRAG);
            let colors = GlassTheme::colors(ui);
            let material = Material {
                highlight: 0.0,
                shadow: 0.0,
                ..colors.material.surface
            };
            Glass::new(material).radius(0.0).paint(ui.painter(), rect);
            let line = Stroke::new(1.0, colors.separator);
            ui.painter().vline(rect.left() + 0.5, rect.y_range(), line);

            let padding = GlassTheme::get(ui.ctx()).padding;
            let mut builder = UiBuilder::new()
                .max_rect(rect.shrink(padding))
                .ui_stack_info(Glass::stack_info())
                .accessibility_label(name);
            builder.accessibility_role = Some(Role::Complementary);
            let result = ui.scope_builder(builder, |ui| {
                // egui would fade to the colour of a plain panel.
                ui.spacing_mut().scroll.fade.strength = 0.0;
                ScrollArea::vertical()
                    .id_salt("inspector")
                    .auto_shrink(false)
                    .show(ui, content)
                    .inner
            });
            (rect, result.inner)
        });
        self.cover(rect.intersect(self.window), GAP);
        Some(result)
    }

    /// Groups of controls along the top of the page. See [`Toolbar::row`].
    pub fn toolbar<R>(&mut self, content: impl FnOnce(&mut ToolbarRow<'_>) -> R) -> R {
        let height = GlassTheme::get(self.ui.ctx()).control_height + 8.0;
        let top = self.window.top() + GAP;
        let left = self.bar.min.max(self.window.left() + GAP);
        let right = self.bar.max.max(left);
        let rect = Rect::from_x_y_ranges(left..=right, top..=top + height);
        let (titled, result) = self.layer("toolbar", rect, |ui| {
            let row = Toolbar::row(ui, |row| {
                let result = content(row);
                (row.has_title(), result)
            });
            (rect, row.inner)
        });
        self.titled = titled;
        self.safe.min.y = rect.bottom() + GAP;
        result
    }

    /// The page, which scrolls beneath everything else. Each `id_salt` keeps its own position.
    pub fn page<R>(
        &mut self,
        id_salt: impl AsIdSalt,
        content: impl FnOnce(&mut PageUi<'_>) -> R,
    ) -> R {
        let padding = GlassTheme::get(self.ui.ctx()).padding;
        let (window, safe) = (self.window, self.safe);
        // The page goes on beneath the inspector, but its scroll bar has to stay beside it.
        let bars = self.ui.spacing().scroll;
        let scroll = &mut self.ui.spacing_mut().scroll;
        scroll.floating = true;
        scroll.fade.strength = 0.0;
        scroll.bar_outer_margin += window.right() - safe.right();
        let output = ScrollArea::vertical()
            .id_salt((self.id, IdSalt::new(id_salt)))
            .auto_shrink(false)
            .scroll_bar_rect(safe)
            .show(self.ui, |ui| {
                ui.spacing_mut().scroll = bars;
                Ground::Page.scope(ui, |ui| {
                    let mut page = PageUi {
                        ui,
                        window,
                        safe,
                        padding,
                        empty: true,
                        behind_bar: false,
                    };
                    let result = content(&mut page);
                    page.ui.add_space(padding);
                    (page.behind_bar, result)
                })
            });
        let (behind_bar, result) = output.inner.inner;
        self.ui.spacing_mut().scroll = bars;

        // Groups of controls bring their own glass. A title doesn't, so it needs this over a
        // picture at the top of the page, too.
        let needed = output.state.clamped_offset().y > 0.5 || (behind_bar && self.titled);
        let id = self.id.with("edge");
        let shown = self.ui.ctx().animate_bool(id, needed);
        if safe.top() > window.top() && shown > 0.0 {
            const FADE: f32 = 40.0;
            let bar = window.with_max_y(safe.top() + FADE / 2.0);
            let mut painter = self.ui.painter().clone();
            painter.multiply_opacity(shown);
            Glass::new(GlassTheme::colors(self.ui).material.edge)
                .radius(0.0)
                .fade(FADE)
                .paint(&painter, bar);
        }
        result
    }

    /// The whole window, for a map or an editor that does its own scrolling. `content` also gets
    /// the part that nothing covers; keep what matters inside it.
    pub fn canvas<R>(&mut self, content: impl FnOnce(&mut Ui, Rect) -> R) -> R {
        content(self.ui, self.safe)
    }

    fn cover(&mut self, rect: Rect, gap: f32) {
        let (mut safe, mut bar) = (self.safe, self.bar);
        if rect.center().x < self.window.center().x {
            safe.min.x = rect.right();
            bar.min = rect.right() + gap;
        } else {
            safe.max.x = rect.left();
            bar.max = rect.left() - gap;
        }
        self.bar = bar;
        if safe.width() >= MIN_PAGE {
            self.safe = safe;
        }
    }

    /// Run `content` over the page, but under windows and popups. It returns the space it covers,
    /// where the page doesn't get the pointer.
    fn layer<R>(
        &mut self,
        name: &str,
        rect: Rect,
        content: impl FnOnce(&mut Ui) -> (Rect, R),
    ) -> R {
        let page = self.ui.layer_id();
        let layer = LayerId::new(page.order, self.id.with((name, "layer")));
        let builder = UiBuilder::new()
            .id_salt((self.id, name))
            .layer_id(layer)
            .max_rect(rect);
        let (covered, result) = content(&mut self.ui.new_child(builder));
        let state = AreaState {
            pivot_pos: Some(covered.min),
            size: Some(covered.size()),
            ..Default::default()
        };
        self.ui.memory_mut(|m| {
            m.areas_mut().set_state(layer, state);
            m.areas_mut().set_sublayer(page, layer);
        });
        result
    }
}

/// Adds content to a page of an [`AppShell`], from top to bottom.
pub struct PageUi<'u> {
    pub ui: &'u mut Ui,
    window: Rect,
    safe: Rect,
    padding: f32,
    empty: bool,
    behind_bar: bool,
}

impl PageUi<'_> {
    /// Ordinary content, which stays clear of the sidebar and the inspector.
    pub fn section<R>(&mut self, content: impl FnOnce(&mut Ui) -> R) -> R {
        self.begin();
        let columns = self.safe.x_range().shrink(self.padding);
        let top = self.ui.cursor().top();
        let rect = Rect::from_x_y_ranges(
            columns.min..=columns.max.max(columns.min),
            top..=self.ui.max_rect().bottom().max(top),
        );
        self.ui
            .scope_builder(UiBuilder::new().max_rect(rect), content)
            .inner
    }

    /// A large picture from edge to edge. At the top of the page it also goes behind the toolbar.
    ///
    /// `picture` paints it into a rectangle that nothing covers. Beneath the sidebar and the
    /// inspector it goes on as a blurred reflection, so they never hide a part that matters.
    /// `overlay` goes at the bottom, in white on a darkened part of the picture, and isn't
    /// reflected.
    pub fn hero<R>(
        &mut self,
        height: f32,
        picture: impl FnOnce(&Ui, Rect),
        overlay: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        if self.empty {
            self.empty = false;
            self.behind_bar = true;
        }
        let top = self.ui.cursor().top();
        let size = vec2(self.window.width(), height);
        let row = Rect::from_min_size(pos2(self.window.left(), top), size);
        self.ui.allocate_rect(row, Sense::hover());
        let rect = Rect::from_x_y_ranges(self.safe.x_range(), row.y_range());

        let mut child = self.ui.new_child(UiBuilder::new().max_rect(rect));
        child.shrink_clip_rect(rect);
        picture(&child, rect);
        // The height is only known once it has been laid out, so this is from the last pass.
        let id = child.scope_id().with("overlay");
        let before = child.data(|d| d.get_temp::<f32>(id)).unwrap_or_default();
        let inner = rect.shrink(self.padding);
        let inner = inner.with_min_y(inner.bottom() - before);
        child.painter().add(shade(rect, inner.top()));
        let reflection = Material {
            luma: [0.0, 1.0],
            saturation: 1.0,
            tint: Color32::TRANSPARENT,
            fallback: Color32::TRANSPARENT,
            ..GlassTheme::colors(self.ui).material.edge
        };
        for (side, edge) in [
            (row.with_max_x(rect.left()), rect.left()),
            (row.with_min_x(rect.right()), rect.right()),
        ] {
            Glass::new(reflection)
                .radius(0.0)
                .mirror(edge)
                .paint(self.ui.painter(), side);
        }

        let builder = UiBuilder::new()
            .max_rect(inner)
            .ui_stack_info(Ground::Open.stack_info());
        let result = child.scope_builder(builder, |ui| {
            let visuals = ui.visuals_mut();
            visuals.override_text_color = Some(Color32::WHITE);
            // Strong text takes its colour from here instead.
            visuals.widgets.active.fg_stroke.color = Color32::WHITE;
            overlay(ui)
        });
        let after = result.response.rect.height();
        if (after - before).abs() > 0.5 {
            child.data_mut(|d| d.insert_temp(id, after));
            child.ctx().request_discard("hero overlay changed size");
        }
        result.inner
    }

    /// A titled row that scrolls sideways, beneath the sidebar and the inspector. It starts in line
    /// with the title.
    pub fn shelf<R>(&mut self, title: &str, content: impl FnOnce(&mut Ui) -> R) -> R {
        let left = self.safe.left() + self.padding - self.window.left();
        let right = self.window.right() - self.safe.right() + self.padding;
        let size = GlassTheme::get(self.ui.ctx()).text.title;
        self.section(|ui| ui.label(RichText::new(title).size(size).strong()));
        ScrollArea::horizontal()
            .id_salt(title)
            .auto_shrink([false, true])
            .scroll_bar_rect(self.safe)
            .show(self.ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.add_space(left);
                    let result = content(ui);
                    ui.allocate_space(vec2(right - ui.spacing().item_spacing.x, 0.0));
                    // Keeps the scroll bar off the captions.
                    ui.allocate_space(vec2(0.0, ui.min_rect().height() + 10.0));
                    result
                })
                .inner
            })
            .inner
    }

    fn begin(&mut self) {
        if self.empty {
            self.empty = false;
            let bar = self.safe.top() - self.window.top();
            self.ui.add_space(bar.max(self.padding));
        }
    }
}

/// Darkens the picture below `top`, just enough for white text on a white picture.
fn shade(rect: Rect, top: f32) -> Shape {
    let mut mesh = Mesh::default();
    let dark = Color32::from_black_alpha(140);
    let stops = [
        (top - 90.0, Color32::TRANSPARENT),
        (top, dark),
        (rect.bottom(), dark),
    ];
    for (i, (y, color)) in stops.into_iter().enumerate() {
        mesh.colored_vertex(pos2(rect.left(), y), color);
        mesh.colored_vertex(pos2(rect.right(), y), color);
        if i > 0 {
            let i = 2 * i as u32;
            mesh.add_triangle(i - 2, i - 1, i);
            mesh.add_triangle(i - 1, i, i + 1);
        }
    }
    Shape::mesh(mesh)
}
