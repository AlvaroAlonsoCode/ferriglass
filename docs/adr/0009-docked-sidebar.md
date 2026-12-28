# 9. The sidebar is docked by default

- Status: accepted
- Date: 2026-12-28

## Context

The [app shell](0006-page-beneath-the-panels.md) came from a sample for macOS 26, where a sidebar is a
rounded sheet of glass with a gap around it. macOS 27 went back to sidebars that fill the side of the
window from top to bottom, with only a line between them and the page.

Options:

- **Keep floating.** Nothing breaks, but every new app looks like last year's system.
- **Remove the floating one.** Less code, but only a little, and some apps may prefer it.
- **Dock by default, and keep floating as a choice.**

## Decision

- `SidebarVariant::Docked` is the default, and `Floating` stays.
- A docked sidebar uses the frosted `surface` material without a rim or a shadow, like the inspector.
  Refraction would only show as a distorted strip along the edges of the window.
- The page still runs beneath it, so pictures and shelves show through.

## Consequences

- Apps that never chose a variant look different, and their page starts 20 pt further to the left.
- The sidebar and the inspector match. Liquid glass is left for what does float: groups in the toolbar,
  menus and dialogs.
