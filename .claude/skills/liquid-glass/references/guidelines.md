# Guidelines

Condensed from Apple's Human Interface Guidelines and adapted to a desktop toolkit. Each rule has
the reason behind it, so you can judge the cases it doesn't mention.

Sources: the guidelines on [materials](https://developer.apple.com/design/human-interface-guidelines/materials),
[colour](https://developer.apple.com/design/human-interface-guidelines/color),
[accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility),
[sidebars](https://developer.apple.com/design/human-interface-guidelines/sidebars),
[toolbars](https://developer.apple.com/design/human-interface-guidelines/toolbars),
[split views](https://developer.apple.com/design/human-interface-guidelines/split-views) and
[scroll views](https://developer.apple.com/design/human-interface-guidelines/scroll-views);
[adopting Liquid Glass](https://developer.apple.com/documentation/technologyoverviews/adopting-liquid-glass);
and the [Landmarks](https://developer.apple.com/documentation/swiftui/landmarks-building-an-app-with-liquid-glass)
sample app, which puts them together. Last checked in December 2026.

## Checklist

### Layers

- Glass is only on controls, navigation and things that float. In content it competes with what it
  is meant to frame.
- Controls on a card, a pane or a plain page are flat. Only what floats over a picture or a scrolling page
  is glass. `Ground` says which one it is.
- No glass on glass. Two refracting layers blur each other and the edges turn muddy.
- Few glass elements at once. Each one asks for attention, and each layer costs an offscreen capture.
- A slider or switch knob is glass only while it's held, to show that it's being moved.

### Window

- The content fills the window; navigation lies over it. Something of the page has to show through
  the sidebar, or the glass has no reason to be there.
- A picture next to a panel goes on beneath it as a flipped, blurred copy. Its subject and its text
  stay in the part nothing covers, and the text isn't copied.
- A row that scrolls sideways runs beneath the panels up to the window edge. At rest its first item
  lines up with the title above it.
- Sidebars and inspectors are panes up to the window edges, with a thin line beside the content. Only
  macOS 26 had sidebars that float with a gap around them. Groups in the toolbar do float.
- Where content scrolls under a bar it is blurred and fades out. That is there to keep the bar
  readable, not as decoration: one per pane, and none while nothing is under the bar.
- The selection stays highlighted in every pane that leads to what is shown.
- Panels can be hidden, in more than one way: a button and a shortcut. The sidebar is open at first.
- Any window size works. In a narrow one the panels go over the page or close; they don't squeeze it.

### Legibility

- Text has a contrast of 4.5:1 or more over any background; icons, bold text and text from 18 pt,
  3:1. The background isn't yours to choose, so try black, white and saturated colours.
- `glass.control` and `glass.panel` adjust the brightness behind them. `glass.clear` doesn't: keep it for photos and
  video, with a dark layer of about 35% under it if the picture is bright.
- A bar's title isn't on glass, so it needs the scroll edge behind it when it is over a picture.
- White text on a picture needs the picture darkened behind it: 55% black is enough even for white.
- The larger the surface and the more text on it, the more opaque it should be.
- Text sits on a surface made for it, not straight on a busy page.

### Colour

- Glass has no colour of its own by default. Tint the background, not the label, and only for the main
  action: one prominent button per view, two at most.
- Labels on glass are monochrome. Sidebar icons use the accent; a fixed colour is for the rare one
  that has a meaning of its own.
- Panels, bars, sheets and popovers don't get a background of their own on top of the glass.
- A destructive action is red but never the default one, and has a Cancel next to it.
- Colour is never the only signal. Add a tick, a position, a shape or a word.

### Shape and size

- Corners are concentric: inner radius = outer radius - padding. Small controls are capsules,
  except text fields, which have small corners.
- Dialogs and sheets are rounder than cards, and a sheet keeps a gap to the window edge.
- Targets are 28 by 28 pt with a pointer (never under 20 by 20), and 44 by 44 for touch.
- Controls are small next to what holds them. On macOS a switch is 36 by 16 pt, a slider's knob 20 by
  16, a checkbox 16 and a button 28 high, a toolbar group is 36 high,
  and a row of settings 38.
- Options of the same kind have the same size. Emphasis comes from style, not from size.
- Segments have equal widths, at most five to seven of them, and text or icons but not both.

### Interaction

- Hovered, pressed, focused and disabled all look different. Without a pressed state a control feels
  broken.
- The default button is on the trailing side and Cancel on the leading side.
- Escape and a click outside close an overlay, unless that would lose what someone typed.
- A popover sits next to its trigger without covering it.
- A menu groups related items with separators, ticks the current choice, and gives icons to all the
  items of a group or to none.

### Accessibility

- Every control has a name and a role for screen readers, above all when it only shows an icon.
- Everything works from the keyboard, with a visible focus ring.
- `reduce_transparency` and `increase_contrast` still give a usable result.
- Animations stop when egui's `animation_time` is 0.

## By component

| Component | Watch for |
|---|---|
| Button | one prominent per view; flat on glass; pressed state |
| App shell | content beneath both panels; one scroll edge; usable at 600 pt wide |
| Toolbar | one glass group per kind of action, three at most; icons or text in a group, not both; a name for every icon; title on the leading side, short; the main action last and on its own |
| Tabs | flat thumb; equal widths; for closely related views, not app navigation |
| Sidebar | opaque enough for long lists; accent icons; flat selected row; content visible beneath; two levels at most, then a list of its own; nothing vital at the bottom |
| Inspector | frosted, not glass; doesn't dim or block the page; its button is last in the toolbar |
| Dialog, sheet | dimmed page; flat buttons, added with `Dialog::actions` so that Cancel comes first and the main one last; a way out that isn't the main action; scrolls when it is taller than the window |
| Settings, details | `List`: rows on one frosted surface, with the control at the end |
| Popover, menu, tooltip | `glass.panel`; close to the trigger; no second background inside; icons for common actions |
| Card | frosted, not glass; no rim or shadow; the controls on it are flat |
| Fields, checkbox | opaque enough to read; a faint edge at rest, 1.4:1 as on macOS and 3:1 with `increase_contrast`; a clear focus ring |
| Select | a button, not a field; `inline` in a row of a list |
| Badge, avatar | flat; readable without its colour |
| Glass shapes close together | one `GlassContainer`, so they merge instead of showing each other; same material for all |
| A control that turns into another, or lets one out | `GlassFlow`, with the same name for the shape that stays; `content` for what stays on it; the settled steps are what people read, so check those first |
| One value from an ordered series | `Wheel`; a select when people should see every option |
| A few related icon actions | `ExpandingButton`; a menu once they need words |

Not covered by ferriglass: a popup that shrinks back into its button when it closes, and merging shapes
of different tints. Say so if a design depends on it.
