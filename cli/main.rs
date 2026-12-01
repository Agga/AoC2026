//! cargo scaffold <day>  creates dayNN/main.rs from template.rs, registers it in Cargo.toml
//!                       and downloads the input if it can
//! cargo input <day>     (re)downloads inputs/dayNN.txt

use std::fs;
use std::process::exit;

const TEMPLATE: &str = include_str!("template.rs");

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [command, day] = args.as_slice() else { usage() };
    let Some(day) = day.parse::<u8>().ok().filter(|d| (1..=25).contains(d)) else { usage() };

    let result = match command.as_str() {
        "new" => new(day),
        "fetch" => aoc::fetch_input(day).map(|path| println!("wrote {}", path.display())),
        _ => usage(),
    };
    if let Err(e) = result {
        eprintln!("{e}");
        exit(1);
    }
}

fn usage() -> ! {
    eprintln!("usage: cargo scaffold <day> | cargo input <day>");
    exit(2)
}

fn new(day: u8) -> Result<(), String> {
    let root = aoc::root();
    let name = format!("day{day:02}");

    let main = root.join(&name).join("main.rs");
    if main.exists() {
        println!("{name}/main.rs already exists");
    } else {
        fs::create_dir_all(main.parent().unwrap()).map_err(|e| e.to_string())?;
        fs::write(&main, TEMPLATE.replace("{{DAY}}", &day.to_string())).map_err(|e| e.to_string())?;
        println!("created {name}/main.rs");
    }

    let manifest_path = root.join("Cargo.toml");
    let mut manifest = fs::read_to_string(&manifest_path).map_err(|e| e.to_string())?;
    if !manifest.contains(&format!("name = \"{name}\"")) {
        if !manifest.ends_with('\n') {
            manifest.push('\n');
        }
        manifest += &format!("\n[[bin]]\nname = \"{name}\"\npath = \"{name}/main.rs\"\n");
        fs::write(&manifest_path, manifest).map_err(|e| e.to_string())?;
        println!("registered {name} in Cargo.toml");
    }

    if !aoc::input_path(day).exists() {
        match aoc::fetch_input(day) {
            Ok(path) => println!("wrote {}", path.display()),
            Err(e) => println!("input not downloaded: {e}"),
        }
    }
    Ok(())
}
