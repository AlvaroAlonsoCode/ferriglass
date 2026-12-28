# 8. Glass that merges is one surface with several shapes

- Status: accepted; matching shapes between frames changed by [12](0012-glass-flow.md)
- Date: 2026-12-27

## Context

In Apple's Liquid Glass, shapes that come close flow into each other, and a button can turn into its
menu. Separate surfaces can't do that: each knows only its own outline, and glass over glass shows
the other one through it.

## Decision

- `GlassContainer` takes up to 16 rounded rectangles and draws them in one go. The shader blends their
  distances, and the normals with them so that light and refraction follow the joined outline.
- Edges that face the same way aren't blended. Otherwise two shapes on top of each other, which is how
  every animation starts, would swell.
- The app or component moves the shapes. There are no ids to match between frames.
- A popup is in a layer of its own, so it can't merge with its button. It starts at the button's
  rectangle and grows instead, with `Glass::opening`.

## Consequences

- A container needs one capture of the background for all its shapes.
- Each pixel looks at every shape. On an Apple M4, eight shapes that cover a window of 2560×1600 pixels
  take about 1 ms more than eight separate surfaces.
- All shapes in a container share one material, so a tinted button can't merge with a clear one.
- Menus and popovers grow when they open but still close at once, because egui stops drawing them.
