# 1. Components you can use or copy

- Status: accepted
- Date: 2026-12-26

## Context

shadcn/ui is popular because you own the code of its components: a command copies them into your
app and you change them freely. Some people still prefer a normal dependency that they never
have to look at. Rust has no runtime styling to fall back on, so a component that can't be
edited is hard to adapt.

## Decision

- One crate, `ferriglass`, has a small core (theme tokens, materials, the `Glass` surface and the
  renderer) and the components.
- Each component is a single file behind a Cargo feature of the same name. All are on by default.
- Components only use the core's public API. The shader and renderer are never copied.
- The `ferriglass` command copies component files into an app. `registry.json` lists them and any
  other components they need.

## Consequences

- The same file works as a library component and as copied code. A test copies every component
  into a blank app and compiles it, so this can't break unnoticed.
- Whatever a component needs has to be public, which makes the core's API larger and changes to it
  more visible.
- Copied components don't get fixes by themselves. `add --overwrite` replaces them, and loses
  local changes.
