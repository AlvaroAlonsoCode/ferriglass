# Working in ferriglass

## Contents

1. Tokens
2. Patterns
3. egui traps
4. Adding a component
5. Changing a material
6. Code style

## 1. Tokens

`GlassTheme::colors(ui)` gives the palette for the current mode, already adjusted for increased
contrast. `GlassTheme::get(ctx)` gives sizes: `padding`, and

- `control_height`: a button's height, 28. Write the size of any other control as a share of it
  (`control_height / 28.0`), so that an app for touch can make them all bigger at once.
- `text`: `caption`, `body`, `headline`, `title`, `large_title`.
- `radius`: `modal`, `panel`, `card`, `menu`, `field`, `small`. For something inside a rounded panel,
  `Radii::inside(outer, gap)`. Small controls are capsules, half their height, except
  text fields, which use `field`.

Don't type a font size or a radius in a component; `tests/style.rs` fails if you do.

| Token | For |
|---|---|
| `text`, `muted` | labels; hints and secondary text |
| `accent`, `on_accent` | background of the main action or an active state; what is written on it |
| `accent_text` | accent-coloured icons and text directly on glass |
| `destructive`, `destructive_text` | red background; red text on glass |
| `fill` | flat buttons and selected or hovered rows on glass |
| `field` | behind what people type or pick |
| `track` | unfilled part of a slider or switch, placeholders |
| `separator` | faint lines between rows and groups |
| `outline` | edge of an empty field, checkbox or switch; 1.4:1 on the page and on a card, 3:1 with increased contrast |
| `scrim` | dims the page behind a modal |
| `page` | the window behind everything |
| `glass.control`, `glass.panel`, `glass.clear` | liquid glass |
| `material.surface`, `material.edge` | frosted, for content; blur without an edge or shadow, for a page under a bar |

`accent` as text on glass is too faint, mostly in dark mode; that is what `accent_text` is for.

## 2. Patterns

A panel. `show` also sets the text colour, and tells its content that it is on glass:

```rust
let theme = GlassTheme::get(ui.ctx());
let colors = GlassTheme::colors(ui);
Glass::new(colors.glass.panel)
    .radius(theme.radius.panel)
    .inner_margin(theme.padding)
    .show(ui, content)
```

The background of a control. `Plate` asks `Ground::of(ui)`, so it is glass over a picture and flat on a page
or a surface. Components can't choose themselves, and `tests/style.rs` checks it:

```rust
Plate::control(ui).response(&response).paint(ui.painter(), rect);
```

For the main action, add `.accent(colors.accent)`. For content that belongs together, `Plate::group(ui)`. For
shapes that merge, `GlassContainer::control(ui)`. For shapes that move between steps, use `GlassFlow`
instead of an animation of your own; "Glass that flows" in `docs/components.md` lists its mistakes to avoid.

Glass painted by hand with a `Ui` on top: give the builder `.ui_stack_info(Glass::stack_info())`, which is `Ground::Surface`, or
the controls inside won't know. `sidebar.rs` does this.

Buttons in a bar that may not fit: `ToolbarRow::actions`, which moves the last ones into a menu, and
`main_action` for the one that always stays.

An app window: `AppShell`, with `sidebar`, `inspector` and `toolbar` first and `page` last. Inside the
page, `hero`, `section` and `shelf` take care of what the panels cover; `safe_area` tells you where
that is for anything else.

The two effects it is built from work anywhere:

```rust
// Beside a picture: goes on as a blurred reflection of what is right of `x`.
Glass::new(material).radius(0.0).mirror(x).paint(ui.painter(), beside);
// Over the top of a page: blurs it, and lets go over the last 40 pt.
Glass::new(colors.material.edge).radius(0.0).fade(40.0).paint(ui.painter(), bar);
```

Something that floats over the page but under windows gets a layer of its own, as in `ShellUi::layer`.
In the page's own layer the wheel and clicks would go to the page beneath.

What several components draw is in `crate::parts`: `focus_ring`, `field` (the box, its edge and its
states), `states` (how much a control is hovered and pressed), `Plate` (the background of controls and groups), `knob`, and `ModalPanel` for anything over a dimmed page. Use them instead of a copy.

Animation: `ctx.animate_bool(id, on)`, or a multiple of `ui.style().animation_time`. A fixed number of
seconds keeps moving for people who turned animations off.

## 3. egui traps

- `override_text_color` from a surrounding panel wins over the colour given to a galley. Clear it
  while laying out text that needs its own colour, as `button.rs` does.
- `TextEdit` ignores a colour set on its hint; set `visuals.weak_text_color`. Its `.frame()` drops
  `.margin()`, so put the margin in the frame.
- A shadow is cut off by the clip rectangle of a panel. Clone the painter and call `set_clip_rect`;
  `with_clip_rect` only makes it smaller.
- An `Area` starts 600 pt wide. Set `default_width`.
- The bundled fonts have no emoji without the `monochrome_emoji_fonts` feature, and not all of them with
  it. A character that is missing panics in the snapshot tests, so run those after adding an icon.
- A press counts as a click for 0.8 seconds. A test that waits longer sees the control at rest.
- A background that senses only drags starts one at once, and the controls on it lose their hover and
  pressed states. Sense `CLICK | DRAG`.
- Glass shows what was painted before it in the same frame. Paint the background first.
- `RichText::strong` ignores `override_text_color`. Set `visuals.widgets.active.fg_stroke.color`, or
  give the text its colour.
- A `ScrollArea` paints a fade in the panel colour at its ends, which shows on glass. Set
  `spacing_mut().scroll.fade.strength` to 0.
- `ui.horizontal` centres each widget in the height so far, so taller ones step downwards. Use
  `horizontal_top` for a row of glass.
- A size that depends on what comes later is kept from the last pass in `ui.data`, followed by
  `request_discard` when it changes. See `flexible_space` in `toolbar.rs`.

## 4. Adding a component

The component is one file that uses only the public API: `use crate::{Glass, GlassTheme};`, and a
separate `use super::other::…;` line for each sibling. The command line tool copies that file into apps, so anything private
would break there.

Register `name` in all of these. Tests fail if one is missing, except for the last four, so check those yourself:

1. `crates/ferriglass/src/components/name.rs`
2. `crates/ferriglass/src/components/mod.rs`, behind `#[cfg(feature = "name")]`
3. `crates/ferriglass/Cargo.toml`: the `all` list, and `name = [..]` with the siblings it uses
4. `crates/ferriglass/registry.json`, with the same dependencies
5. `SOURCES` in `crates/cli/src/registry.rs`
6. `docs/components.md`: a `## Name` section with a line of description, a link and an example
7. `example` in `crates/ferriglass/tests/inventory.rs`, which draws the overview
8. `crates/ferriglass/tests/behaviour.rs`: a test of what it does
9. `crates/ferriglass/tests/snapshots.rs`: a picture of it in light and dark, with `both_modes`, or
   with `both_modes_over` a wallpaper if the documentation shows it
10. The list in `README.md`
11. `CHANGELOG.md`

`UPDATE_SNAPSHOTS=1 cargo test -p ferriglass --test inventory` redraws the overview with it, and
`--test snapshots` its own pictures. An update to a component goes through 6 to 11 again.

In `behaviour.rs`, use `common::builder` only when the test reads pixels, and then a small window and a
few frames: CI draws in software, and on Windows that is slow enough to time out.

The wallpapers are in `examples/backdrop`, which the examples share. Text that isn't on glass goes in a
`Card` over them.

The images are only compared on macOS. On Linux, install `mesa-vulkan-drivers` and change
`target_os = "macos"` to `"linux"` in a scratch copy to look at them; don't commit those. When CI fails
on macOS because of a change you meant, its `screenshots` artifact has the new images.

## 5. Changing a material

`Material` is in `theme.rs` and the shading in `glass.wgsl`. `Placed::uniform` in `render.rs` has to
send the fields in the order the shader declares them. `MAX_PARTS` and the array in the shader have to
match too.

`luma` is the range of brightness the background is squeezed into before the tint. It matters most for
legibility: raise the first number in light mode, or lower the second in dark mode, when text is
too faint.

After any change run `cargo test -p ferriglass --test contrast`. It measures text over eight
backdrops in both modes. Add new text and surface combinations there.

## 6. Code style

- Comments and docs are short and say why, or what isn't obvious. Skip them when the code is clear.
- Don't mention decision records or ticket numbers in code.
- Commits follow Conventional Commits, such as `feat(toast): add a toast component`, with `!` and a
  `BREAKING CHANGE:` footer when users have to change their code.
