# 10. Content is as flat and as quiet as on macOS

- Status: accepted. [Record 11](0011-ground.md) replaces the yes or no of `Glass::is_under`
- Date: 2026-12-28

## Context

Compared with the controls of macOS 27, ours made content too loud. Cards and lists had a shadow and a lit
rim, buttons on them were still glass, a select looked like a text field, and empty fields, checkboxes and
switches had an edge with a contrast of 3:1. That of a text field on macOS is about 1.4:1.

The 3:1 came from the accessibility guidelines, and a test held it.

## Decision

- Cards and lists are a flat fill without a rim or a shadow. On another surface, where frosting doesn't
  show, they are a faint grey.
- `Glass::is_under` is true on frosted surfaces too, so controls are glass only when they float.
- A select is a button, or only its value and an arrow in a row of a list. Text fields have small corners,
  and only search fields are capsules.
- The `outline` colour has a contrast of 1.4:1. With `increase_contrast` it is as strong as text, and the
  test asks for 3:1 there.

## Consequences

- Screens with many controls are calmer, and fewer glass elements mean fewer captures.
- People who need stronger edges have to get `increase_contrast` from the app, which should follow the
  setting of the system. ferriglass can't read it.
- Apps that ask `Glass::is_under` inside a card get another answer than before.
