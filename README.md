<h1 align="center">
  <img src="docs/images/logo.png" alt="ferriglass" width="560">
</h1>

Liquid glass components for [egui](https://github.com/emilk/egui). The glass blurs and bends
whatever is really beneath it: text, images, other widgets, even other glass. The style follows
[Apple's guidelines](https://developer.apple.com/design/human-interface-guidelines/materials): glass
for controls and overlays, calmer surfaces for content, and text that stays readable on any background.

![The gallery in dark mode](examples/gallery/tests/snapshots/gallery_dark.png)

Try it with `cargo run --release -p gallery`, or see a whole app window with
`cargo run --release -p shell`.

## Setup

You need the wgpu renderer and the egui version set in [Cargo.toml](Cargo.toml), normally the latest.

```toml
ferriglass = { git = "https://github.com/AlvaroAlonsoCode/ferriglass" }
```

The main branch follows the latest egui, so add a `rev` to stay on a version that works for you.

Install the renderer once at startup, then use the components anywhere:

```rust
use ferriglass::components::{button::Button, card::Card};

// In the closure you pass to eframe::run_native:
if let Some(render_state) = &cc.wgpu_render_state {
    ferriglass::install(&cc.egui_ctx, render_state);
}

// In your UI:
Card::new().title("Weekend trip").show(ui, |ui| {
    if ui.add(Button::new("Book now").prominent()).clicked() {
        // ...
    }
});
```

If you turn on multisampling or a depth buffer, use `install_with` with the same settings.

## Components

**[See them all, with images and examples](docs/components.md).**

App shell, Avatar, Badge, Button, Card, Checkbox, Dialog, Dropdown menu, Input, Label, Popover, Select,
Separator, Sheet, Sidebar, Skeleton, Slider, Switch, Tabs, Textarea, Toolbar and Tooltip. Each has a
Cargo feature of the same name, all on by default. To build your own, start from `ferriglass::Glass`,
and use `Glass::is_under` to avoid putting glass on glass.

### Copy them into your app

As with shadcn/ui, you can own a component's code instead of depending on it:

```sh
cargo install --git https://github.com/AlvaroAlonsoCode/ferriglass ferriglass-cli
ferriglass list
ferriglass add button sidebar
```

The files go to `src/components`. Keep the core crate as a dependency, without its components:

```toml
ferriglass = { git = "https://github.com/AlvaroAlonsoCode/ferriglass", default-features = false }
```

## Theme

Colours, sizes and materials live in `GlassTheme`:

```rust
let mut theme = ferriglass::GlassTheme::default();
theme.dark.accent = egui::Color32::from_rgb(222, 90, 40);
theme.reduce_transparency = false; // true paints solid surfaces instead
theme.increase_contrast = false; // true also adds outlines and stronger colours
theme.apply(ctx);
```

## Limits

- With the glow renderer, components use solid colours.
- 3D views and textures registered directly with wgpu don't show through the glass.

## Development

`cargo test --workspace` runs everything. Screenshots are only compared on macOS; after a visual
change, regenerate them with `UPDATE_SNAPSHOTS=1 cargo test --workspace` and check the result. That
also redraws the image in the component overview.

If you use Claude Code, the [liquid-glass skill](.claude/skills/liquid-glass/SKILL.md) helps it build,
review and fix components by the same guidelines. Type `/liquid-glass`, or just describe the change.

Decisions are recorded in [docs/adr](docs/adr/README.md), and what comes next is in the
[refactor plan](docs/refactor-plan.md). egui updates [arrive on their
own](docs/adr/0004-automatic-updates.md).

## Licence

MIT
