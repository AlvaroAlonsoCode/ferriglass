# Changelog

## Unreleased

- Update egui from 0.38.0 to 0.38.1.
- First version: glass renderer, ten components, the `ferriglass` command, a gallery and automatic
  egui updates.
- Add a component overview with images, and make the input's hint easier to read.
- Add the most used shadcn/ui components that were missing: sidebar, badge, label, select, textarea,
  skeleton, separator, dropdown menu, avatar, checkbox and sheet.
- Follow Apple's Liquid Glass guidelines:
  - Only controls and overlays are glass. Cards are frosted; fields, checkboxes, badges and avatars
    are flat.
  - Controls on a glass surface are flat instead of glass on glass.
  - Text on glass keeps a contrast of at least 4.5:1, whatever is behind it.
  - Sidebar icons use the accent colour, and dialogs and sheets have rounder corners.
  - All animations follow egui's `animation_time`, so setting it to 0 turns them off.
  - Add `GlassTheme::increase_contrast`, the `surface`, `fill`, `field` and `accent_text` colours, and
    `Glass::is_under`.
  - Breaking: `BadgeVariant::Glass` is now `BadgeVariant::Neutral`, and `Material` has a `luma` range.
- Add an app shell, after Apple's Landmarks sample: a page that fills the window beneath a floating
  sidebar, a toolbar and an inspector, each with its own material. `cargo run -p shell` shows it.
  - Pictures go on beneath the panels as a blurred reflection, and shelves scroll beneath them.
  - The page blurs where it scrolls under the toolbar.
- Add `Toolbar::row`, with a title and separate groups, and `Button::icon`.
- Add `Glass::mirror` and `Glass::fade`, which the app shell is built from.
- Fix the sidebar: clicks on an empty part no longer reach what is beneath it, and long lists no longer
  fade to grey at the ends.
- With reduced transparency, surfaces are fully opaque.
- Breaking: `Palette` has two new fields, `page` and `edge`.
- Fix what the refactor plan lists as broken:
  - Long menus and tall dialogs and sheets scroll instead of running out of the window.
  - Every control looks different when hovered and when pressed.
  - Tabs are a single stop for the Tab key, and the arrow keys change the selection.
  - Checkbox labels wrap.
  - Empty fields, checkboxes and switches have an edge with a contrast of at least 3:1.
  - Add `dismissible(false)` to dialogs and sheets, which ignores clicks outside.
  - Breaking: `Palette` has a new `outline` colour.
- Share what components have in common:
  - Add `GlassTheme::text`, a type scale that every component follows. Buttons, tabs and fields used
    egui's text styles before, so their text is slightly larger.
  - Add `ferriglass::parts` with the focus ring, the field, the knob and the modal panel.
  - Breaking: `GlassTheme::radius` is now a set of radii: `modal`, `panel`, `card`, `menu`, `field` and
    `small`.
  - Breaking: in `Palette`, `regular`, `thick` and `clear` are now `glass.control`, `glass.panel` and
    `glass.clear`, and `surface` and `edge` are `material.surface` and `material.edge`.
- Come closer to Apple's own components:
  - Add `list`, grouped rows for settings, and `search_field`.
  - `Dialog::actions` adds buttons in a fixed order that stay in view. Enter picks the main one.
  - Menu items can have an icon, show a shortcut, and be disabled. See `MenuItem`.
  - The sidebar can be resized, icons can have their own colour, and in a narrow `AppShell` it closes on
    its own.
  - `ToolbarRow::actions` moves the buttons that don't fit into a menu, and `main_action` is for the one
    in the accent colour.
  - Add `Button::min_size` and `ModalPanel::footer`.
  - Breaking: `MenuUi::item` takes a `MenuItem` or a string, and `ModalPanel` has a lifetime.
  - Copying `dialog` or `toolbar` into an app now brings `button` along.
- Glass that merges:
  - Add `GlassContainer`, whose shapes flow into each other when they come close.
  - Add `expanding_button`, a round button whose actions flow out of it.
  - Dropdown menus, selects and popovers grow out of their trigger. `Glass::opening` and
    `parts::opening` do the same for other popups.
- Fix glass that lost the panel beneath it when a text without visible letters was on the page.
- Add `share_texture` and `unshare_texture`, so that textures the app registers with wgpu, such as a 3D
  view or a video, show through the glass.
- Add `number_field`, for a number that people type or drag.
- Sidebar items can have a second line with `SidebarItem::help`, and long names end in "…" instead of
  being cut off.
- Add `wheel`, which picks one value from a series by scrolling, dragging or with the arrow keys.
- Make controls as small as those of macOS, because they looked too big for their rows and cards:
  - Buttons and fields are 28 pt high instead of 36, switches 36 by 16 instead of 58 by 30, a slider's
    knob 20 by 16 instead of 34 by 22, and checkboxes 16 instead of 22.
  - They all follow `GlassTheme::control_height`. Set it to 36 for buttons as big as before, or to 44 for
    touch.
  - Rows of a `list` are 38 pt high instead of 44. Cards and lists have corners of 16 instead of 24, and
    a `textarea` 12 instead of 18.
  - Lines between rows and groups are fainter, except with increased contrast.
  - Breaking: `control_height` is 28 by default, `radius.small` 5, `radius.card` 16 and `radius.field` 12.
    `Palette` has a new `separator` colour.
- Fix `Toolbar::row` running past its edge by a few points when its title is cut short.
- Dock the sidebar, as macOS 27 does: it fills the side of the window, with a thin line beside the page
  instead of a gap, a rim and a shadow.
  - Breaking: `SidebarVariant::Docked` is the default. For the sidebar of before, use
    `.variant(SidebarVariant::Floating)`.
  - In an `AppShell`, the toolbar keeps 10 pt from a sidebar on either side. On the right it was 20.
- Show the examples and the images in the documentation over pictures in the style of a desktop
  wallpaper, with a light and a dark version, instead of flat shapes.
- Make content as flat and as quiet as on macOS:
  - Cards and lists have no shadow or rim, and corners of 12 instead of 16. The title of a list is bigger.
  - Buttons, tabs, selects and wheels on a card, a list or an inspector are flat instead of glass.
  - A `select` looks like a button instead of a text field. Add `Select::inline` for rows of a list.
  - Text fields have small corners instead of being capsules, and `radius.field` is 6 instead of 12.
  - The edges of empty fields, checkboxes and switches are much fainter, and a slider has none. Set
    `increase_contrast` for strong ones.
  - Breaking: `Glass::is_under` is also true on frosted surfaces, such as a card.
- Fix a `list` in a horizontal layout, which put its title beside the rows.
- Add the `flow` example, a focus timer whose glass flows from each step into the next.
- Decide in one place whether a control is glass or flat:
  - `Ground` says what a `Ui` lies on: open ground such as a picture, a plain page or a surface. The nearest
    one counts, so controls on a picture within a card can be glass again with `Ground::Open.scope`.
  - `parts::Plate` paints the background of a control or a group to match, and `GlassContainer::control` does
    it for shapes that merge. Both are there for your own components too.
  - A `toolbar` on a card, a dialog or a page is flat instead of glass on glass.
  - Breaking: controls on the page of an `AppShell` are flat. Wrap them in `Ground::Open.scope` where the page
    shows a picture. The overlay of a `hero` is already open.
  - Breaking: `parts::capsule` and `parts::group` are gone. Use `Plate::control` and `Plate::group`, or copy
    the components that use them again.
- Add `GlassFlow`, which moves glass from one step into the next. Give each shape a name and a place; it does
  the stretching, clipping and fading, and lets shapes flow out of each other and back in.
  - The `flow` example has four small apps to copy from: a timer, a search field, a player and a photo picker.
  - The documentation has a section about it, "Glass that flows".
- Shapes in a `GlassContainer` that touch look like one when they are flat or solid too. Before, flat ones
  were darker where they overlapped, and solid ones showed their outlines through each other.
- `ExpandingButton` no longer leaves an extra gap before the next widget.
