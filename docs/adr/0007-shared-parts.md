# 7. Shared parts and sizes are public

- Status: accepted
- Date: 2026-12-27

## Context

The focus ring was written out in nine files. The slider and the switch each had a copy of the knob, the
fields a copy of the box, and the dialog and the sheet a copy of the modal. Font sizes and radii were
typed where they were used, so an app couldn't change them, and the copies drifted apart.

Components can be copied into an app, so they can only use what the core crate makes public.

`thick` was a kind of liquid glass, but for Apple "thick" is a standard material for content.

## Decision

- `ferriglass::parts` holds what several components draw: `focus_ring`, `field`, `knob` and `ModalPanel`.
- `GlassTheme` holds a type scale (`text`) and radii by what they are for (`radius`). A test looks for
  sizes typed in a component.
- Materials are named after their use: `glass.control`, `glass.panel` and `glass.clear`, and
  `material.surface` and `material.edge`.

## Consequences

- An app changes the text size or the corners of every component in one place.
- A fix to a part reaches every component, also the ones copied into an app.
- A copied component depends more on the core crate, and changing a part is a breaking change.
- Themes written for the old names have to be updated.
