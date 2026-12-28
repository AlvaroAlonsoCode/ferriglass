<h1 align="center">
  <img src="docs/images/logo.png" alt="ferriglass" width="560">
</h1>

Liquid glass components for [egui](https://github.com/emilk/egui). The glass works like a lens:
its rim refracts whatever is really beneath it (text, images, other widgets, even other glass), with a
slight colour fringe and light along the edge. Behind text it also blurs the page and evens out its
brightness. Shapes that come close flow into each other like drops.

The style follows [Apple's guidelines](https://developer.apple.com/design/human-interface-guidelines/materials):
glass for controls and overlays, calmer surfaces for content, and text that stays readable on any
background.

Try it with `cargo run --release -p gallery`. For a whole app window, with a page that runs beneath its
sidebar, toolbar and inspector, use `cargo run --release -p shell`. For glass
that flows from one step into the next, in a timer, a search field, a player and a photo picker, use
`cargo run --release -p flow`. This is the shell:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="examples/shell/tests/snapshots/shell_dark.png">
  <img alt="An app window with a picture that goes on beneath the sidebar and the inspector" src="examples/shell/tests/snapshots/shell_light.png">
</picture>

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

**[See them all, with examples](docs/components.md).**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/components_dark.png">
  <img alt="All the components, each over a colourful background" src="docs/images/components_light.png">
</picture>

App shell, Avatar, Badge, Button, Card, Checkbox, Dialog, Dropdown menu, Expanding button, Input,
Label, List, Number field, Popover, Search field, Select, Separator, Sheet, Sidebar, Skeleton, Slider,
Switch, Tabs, Textarea, Toolbar, Tooltip and Wheel. Each has a Cargo feature of the same name, all on
by default.

### Build your own

Use `parts::Plate` for the background of a control or a group. It [knows what it lies on](docs/components.md#glass-or-flat),
so it's glass over a picture and flat on a card. For a surface that is always glass, start from
`ferriglass::Glass` and one of the materials in the colours of the theme:

| Material | Effect | For |
|---|---|---|
| `glass.control` | Apple's regular glass: refracts, blurs a little and adjusts the brightness | buttons and bars |
| `glass.panel` | the same with a wider rim and more blur, for surfaces with more text | menus, dialogs, floating sidebars |
| `glass.clear` | Apple's clear glass: refracts, with hardly any blur | controls over photos and video |
| `material.surface` | frosted: blurs without refracting | sidebars, cards and other content |
| `material.edge` | the same, without an edge or a shadow | a page that scrolls under a bar |

With `GlassFlow`, glass [flows from one step into the next](docs/components.md#glass-that-flows). Give each
shape a name and a place, and it does the rest:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="examples/flow/tests/snapshots/player_dark.png">
  <img alt="Five moments of a small music player that grows into a panel with three buttons below" src="examples/flow/tests/snapshots/player_light.png">
</picture>

Shapes in a `GlassContainer` stay where you put them, and join when they come close:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="crates/ferriglass/tests/snapshots/merging_dark.png">
  <img alt="Pairs of glass discs, from apart to joined, and a button joined to a panel" src="crates/ferriglass/tests/snapshots/merging_light.png">
</picture>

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
theme.text.body = 15.0; // font sizes, used by every component
theme.radius.card = 20.0; // corners, by what they are for
theme.apply(ctx);
```

Controls are as small as those of macOS. `theme.control_height` makes buttons, fields, switches, sliders
and checkboxes bigger together: 28 is the default, and 44 suits touch screens.

## Limits

- With the glow renderer, components use solid colours.
- Textures registered directly with wgpu only show through the glass after a call to
  `ferriglass::share_texture`, and paint callbacks never do. For a 3D view, draw it into a texture.
- Up to four layers of glass refract each other. Any above that don't show the one right beneath them.
- The shapes in a `GlassFlow` or a `GlassContainer` share one material, so different tints don't merge.

## Development

`cargo test --workspace` runs everything. Screenshots are only compared on macOS; after a visual
change, regenerate them with `UPDATE_SNAPSHOTS=1 cargo test --workspace` and check the result. That
also redraws the images on this page and in the component overview.

If you use Claude Code, the [liquid-glass skill](.claude/skills/liquid-glass/SKILL.md) helps it build,
review and fix components by the same guidelines. Type `/liquid-glass`, or just describe the change.

Changes are in the [changelog](CHANGELOG.md) and decisions in [docs/adr](docs/adr/README.md). egui
updates [arrive on their own](docs/adr/0004-automatic-updates.md).

## Licence

MIT
