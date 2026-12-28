# Components

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/components_dark.png">
  <img alt="All the components, each over a colourful background" src="images/components_light.png">
</picture>

Each one is a single file, and they follow [shadcn/ui](https://ui.shadcn.com) where it makes sense
in egui. Use it from the crate, or copy it into your app with
`ferriglass add <name>`. The examples below assume a `ui: &mut egui::Ui`.

## App shell

The frame of an app: a page that fills the window, with a sidebar, a toolbar and an inspector over it.
The page is plain, the sidebar and the inspector are frosted panes at the window edges, and the groups in
the toolbar are liquid glass. The page blurs where it scrolls under the toolbar. Add the page last.
`cargo run -p shell` shows a full example.
[Source](../crates/ferriglass/src/components/app_shell.rs)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../examples/shell/tests/snapshots/shell_dark.png">
  <img alt="The shell example" src="../examples/shell/tests/snapshots/shell_light.png">
</picture>

```rust
AppShell::new().show(ui, |shell| {
    shell.sidebar(Sidebar::new(&mut self.sidebar), |bar| {
        bar.item(SidebarItem::new("Places").icon("🗻").selected(true));
    });
    shell.inspector(self.details, "Details", |ui| ui.label("2430 m"));
    shell.toolbar(|bar| {
        bar.group(|ui| sidebar_trigger(ui, &mut self.sidebar));
        bar.title("Places");
        bar.flexible_space();
        bar.group(|ui| {
            if ui.add(Button::icon("ℹ", "Details").ghost()).clicked() {
                self.details = !self.details;
            }
        });
    });
    shell.page("places", |page| {
        page.hero(320.0, |ui, rect| photo.paint_at(ui, rect), |ui| ui.label("Granite Ridge"));
        page.section(|ui| ui.label("The path starts behind the harbour."));
        page.shelf("Nearby", |ui| {
            // Cards, side by side.
        });
    });
});
```

- `hero` is a picture from edge to edge. Beneath the sidebar and the inspector it goes on as a blurred
  reflection, so they never hide a part that matters.
- `section` is ordinary content, clear of both panels.
- `shelf` scrolls sideways beneath them.
- `canvas` replaces `page` for a map or an editor that does its own scrolling.
- Controls on the page are flat, and those over a `hero` or a `canvas` are glass. See
  [Glass or flat](#glass-or-flat).

## Avatar

A round picture, or initials on a colour that depends on the name.
[Source](../crates/ferriglass/src/components/avatar.rs)

```rust
ui.add(Avatar::new("Ferris Crab").size(48.0));
```

## Badge

A small label for a status or a count: neutral, accent, destructive or outline.
[Source](../crates/ferriglass/src/components/badge.rs)

```rust
ui.add(Badge::new("New").variant(BadgeVariant::Accent));
```

## Button

A capsule button: glass, prominent, destructive or ghost, in three sizes. On a card, a dialog or any
other surface it's flat, and so it is on the page of an app shell. Keep prominent for the one main action. `Button::icon` is round and only shows an
icon, with a name for screen readers.
[Source](../crates/ferriglass/src/components/button.rs)

```rust
if ui.add(Button::new("Save").prominent().size(ButtonSize::Large)).clicked() {
    // ...
}
```

## Card

A frosted panel for content, with an optional title and description. It has no shadow, because content
doesn't float. On another surface, such as a dialog, it's a faint fill.
[Source](../crates/ferriglass/src/components/card.rs)

```rust
Card::new()
    .title("Weekend trip")
    .description("Three nights by the sea")
    .show(ui, |ui| ui.label("From €240"));
```

## Checkbox

A checkbox with its label. Clicking either one toggles it. The label sits straight on the page, so put
it on a card when there is a picture behind it.
[Source](../crates/ferriglass/src/components/checkbox.rs)

```rust
ui.add(Checkbox::new(&mut self.remember, "Remember me"));
```

## Dialog

A modal window that dims the page. Escape or a click outside closes it; with `dismissible(false)` only
Escape does, so a stray click can't lose what someone typed. Tall content scrolls.

`actions` adds buttons that stay in view and close the dialog. Cancel always comes first, and the main
one belongs last. Enter picks `confirm`, but never `destructive`.
[Source](../crates/ferriglass/src/components/dialog.rs)

```rust
Dialog::new(&mut self.renaming, "Rename photo")
    .actions(|actions| {
        actions.cancel("Cancel");
        if actions.confirm("Rename") {
            // ...
        }
    })
    .show(ui.ctx(), |ui| ui.add(Input::new(&mut self.name, "Name")));
```

## Dropdown menu

A list of actions that opens from a button and closes after a choice. An item can have an icon and show
its shortcut, or be disabled. The app still has to listen for the shortcut itself.
[Source](../crates/ferriglass/src/components/dropdown_menu.rs)

```rust
let file = ui.add(Button::new("File"));
DropdownMenu::new(&file).show(|menu| {
    let copy = KeyboardShortcut::new(Modifiers::COMMAND, Key::C);
    if menu.item(MenuItem::new("Copy").icon("📋").shortcut(copy)).clicked() {
        // ...
    }
    menu.item(MenuItem::new("Paste").enabled(false));
    menu.separator();
    menu.destructive("Delete");
});
```

## Expanding button

A round button whose actions flow out of it like drops, and back in after a choice. It takes more room
while open, so what comes after it moves along. Use it for a few related actions with clear icons; for
more, or for ones that need words, use a dropdown menu. For anything else that flows, see
[Glass that flows](#glass-that-flows).
[Source](../crates/ferriglass/src/components/expanding_button.rs)

```rust
let add = ExpandingButton::new(&mut self.adding, "➕", "Add")
    .action("📷", "Photo")
    .action("📋", "Note");
match add.show(ui) {
    Some(0) => { /* ... */ }
    _ => {}
}
```

## Input

A single-line text field, with an optional hint and password mode.
[Source](../crates/ferriglass/src/components/input.rs)

```rust
ui.add(Input::new(&mut self.name, "Name").hint("Your name"));
```

## Label

A caption for a form field, with an optional help or error text. Clicking it focuses the field.
Like the checkbox, it needs a card behind it over a picture.
[Source](../crates/ferriglass/src/components/label.rs)

```rust
Label::new("Email").required().help("We only use it to sign you in").show(ui, |ui| {
    ui.add(Input::new(&mut self.email, "Email"))
});
```

## List

Rows that belong together, such as a group of settings. A row can hold a control, lead to more, or only
show a value. To pick from a few options in a row, use an inline [select](#select).
[Source](../crates/ferriglass/src/components/list.rs)

```rust
List::new().title("Network").footer("Used for updates too").show(ui, |list| {
    list.row(ListRow::new("Wi-Fi").icon("📶"), |ui| {
        ui.add(Switch::new(&mut self.wifi, "Wi-Fi"))
    });
    if list.link(ListRow::new("Storage").value("12 GB")).clicked() {
        self.page = Page::Storage;
    }
    list.text(ListRow::new("Version").value("0.1"));
});
```

## Number field

A field for a number, with an optional unit. People type it or drag it sideways, and what they type
counts once they press Enter or leave the field. Next to a [slider](#slider) it gives the exact value.
[Source](../crates/ferriglass/src/components/number_field.rs)

```rust
let field = NumberField::new(&mut self.zoom, 10.0..=400.0, "Zoom").suffix(" %").decimals(0);
if ui.add(field).changed() {
    // ...
}
```

## Popover

A floating panel that opens when its trigger is clicked.
[Source](../crates/ferriglass/src/components/popover.rs)

```rust
let trigger = ui.add(Button::new("Options"));
Popover::new(&trigger).show(|ui| ui.label("Sort by name"));
```

## Search field

A field for searching, with a button to clear it. Escape clears it too.
[Source](../crates/ferriglass/src/components/search_field.rs)

```rust
if ui.add(SearchField::new(&mut self.query).hint("Search mail")).changed() {
    // ...
}
```

## Select

A button that picks one value from a list. `inline` leaves only the value and a small arrow, for the end
of a [list](#list) row.
[Source](../crates/ferriglass/src/components/select.rs)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../crates/ferriglass/tests/snapshots/select_dark.png">
  <img alt="A select on a picture, one on a card, and an inline one in a list" src="../crates/ferriglass/tests/snapshots/select_light.png">
</picture>

```rust
Select::new(&mut self.sort, "Sort by")
    .option(Sort::Name, "Name")
    .option(Sort::Date, "Date")
    .show(ui);

list.row("Sort by", |ui| {
    Select::new(&mut self.sort, "Sort by")
        .option(Sort::Name, "Name")
        .option(Sort::Date, "Date")
        .inline()
        .show(ui)
});
```

## Separator

A thin line between groups of content, horizontal or vertical.
[Source](../crates/ferriglass/src/components/separator.rs)

```rust
ui.add(Separator::horizontal());
```

## Sheet

A panel that slides in over the page from the left or right. Call it every frame, also while
closed, so it can animate.
[Source](../crates/ferriglass/src/components/sheet.rs)

```rust
Sheet::new(&mut self.filters, "Filters").show(ui.ctx(), |ui| {
    ui.add(Checkbox::new(&mut self.favourites, "Favourites"));
});
```

## Sidebar

App navigation with a header, scrolling groups, submenus and a footer. An item can have a badge and a
second line. The sidebar closes to a strip of icons or slides away, on either side of the window.
Cmd+B or Ctrl+B toggles it.
`resizable` lets people drag its edge. In an [app shell](#app-shell) it closes on its own when the window
gets too narrow; elsewhere, `min_page_width` does that.
[Source](../crates/ferriglass/src/components/sidebar.rs)

It fills the side of the window, as in macOS 27:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../crates/ferriglass/tests/snapshots/sidebar_dark.png">
  <img alt="An open sidebar at the left edge and one closed to icons at the right edge" src="../crates/ferriglass/tests/snapshots/sidebar_light.png">
</picture>

With `.variant(SidebarVariant::Floating)` it's a rounded panel with a gap around it, as in macOS 26:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../crates/ferriglass/tests/snapshots/floating_sidebar_dark.png">
  <img alt="The same two sidebars as rounded panels with a gap around them" src="../crates/ferriglass/tests/snapshots/floating_sidebar_light.png">
</picture>

```rust
// Paint the page's background first, so the glass has something behind it.
Sidebar::new(&mut self.sidebar)
    .collapse(SidebarCollapse::Icons)
    .show(ui, |bar| {
        bar.content(|bar| {
            bar.group("Library", |bar| {
                let home = SidebarItem::new("Home").icon("🏠").selected(self.page == Page::Home);
                if bar.item(home).clicked() {
                    self.page = Page::Home;
                }
                bar.item(SidebarItem::new("Inbox").icon("✉").badge("12"));
                bar.submenu(SidebarItem::new("Shared").icon("👥"), |bar| {
                    bar.item(SidebarItem::new("Family"));
                });
            });
        });
        bar.footer(|bar| bar.item(SidebarItem::new("Settings").icon("⚙")));
    });

// The rest of the page, laid out next to it:
sidebar_trigger(ui, &mut self.sidebar);
```

Icons are characters from any font you install, such as an icon font. For the emoji above in the
theme's own colours, turn on egui's `monochrome_emoji_fonts` feature. `icon_color` replaces the accent
colour of one icon, for example for a tag.

## Skeleton

A pulsing placeholder for content that is still loading.
[Source](../crates/ferriglass/src/components/skeleton.rs)

```rust
ui.add(Skeleton::circle(40.0));
ui.add(Skeleton::new([160.0, 14.0]));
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

A segmented control with a thumb that slides to the selected tab. The arrow keys change it.
[Source](../crates/ferriglass/src/components/tabs.rs)

```rust
Tabs::new(&mut self.range)
    .tab(Range::Day, "Day")
    .tab(Range::Week, "Week")
    .show(ui);
```

## Textarea

A text field with several lines that grows with its content.
[Source](../crates/ferriglass/src/components/textarea.rs)

```rust
ui.add(Textarea::new(&mut self.notes, "Notes").rows(4));
```

## Toolbar

A capsule that holds a row of controls, usually ghost buttons. `Toolbar::row` is a whole bar, with a
title and a separate capsule for each group. There, `actions` that don't fit move into a menu, and
`main_action` is the one button in the accent colour.
[Source](../crates/ferriglass/src/components/toolbar.rs)

```rust
Toolbar::new().show(ui, |ui| {
    ui.add(Button::new("Undo").ghost());
    ui.add(Button::new("Redo").ghost());
});

Toolbar::row(ui, |bar| {
    bar.title("Photos");
    bar.flexible_space();
    let actions = [ToolbarAction::new("★", "Favourite"), ToolbarAction::new("📋", "Copy")];
    match bar.actions(&actions) {
        Some(0) => self.favourite = !self.favourite,
        Some(_) => self.copy(),
        None => {}
    }
    bar.main_action("Share");
});
```

## Tooltip

A text bubble shown on hover.
[Source](../crates/ferriglass/src/components/tooltip.rs)

```rust
let share = ui.add(Button::new("Share"));
tooltip(&share, "Send a link");
```

## Wheel

Picks one value from a series, such as a time or a distance. The values sit on a drum: they shrink and
fade as they turn away from the middle.
[Source](../crates/ferriglass/src/components/wheel.rs)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../crates/ferriglass/tests/snapshots/wheel_dark.png">
  <img alt="Two wheels, one at the start of its series and one in the middle" src="../crates/ferriglass/tests/snapshots/wheel_light.png">
</picture>

```rust
let wheel = Wheel::new(&mut self.minutes, "Stop after")
    .options((1..=96).map(|i| i * 15), |m| format!("{m} min"))
    .width(160.0);
if wheel.show(ui).changed() {
    // ...
}
```

- People turn it by scrolling, dragging, clicking the value above or below, or with the up and down
  arrows. Scrolling it leaves the page around it where it is.
- `options` adds a whole series and `option` a single value, of any type that can be compared and
  cloned. The label is for screen readers and isn't painted, so put a title beside it or on its card.
- A value that isn't in the series shows the first one, and only changes once the wheel is turned.

It suits a series with an obvious order, where the neighbours tell people which way to turn. Use a
select when they should see every option, a number field for an exact number, and a slider when the
exact value matters less.

# Glass or flat

Glass is for what floats. The same button is glass over a picture, and flat on a card or a plain page.
Components find out by themselves from the `Ground` they lie on:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../crates/ferriglass/tests/snapshots/grounds_dark.png">
  <img alt="The same controls over a wallpaper, on a page, on a card, and over a picture within a card" src="../crates/ferriglass/tests/snapshots/grounds_light.png">
</picture>

- `Ground::Open` is a wallpaper, a picture or anything else that passes beneath. It's the default. Controls
  are glass, and cards and lists are frosted.
- `Ground::Page` is plain content, such as the page of an [app shell](#app-shell). Controls are flat, and
  cards and lists are frosted.
- `Ground::Surface` is a card, a list, a pane, a bar or a panel. Controls are flat, and cards and lists are a
  faint fill.

The nearest one counts. Cards, panels and the app shell set it for you. Set it yourself for a picture within
a card, or for a plain page without an app shell:

```rust
Card::new().show(ui, |ui| {
    photo.paint_at(ui, rect);
    Ground::Open.scope(ui, |ui| ui.add(Button::icon("▶", "Play")));
});
```

For a control of your own, `Plate` follows the same rule, and lights up when it's hovered or pressed:

```rust
Plate::control(ui).response(&response).paint(ui.painter(), rect);
Plate::group(ui).inner_margin(12.0).show(ui, |ui| ui.label("Belongs together"));
```

`GlassContainer::control` does it for shapes that merge. Menus, dialogs and tooltips are always glass.

# Glass that flows

Shapes of glass that come close join like drops, and one can come out of another. Pick the simplest tool
that does what you need:

| You want | Use |
|---|---|
| A few icon buttons that come out of one | [`ExpandingButton`](#expanding-button) |
| A menu or a panel that grows out of its button | [`DropdownMenu`](#dropdown-menu), [`Popover`](#popover) |
| Glass that changes shape when something happens, such as a button that becomes a panel | `GlassFlow` |
| Shapes that you move yourself, for example along with the pointer | `GlassContainer` |

## From one step to the next

Give `GlassFlow` the step you're in, and each shape a name and the place where it belongs. When the step
changes, the glass moves there by itself:

```rust
let step = self.step;
GlassFlow::new("timer", step).show(ui, |flow| match step {
    Step::Idle => {
        flow.shape("main", small).show(|ui| {
            if ui.add(Button::new("New").ghost()).clicked() {
                self.step = Step::Setup;
            }
        });
    }
    Step::Setup => {
        flow.shape("main", large).show(|ui| self.setup(ui));
        flow.shape("close", below).show(|ui| { /* ... */ });
    }
});
```

- A shape with the same name in both steps moves and changes size. Here the button becomes the panel.
- A new one flows out of the nearest shape, and one that is gone flows back. `.from("main")` picks another.
- A change halfway goes on from where the glass is. When animations are off, it jumps.
- Within a step nothing is animated, so the glass keeps up when the window is resized or the page scrolls.

| Option | For |
|---|---|
| `GlassFlow::material` | All shapes share one material. By default they look like a control, so they are [flat on a page or a card](#glass-or-flat). `glass.panel` suits shapes with text and fields. |
| `GlassFlow::stretch`, `time` | How far the glass stretches before it breaks, and how long a move takes. |
| `FlowShape::radius` | Corners. Without it, small shapes are capsules and large ones have the corners of a dialog. |
| `FlowShape::content` | Names what is on the shape. If that stays the same, it doesn't fade in again after a step. |

If something looks wrong:

- **It flickers once after a click.** Read the step into a variable before `show`, as above. Otherwise the
  rest of that frame draws the new step with the shapes of the old one.
- **It jumps instead of flowing.** The shape has another name in the new step, or the flow wasn't drawn in
  the frame before.
- **It overlaps what comes after it.** A flow takes no room in the layout. Allocate a rectangle for it first.
- **There are two layers of glass.** Use `.ghost()` buttons, which have no glass of their own.
- **A button is cut off while its shape grows.** Content is laid out at its final size. For a button that
  covers the shape, use `ui.max_rect().intersect(ui.clip_rect())`, which is where the glass is now.
- **A click shows content of the wrong step.** If it also clears what the shapes show, such as a query, work
  that out before `show` too.
- **A shape is missing.** There is room for 16, and those that flow back count until they are gone.

## Examples

`cargo run --release -p flow` shows all four. Each is one file that you can copy.

**[Timer](../examples/flow/src/timer.rs):** the panel where you set it up shrinks into the clock, and its
buttons break off.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../examples/flow/tests/snapshots/timer_dark.png">
  <img alt="Five moments of a panel that shrinks into a clock with a round button on each side" src="../examples/flow/tests/snapshots/timer_light.png">
</picture>

**[Search](../examples/flow/src/search.rs):** a round button opens into a search field, and the filters
break off it. Results flow out while you type.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../examples/flow/tests/snapshots/search_dark.png">
  <img alt="Five moments of a round button that opens into a search field with three filters below" src="../examples/flow/tests/snapshots/search_light.png">
</picture>

**[Player](../examples/flow/src/player.rs):** a small player grows into a panel. The play button moves
along without fading, and two more split off it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../examples/flow/tests/snapshots/player_dark.png">
  <img alt="Five moments of a small music player that grows into a panel with three buttons below" src="../examples/flow/tests/snapshots/player_light.png">
</picture>

**[Selection](../examples/flow/src/selection.rs):** once you pick a photo, what you can do with it flows
out of the bar, and back in when nothing is picked.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../examples/flow/tests/snapshots/selection_dark.png">
  <img alt="Five moments of a bar over photos from which three round buttons come out" src="../examples/flow/tests/snapshots/selection_light.png">
</picture>

## Shapes that you move yourself

`GlassContainer` draws several shapes as one surface, wherever they are in this frame. They start to pull at
each other when they are closer than `spacing`:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../crates/ferriglass/tests/snapshots/merging_dark.png">
  <img alt="Pairs of glass discs, from apart to joined, and a button joined to a panel" src="../crates/ferriglass/tests/snapshots/merging_light.png">
</picture>

```rust
GlassContainer::new(GlassTheme::colors(ui).glass.control)
    .spacing(12.0)
    .show(ui, |ui, glass| {
        glass.add(first, 18.0);
        glass.add(second, 18.0);
        // Text and icons go here, over the glass.
    });
```

They share one material, and there is room for 16. For an animation of your own, raise `spacing` while they
move and bring it back to 0 at the end, so that they are round at rest.

Your own popup can grow out of its button with `Glass::opening` and `parts::opening`.
