# Architecture decisions

Each file records one decision and why it was made. To change a decision, add a new record from
the [template](template.md) and mark the old one as superseded. Routine changes go in the
[changelog](../../CHANGELOG.md) instead.

1. [Components you can use or copy](0001-component-model.md)
2. [Glass by replaying shapes offscreen](0002-glass-rendering.md)
3. [Support one egui version at a time](0003-egui-version-policy.md)
4. [Update egui automatically](0004-automatic-updates.md)
5. [Glass for controls, not for content](0005-where-glass-goes.md)
6. [The page runs beneath the panels](0006-page-beneath-the-panels.md)
7. [Shared parts and sizes are public](0007-shared-parts.md)
8. [Glass that merges is one surface with several shapes](0008-merging-glass.md)
9. [The sidebar is docked by default](0009-docked-sidebar.md)
10. [Content is as flat and as quiet as on macOS](0010-quiet-content.md)
11. [What a control lies on decides whether it is glass](0011-ground.md)
12. [Shapes that flow are matched by name](0012-glass-flow.md)
