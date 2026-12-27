# 2. Glass by replaying shapes offscreen

- Status: accepted
- Date: 2026-12-26

## Context

Glass has to blur and bend whatever is behind it. egui paints everything in one render pass, and
a paint callback inside that pass can't read the pixels already painted.

Options:

- **A registered background image.** Simple and cheap, but the glass only ever shows that image,
  not the app's own content.
- **Running the page's UI twice**, once offscreen. Shows live content, but apps have to wrap their
  UI in a closure that is safe to run twice.
- **Replaying shapes.** An egui plugin sees the finished list of shapes, in paint order, before
  the frame is painted. Everything before a glass surface in that list is what lies beneath it.

## Decision

Replay shapes. The plugin draws the shapes beneath each glass surface into an offscreen texture
with a second egui renderer, builds smaller copies of it for the blur, and lets the glass shader
sample them during the normal pass. This replaces the original idea of starting with a background
image.

Glass on glass needs one capture per level. Shapes that don't overlap can be reordered safely, so
a list of cards with buttons on them needs two captures however long it is. There are at most four
levels; glass above that doesn't show the glass right under it.

The code uses the `wgpu` that `egui-wgpu` re-exports, so the two can't end up on different versions.

## Consequences

- Glass works over any content with no changes to the app beyond one `install` call.
- The UI beneath glass is painted twice, and fonts and images are in GPU memory twice. Nothing extra
  is drawn in frames without glass.
- Custom paint callbacks don't show through the glass, because the second renderer doesn't have their
  resources. A 3D view can be drawn into a texture instead.
- Textures registered directly with wgpu have to be given to the second renderer too, with
  `share_texture`. egui doesn't tell plugins about them.
- Only wgpu is supported. With glow, or with reduced transparency on, components use solid colours.
- It depends on egui's plugin hooks, which are newer and more likely to change than its widgets.
