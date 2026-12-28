# 6. The page runs beneath the panels

- Status: accepted. The sidebar no longer floats by default, see [record 9](0009-docked-sidebar.md)
- Date: 2026-12-27

## Context

Until now a sidebar was laid out like any egui panel: it took its width, and the page started next to
it. Apps had to paint a background themselves, or the glass had nothing behind it. Apple's
[Landmarks](https://developer.apple.com/documentation/swiftui/landmarks-building-an-app-with-liquid-glass)
sample shows what liquid glass is for: the content fills the window, pictures go on beneath the
sidebar and the inspector, rows scroll beneath them, and each group in the toolbar is its own piece of
glass.

Options:

- **Leave it to apps.** The parts exist, but the order, the insets, the layers and the pointer all have
  to be right, and each app would get them wrong in its own way.
- **Change `Sidebar` to float.** It would break every app that uses it as a panel.
- **A component for the whole window** that uses the sidebar and the toolbar as they are.

## Decision

- `AppShell` is the frame of an app. It lays out the sidebar, inspector and toolbar first, so the page
  knows what they cover, and paints them in layers over the page. `Sidebar` still works as a panel.
- Each part has its own material: `thick` for the floating sidebar, `regular` for the toolbar groups,
  `surface` for the inspector, the new `page` colour for the window, and the new `edge` for the blur
  under the toolbar.
- Pictures continue as a reflection made in the shader, so it works for anything egui paints and not
  only for images. Glass that mirrors reads outside its own rectangle, which the batching has to know.
- A window too narrow for both a panel and 320 pt of page lets the panel cover the page.

## Consequences

- A window with the right layers takes a few lines, and the page's background comes with it.
- More of the page is under glass, so the example window needs three or four captures a frame.
  Four is the limit, so a menu over the toolbar may not show the glass right under it.
- The page has to come last, like egui's `CentralPanel`. Nothing checks that it does.
- `Palette` has two more fields, which breaks code that builds one from scratch.
- Of the two effects that the [last record](0005-where-glass-goes.md) left out, only merging shapes is
  still missing.
