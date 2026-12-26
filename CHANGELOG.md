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
