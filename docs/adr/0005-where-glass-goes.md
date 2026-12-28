# 5. Glass for controls, not for content

- Status: accepted. Controls on cards are flat now, see [record 10](0010-quiet-content.md)
- Date: 2026-12-26

## Context

In the first version every component was glass, including cards, badges and form fields, and glass
controls often sat on glass panels. Apple's guidelines for
[materials](https://developer.apple.com/design/human-interface-guidelines/materials) and
[colour](https://developer.apple.com/design/human-interface-guidelines/color) say the opposite:

- Liquid Glass is a layer of controls and navigation that floats above the content.
- Content uses plain or frosted surfaces instead.
- Glass shouldn't be stacked on glass.
- The regular kind adjusts the brightness of what is behind it, so text stays readable.

Ours only added a tint. Text contrast dropped to 2.2:1 over difficult backgrounds, where the
[accessibility guidelines](https://developer.apple.com/design/human-interface-guidelines/accessibility)
ask for 4.5:1.

## Decision

- **Glass:** button, toolbar, tabs, sidebar, dialog, sheet, popover, dropdown menu and tooltip.
- **Not glass:** card, which is frosted, and input, textarea, select, checkbox, badge and avatar,
  which are flat.
- The knobs of the slider and the switch are glass only while they are held.
- Controls ask `Glass::is_under` whether they are on glass already, and are flat if so.
- Every material has a brightness range for its background. `regular` and `thick` keep text at 4.5:1
  or more, and a test checks it over eight backdrops in both modes. `clear` gives no such guarantee.
- Colour in a background is for the main action, a destructive one or a state that is on.
- `increase_contrast` swaps glass for solid, outlined surfaces.

## Consequences

- Panels let less colour through than before, most of all large ones.
- Pages need fewer offscreen captures, because fewer elements are glass.
- A component that paints its own glass and puts controls on it has to pass `Glass::stack_info` to
  the `Ui` it creates. `Glass::show` does it already.
- Two effects of the original aren't covered: shapes that merge or morph into each other, and the
  blur where content scrolls under a bar.
