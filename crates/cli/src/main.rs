//! Copies ferriglass components into an app, so you can change their code.

mod registry;

use std::{
    fs, io,
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use registry::{Component, Registry};

#[derive(Parser)]
#[command(name = "ferriglass", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show the available components
    List,
    /// Copy components into your app
    Add {
        #[arg(required_unless_present = "all")]
        components: Vec<String>,
        /// Copy every component
        #[arg(long, conflicts_with = "components")]
        all: bool,
        /// Where to put them
        #[arg(long, default_value = "src/components")]
        dir: PathBuf,
        /// Replace files that already exist, losing your changes to them
        #[arg(long)]
        overwrite: bool,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), String> {
    let registry = Registry::load();
    match cli.command {
        Command::List => {
            for component in &registry.components {
                println!("{:<14} {}", component.name, component.description);
            }
            Ok(())
        }
        Command::Add {
            components,
            all,
            dir,
            overwrite,
        } => {
            let names = if all {
                registry.components.iter().map(|c| c.name.clone()).collect()
            } else {
                components
            };
            add(&registry.resolve(&names)?, &dir, overwrite)
                .map_err(|e| format!("couldn't write to {}: {e}", dir.display()))
        }
    }
}

fn add(components: &[&Component], dir: &Path, overwrite: bool) -> io::Result<()> {
    fs::create_dir_all(dir)?;

    let mod_path = dir.join("mod.rs");
    let mut modules = if mod_path.exists() {
        fs::read_to_string(&mod_path)?
    } else {
        "// You own this code, and it's fine not to use all of it.\n#![allow(dead_code)]\n\n".into()
    };
    for component in components {
        let path = dir.join(&component.name).with_extension("rs");
        if path.exists() && !overwrite {
            println!("kept   {} (use --overwrite to replace it)", path.display());
        } else {
            fs::write(&path, component.source())?;
            println!("wrote  {}", path.display());
        }
        let line = format!("pub mod {};", component.name);
        if !modules.lines().any(|l| l.trim() == line) {
            if !modules.is_empty() && !modules.ends_with('\n') {
                modules.push('\n');
            }
            modules.push_str(&line);
            modules.push('\n');
        }
    }
    fs::write(&mod_path, modules)?;

    println!("\nYour Cargo.toml needs the core crate, without the built-in components:");
    println!(
        "ferriglass = {{ git = \"{}\", default-features = false }}",
        env!("CARGO_PKG_REPOSITORY")
    );
    Ok(())
}
