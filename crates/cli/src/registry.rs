use std::collections::BTreeSet;

use serde::Deserialize;

/// The sources are embedded, so the copied code always matches this version of the CLI.
macro_rules! sources {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../../ferriglass/src/components/", $name, ".rs")))),*]
    };
}

const SOURCES: &[(&str, &str)] = sources![
    "app_shell",
    "avatar",
    "badge",
    "button",
    "card",
    "checkbox",
    "dialog",
    "dropdown_menu",
    "expanding_button",
    "input",
    "label",
    "list",
    "number_field",
    "popover",
    "search_field",
    "select",
    "separator",
    "sheet",
    "sidebar",
    "skeleton",
    "slider",
    "switch",
    "tabs",
    "textarea",
    "toolbar",
    "tooltip",
    "wheel"
];

#[derive(Deserialize)]
pub struct Registry {
    pub components: Vec<Component>,
}

#[derive(Deserialize)]
pub struct Component {
    pub name: String,
    pub description: String,
    /// Other components this one uses, which are copied along with it.
    pub dependencies: Vec<String>,
}

impl Component {
    /// The source as it should look in an app, outside the ferriglass crate.
    pub fn source(&self) -> String {
        let (_, source) = SOURCES
            .iter()
            .find(|(name, _)| *name == self.name)
            .expect("the tests check that every component has a source");
        source.replace("use crate::", "use ferriglass::")
    }
}

impl Registry {
    pub fn load() -> Self {
        serde_json::from_str(include_str!("../../ferriglass/registry.json"))
            .expect("the tests check that the registry is valid")
    }

    /// The named components and everything they depend on.
    pub fn resolve(&self, names: &[String]) -> Result<Vec<&Component>, String> {
        let mut found: Vec<&Component> = Vec::new();
        let mut queue = names.to_vec();
        let mut seen = BTreeSet::new();
        while let Some(name) = queue.pop() {
            // shadcn writes these names with a hyphen.
            let name = name.replace('-', "_");
            if !seen.insert(name.clone()) {
                continue;
            }
            let component = self
                .components
                .iter()
                .find(|c| c.name == name)
                .ok_or_else(|| {
                    format!("there is no component called `{name}`; try `ferriglass list`")
                })?;
            queue.extend(component.dependencies.iter().cloned());
            found.push(component);
        }
        found.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use super::*;

    #[test]
    fn registry_matches_the_components_on_disk() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ferriglass/src/components");
        let on_disk: BTreeSet<_> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned())
            .filter(|name| name != "mod")
            .collect();
        let registry = Registry::load();
        let listed: BTreeSet<_> = registry.components.iter().map(|c| c.name.clone()).collect();
        let embedded: BTreeSet<_> = SOURCES.iter().map(|(name, _)| (*name).to_owned()).collect();
        assert_eq!(listed, on_disk);
        assert_eq!(embedded, on_disk);
        let names: Vec<_> = listed.into_iter().collect();
        assert_eq!(registry.resolve(&names).unwrap().len(), names.len());
    }

    #[test]
    fn dependencies_match_the_code() {
        let manifest = include_str!("../../ferriglass/Cargo.toml");
        for component in Registry::load().components {
            let source = component.source();
            let mut used: Vec<_> = source
                .split("super::")
                .skip(1)
                .map(|rest| rest.split("::").next().unwrap().to_owned())
                .collect();
            used.sort();
            used.dedup();
            assert_eq!(component.dependencies, used, "{}", component.name);
            let feature = format!("\n{} = {:?}\n", component.name, component.dependencies);
            assert!(manifest.contains(&feature), "feature `{}`", component.name);
        }
    }

    #[test]
    fn names_can_have_hyphens() {
        let registry = Registry::load();
        let found = registry.resolve(&["dropdown-menu".into()]).unwrap();
        assert_eq!(found[0].name, "dropdown_menu");
    }

    #[test]
    fn dependencies_come_along_once() {
        let component = |name: &str, dependencies: &[&str]| Component {
            name: name.into(),
            description: String::new(),
            dependencies: dependencies.iter().map(|d| (*d).into()).collect(),
        };
        let registry = Registry {
            components: vec![
                component("a", &["b"]),
                component("b", &["a"]),
                component("c", &[]),
            ],
        };
        let found = registry.resolve(&["a".into()]).unwrap();
        let names: Vec<_> = found.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["a", "b"]);
        assert!(registry.resolve(&["missing".into()]).is_err());
    }
}
