# 3. Support one egui version at a time

- Status: accepted
- Date: 2026-12-26

## Context

egui is at 0.x and its minor releases can break APIs. Its types appear all over our public API, so an
app and ferriglass have to use the same minor version. Supporting several at once would mean
feature flags throughout the renderer.

## Decision

- `main` supports only the latest egui release.
- All egui crates are set once, in the workspace `Cargo.toml`, and move together.
- The minimum Rust version is the one egui asks for.
- Nothing is published to crates.io for now. Apps depend on the Git repository and should pin a
  commit with `rev`.

## Consequences

- There is a single code path, with no conditional code for old versions.
- An app has to move to a new egui minor version at the same time as ferriglass, or stay on an older
  commit.
- Fixes aren't backported.
