# Guidelines

Condensed from Apple's Human Interface Guidelines and adapted to a desktop toolkit. Each rule has
the reason behind it, so you can judge the cases it doesn't mention.

Sources: [materials](https://developer.apple.com/design/human-interface-guidelines/materials),
[colour](https://developer.apple.com/design/human-interface-guidelines/color),
[accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility) and
[adopting Liquid Glass](https://developer.apple.com/documentation/TechnologyOverviews/adopting-liquid-glass).

## Checklist

### Layers

- Glass is only on controls, navigation and things that float. In content it competes with what it
  is meant to frame.
- No glass on glass. Two refracting layers blur each other and the edges turn muddy.
- Few glass elements at once. Each one asks for attention, and each layer costs an offscreen capture.
- A slider or switch knob is glass only while it's held, to show that it's being moved.

### Legibility

- Text has a contrast of 4.5:1 or more over any background; icons, bold text and text from 18 pt,
  3:1. The background isn't yours to choose, so try black, white and saturated colours.
- `regular` and `thick` adjust the brightness behind them. `clear` doesn't: keep it for photos and
  video, with a dark layer of about 35% under it if the picture is bright.
- The larger the surface and the more text on it, the more opaque it should be.
- Text sits on a surface made for it, not straight on a busy page.

### Colour

- Glass has no colour of its own by default. Tint the background, not the label, and only for the main
  action: one prominent button per view, two at most.
- Labels on glass are monochrome. Sidebar icons use the accent.
- A destructive action is red but never the default one, and has a Cancel next to it.
- Colour is never the only signal. Add a tick, a position, a shape or a word.

### Shape and size

- Corners are concentric: inner radius = outer radius - padding. Small controls are capsules.
- Dialogs and sheets are rounder than cards, and a sheet keeps a gap to the window edge.
- Targets are at least 28 by 28 pt with a pointer, 44 by 44 for touch.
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
| Toolbar | related actions grouped; no tinted background; ghost buttons inside |
| Tabs | flat thumb; equal widths; for closely related views, not app navigation |
| Sidebar | opaque enough for long lists; accent icons; flat selected row; content visible beneath |
| Dialog, sheet | dimmed page; flat buttons; a way out that isn't the main action |
| Popover, menu, tooltip | thick glass; close to the trigger; no second background inside |
| Card | frosted, not glass; may hold glass buttons |
| Fields, checkbox | opaque enough to read; a visible edge at rest; a clear focus ring |
| Badge, avatar | flat; readable without its colour |

Not covered by ferriglass yet: glass shapes that merge or morph into each other, and the blur where
content scrolls under a bar. Say so if a design depends on one of them.
