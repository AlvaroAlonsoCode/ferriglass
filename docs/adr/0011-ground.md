# 11. What a control lies on decides whether it is glass

- Status: accepted
- Date: 2026-12-28

## Context

Controls asked `Glass::is_under` whether to be glass or flat. That was a yes or a no, and any surface further
up made it a yes for good:

- A play button on a photo within a card stayed flat, with no way to change it.
- The page of an app shell isn't a surface, so buttons on it were glass over nothing.
- Every component had to ask, and `Toolbar` didn't. On a card it was glass on a surface.
- Five places made the same choice, each with its own look for hovered and pressed.

## Decision

- `Ground` is what a `Ui` lies on: `Open`, `Page` or `Surface`. egui's stack of parents carries it, and the
  nearest one counts, so it can be opened again.
- `parts::Plate` is the only place that turns a ground into a look. Components say what they are, a control or
  a group, and a test keeps them from choosing glass themselves.
- `Glass` still paints what it is told. Menus, dialogs, tooltips and a knob that is held use it directly,
  because they are glass wherever they are.
- `AppShell` sets the ground of all its parts. Its page is `Page`.
- Without anything set, the ground is `Open`. ferriglass can't see what an app painted, and most apps without
  a shell put controls over a picture or a canvas.

## Consequences

- An app with a plain page of its own has to wrap it in `Ground::Page.scope`, or its buttons are glass.
- A new kind of ground or a new look needs a change in one place.
- `Glass::is_under` is still there for apps, and is true on a page too.
