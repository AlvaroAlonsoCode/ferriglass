# 12. Shapes that flow are matched by name

- Status: accepted
- Date: 2026-12-28

## Context

Record 8 left moving the shapes to the app. The focus timer showed what that takes: a rectangle for every
shape in every step, hidden ones included, plus timing, easing, clipping, fading and a `spacing` that rises
and falls. `ExpandingButton` had a second version of the same.

## Decision

- `GlassFlow` keeps the shapes of the last step in egui's memory and matches them by name, as Apple's
  `glassEffectID` does. This replaces "There are no ids to match between frames" in record 8.
- Only a change of step starts a move. Within a step, shapes follow their rectangles at once, because easing
  every change would make the glass lag behind a window that is resized.
- A shape that is new or gone comes out of another one, the nearest unless the app names it.
- `GlassContainer` stays as it was for apps that move shapes themselves, and `GlassFlow` draws with it.
- Search, player and selection are examples and not components: what they do differs too much between apps.

## Consequences

- The app has to say what a step is. If it forgets, the glass jumps.
- The content of the last step disappears at once and only its glass flows on, because egui can't draw
  widgets that the app no longer adds.
- Flat and solid shapes that touch are drawn as one too, or every move would show the overlaps.
