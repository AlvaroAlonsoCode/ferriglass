# Refactor plan

What separates the components from Apple's guidelines, and the order to fix it in. It comes from
reading every component, looking at them in both modes, and measuring what is marked with a number.
The rules are in the [liquid-glass skill](../.claude/skills/liquid-glass/references/guidelines.md).

## Already done

The [app shell](components.md#app-shell) covers the structure of Apple's Landmarks sample: content
beneath the sidebar and inspector, grouped toolbars, and the blur where a page scrolls under a bar.
[Record 6](adr/0006-page-beneath-the-panels.md) says why it works the way it does.

Phase 1 is done too: findings 1 to 8 are fixed, and each one except 8, which is documentation, has a
test. So is phase 2, findings 9 and 17 to 20; [record 7](adr/0007-shared-parts.md) has the reasons.

Phase 3 covers findings 10, 11 and 13 to 15. Two parts of them are left out: submenus in a dropdown menu,
and a limit to how deep the sidebar nests.

Phase 4 covers findings 12 and 16; [record 8](adr/0008-merging-glass.md) has the reasons.

## What the review found

### Broken

| # | Where | Problem | Rule |
|---|---|---|---|
| 1 | `dropdown_menu`, `select` | A long menu runs out of the window: with 30 items in a window 300 pt high, the last one is at 963. It can't be reached with the mouse | content fits any window size |
| 2 | `dialog`, `sheet` | Tall content does the same. In a window 300 pt high the button at the end was at 437, so the dialog could only be cancelled | a modal always has a way through |
| 3 | `checkbox` | The label never wraps. A sentence is 404 pt wide in a window of 200 | text fits its container |
| 4 | `tabs`, `checkbox`, `input`, `textarea`, `slider`, `switch` | Nothing changes when the pointer is over them (0 pixels, against 1700 for `select`). Tabs and the checkbox don't show being pressed either | every state looks different |
| 5 | `tabs` | An arrow key moves the focus but doesn't select, and every segment is a stop for Tab | one control, one stop |
| 6 | `dialog` | A click outside always closes it, even over half-typed text | don't lose what someone typed |

### Hard to see

| # | Where | Problem |
|---|---|---|
| 7 | `track` colour | The outline of an empty field or checkbox and the track of a switch that is off have a contrast of 1.6 to 1.8:1 on a light page and 1.9 to 2.0:1 on a dark one. Controls should have 3:1. `increase_contrast` fixes it, but only for those who find it |
| 8 | `label`, `checkbox` | Their text goes straight on the page. Over a picture it is hard to read; nothing tells the app to use a card |

### Different from Apple

| # | Where | Now | Apple |
|---|---|---|---|
| 9 | `Palette` | `thick` is a kind of liquid glass | "Thick" is a standard material for content. Liquid glass has only regular and clear |
| 10 | `dialog` | Buttons go wherever the app puts them; ours are on the left | Cancel leading, the default action trailing |
| 11 | `dropdown_menu` | Text only. No icons, shortcuts, disabled items or submenus | Icons for common actions |
| 12 | `button` with a menu | The menu appears next to it | The button turns into the menu |
| 13 | `sidebar` | One width; submenus nest without limit; icons always use the accent; closes only by hand | Resizable within limits; two levels; a fixed colour where it means something; folds in a narrow window |
| 14 | `toolbar` | Groups that don't fit run out of the bar | They move to an overflow menu |
| 15 | missing | A search field, and grouped lists for settings | Both are standard |
| 16 | missing | Glass shapes that merge and separate | `GlassEffectContainer`, used for the badges in Landmarks |

### In the code

| # | Problem |
|---|---|
| 17 | Twelve files type their own font sizes, six different ones, so an app can't change the type scale |
| 18 | Radii and margins are multiples typed on the spot: 1.4, 1.2 and 0.8 times the theme, or 18 and 12 |
| 19 | The focus ring is written out in nine files, outside the control in some and inside in others |
| 20 | `slider` and `switch` share a knob, `input` and `textarea` a field, `dialog` and `sheet` a modal, each as a copy |

## Component by component

| Verdict | Components |
|---|---|
| Keep | app shell, avatar, badge, card, popover, separator, skeleton, tooltip |
| Small fixes | button, checkbox, input, label, slider, switch, textarea |
| Rework | dialog, dropdown menu, select, sheet, sidebar, tabs, toolbar |

## Phases

Each one is a pull request, or a few, and leaves the library working.

### 1. Fix what is broken (done)

Findings 1 to 8. New: `dismissible(false)` for dialogs and sheets, and an `outline` colour, which custom
palettes have to add.

- Menus and modals scroll when they are taller than the window. The title stays in view.
  Keeping the buttons in view as well needs `Dialog::actions`, so that moved to phase 3.
- Hover and pressed states, driven by `animation_time`.
- Tabs are one stop, and the arrow keys select.
- The docs say when a label needs a card behind it.
- A stronger `track`, split into `track` for fills and `outline` for edges.

Done when a test covers each one, and `contrast.rs` asks for 3:1 on outlines. Since
[record 10](adr/0010-quiet-content.md) that only holds with `increase_contrast`; the default is 1.4:1, as on
macOS.

### 2. Shared foundations (done)

Findings 9 and 17 to 20. **Breaking**, so do it once and before there are more users.

- Name materials for what they are: `glass.control`, `glass.panel` and `glass.clear`, next to
  `material.surface` and `material.edge`.
- A type scale in the theme: caption, body, headline, title and large title.
- Radii by role: panel, card, menu and field, with the inner one worked out from the outer.
- Public helpers in the core for the focus ring, the knob, the field and the modal. They have to be
  public, because components are copied into apps.

Done when no component contains a font size, a radius or a focus ring of its own, and a test looks for
them.

### 3. Match Apple's components (done)

Findings 10, 11 and 13 to 15. New API; existing calls keep working.

- `Dialog::actions`, which puts the buttons in the right order and keeps them in view
  while the content scrolls.
- Icons, shortcuts and disabled items in menus.
- Sidebar: `resizable`, an icon colour, and folding in a narrow `AppShell`.
- Toolbar: an overflow menu, and a place for the main action.
- New `search_field` and `list` components.

### 4. Glass that merges (done)

Findings 12 and 16. The largest and riskiest part, so it comes last.

- A `GlassContainer` that draws several shapes as one: the shader takes a list of them and blends
  their outlines within a distance.
- Then animate between shapes with the same id: badges that come out of a button, and a button that
  turns into its menu.
- It also saves captures, because a container needs one for all its shapes.

Start with a prototype of the shader. If it is too slow on integrated graphics, stop at phase 3.

## Not planned

- Tab bars that shrink, and other behaviour that belongs to phones.
- App icons in layers. That is made with Apple's Icon Composer, not in the app.
- Resizing panels in `AppShell` by dragging, until the sidebar can do it (phase 3).
