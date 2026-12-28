//! Components take sizes from the theme, so that an app can change them all in one place.

use std::{fs, path::Path};

/// The arguments of every call to `name` in `source`, as text.
fn calls<'a>(source: &'a str, name: &str) -> Vec<Vec<&'a str>> {
    let starts = source.match_indices(name).map(|(i, _)| i + name.len());
    starts
        .map(|start| {
            let (mut depth, mut from, mut args) = (0, start, Vec::new());
            for (i, c) in source[start..].char_indices() {
                match c {
                    ')' if depth == 0 => {
                        args.push(source[from..start + i].trim());
                        break;
                    }
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => depth -= 1,
                    ',' if depth == 0 => {
                        args.push(source[from..start + i].trim());
                        from = start + i + 1;
                    }
                    _ => {}
                }
            }
            args
        })
        .collect()
}

fn problems(source: &str) -> Vec<String> {
    let typed = |arg: &str| arg.starts_with(|c: char| c.is_ascii_digit()) && arg != "0.0";
    // The call, and which of its arguments is a font size or a radius.
    let sizes = [
        ("proportional(", 0),
        ("monospace(", 0),
        (".size(", 0),
        (".radius(", 0),
        (".rect_filled(", 1),
        (".rect_stroke(", 1),
        (".rect(", 1),
        ("RectShape::new(", 1),
    ];
    let mut found = Vec::new();
    for (name, position) in sizes {
        for args in calls(source, name) {
            if let Some(arg) = args.get(position).filter(|arg| typed(arg)) {
                found.push(format!("`{name}` with {arg}"));
            }
        }
    }
    for args in calls(source, "Stroke::new(") {
        if args.get(1).is_some_and(|color| color.ends_with(".accent")) {
            found.push("a focus ring; use `parts::focus_ring`".into());
        }
    }
    for choice in ["is_under(", ".glass.control"] {
        if source.contains(choice) {
            let choice = choice.trim_start_matches('.');
            found.push(format!(
                "`{choice}`; `parts::Plate` decides where glass goes"
            ));
        }
    }
    if source.contains("TextStyle::") {
        found.push("a text style of egui; use the sizes in `GlassTheme::text`".into());
    }
    found
}

#[test]
fn components_take_sizes_from_the_theme() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/components");
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let source = fs::read_to_string(&path).unwrap();
        found.extend(problems(&source).iter().map(|p| format!("{name}: {p}")));
    }
    assert!(found.is_empty(), "\n{}", found.join("\n"));
}

#[test]
fn typed_sizes_are_found() {
    for bad in [
        "FontId::proportional(14.0)",
        "RichText::new(title(a, b)).size(\n    18.0,\n)",
        "Glass::new(m).radius(12.0)",
        "p.rect_filled(Rect::from_min_size(a, b), 7.0, c)",
        "p.rect_stroke(r, h, Stroke::new(2.0, colors.accent), k)",
        "TextStyle::Button",
        "if Glass::is_under(ui) {}",
        "Glass::new(colors.glass.control)",
    ] {
        assert_eq!(problems(bad).len(), 1, "{bad}");
    }
    for good in [
        "FontId::proportional(theme.text.body)",
        "p.rect_filled(r, 0.0, c)",
    ] {
        assert!(problems(good).is_empty(), "{good}");
    }
}
