# 4. Update egui automatically

- Status: accepted
- Date: 2026-12-26

## Context

Comparable crates often lag behind egui. Dependabot and Renovate can open pull requests, but they
don't know that egui's crates are published one at a time, or that egui may need a newer Rust.

## Decision

A GitHub Action runs once a day and calls `scripts/update-egui.sh`, which:

- compares our version with crates.io, and waits until every egui crate we use is published at the
  new one;
- updates them together, along with the minimum Rust version and the changelog.

The action then opens a pull request and runs the normal CI on it. If everything passes it merges
itself, for minor versions as well as patches. If not, it stays open with the errors and egui's
release notes, for a person to finish.

## Consequences

- Tests decide what gets merged, so a visual change has to show up in the screenshots to be caught.
  If a new egui draws text differently, they fail and someone has to look.
- GitHub doesn't start CI for pull requests opened with the action's own token. The action calls
  the CI workflow itself instead of keeping a personal token in the repository.
- GitHub pauses scheduled actions after 60 days without activity in a public repository, so each run
  also re-enables the workflow.
