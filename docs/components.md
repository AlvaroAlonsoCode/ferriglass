# Components

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/components_dark.png">
  <img alt="All ten components, each over a colourful background" src="images/components_light.png">
</picture>

Each one is a single file. Use it from the crate, or copy it into your app with
`ferriglass add <name>`. The examples below assume a `ui: &mut egui::Ui`.

## Button

A capsule button: glass, prominent, destructive or ghost, in three sizes.
[Source](../crates/ferriglass/src/components/button.rs)

```rust
if ui.add(Button::new("Save").prominent().size(ButtonSize::Large)).clicked() {
    // ...
}
```

## Card

A panel with an optional title and description.
[Source](../crates/ferriglass/src/components/card.rs)

```rust
Card::new()
    .title("Weekend trip")
    .description("Three nights by the sea")
    .show(ui, |ui| ui.label("From €240"));
```

## Dialog

A modal window that dims the page. Escape or a click outside closes it.
[Source](../crates/ferriglass/src/components/dialog.rs)

```rust
Dialog::new(&mut self.confirm, "Delete this photo?").show(ui.ctx(), |ui| {
    if ui.add(Button::new("Cancel")).clicked() {
        ui.close();
    }
});
```

## Input

A single-line text field, with an optional hint and password mode.
[Source](../crates/ferriglass/src/components/input.rs)

```rust
ui.add(Input::new(&mut self.name, "Name").hint("Your name"));
```

## Popover

A floating panel that opens when its trigger is clicked.
[Source](../crates/ferriglass/src/components/popover.rs)

```rust
let trigger = ui.add(Button::new("Options"));
Popover::new(&trigger).show(|ui| ui.label("Sort by name"));
```

## Slider

A value slider. The knob turns to clear glass while it's dragged, and the arrow keys move it.
[Source](../crates/ferriglass/src/components/slider.rs)

```rust
ui.add(Slider::new(&mut self.volume, 0.0..=1.0, "Volume"));
```

## Switch

An on/off switch. The knob turns to clear glass while it's held.
[Source](../crates/ferriglass/src/components/switch.rs)

```rust
ui.add(Switch::new(&mut self.wifi, "Wi-Fi"));
```

## Tabs

A segmented control with a thumb that slides to the selected tab.
[Source](../crates/ferriglass/src/components/tabs.rs)

```rust
Tabs::new(&mut self.range)
    .tab(Range::Day, "Day")
    .tab(Range::Week, "Week")
    .show(ui);
```

## Toolbar

A capsule that holds a row of controls, usually ghost buttons.
[Source](../crates/ferriglass/src/components/toolbar.rs)

```rust
Toolbar::new().show(ui, |ui| {
    ui.add(Button::new("Undo").ghost());
    ui.add(Button::new("Redo").ghost());
});
```

## Tooltip

A text bubble shown on hover.
[Source](../crates/ferriglass/src/components/tooltip.rs)

```rust
let share = ui.add(Button::new("Share"));
tooltip(&share, "Send a link");
```
