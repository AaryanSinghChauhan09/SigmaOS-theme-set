#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::path::Path;
use std::process;

use sigmaos_theme_set_lib::{PaletteSpec, ThemeSpec};

fn print_usage() {
    println!(
        "sigmaos-theme-set {} — SigmaOS .theme Palette Engine\n\n\
         USAGE:\n\
         \tsigmaos-theme-set default-css\n\
         \tsigmaos-theme-set parse <file.theme>\n\
         \tsigmaos-theme-set apply <file.theme> <target-dir>\n\
         \tsigmaos-theme-set palette-css <colors-file>\n\
         \tsigmaos-theme-set render <colors-file> <templates-dir> <out-dir>\n\
         \tsigmaos-theme-set --help",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("--help");
    match cmd {
        "-h" | "--help" | "help" => print_usage(),
        "default-css" => print!("{}", ThemeSpec::default_dark().to_css_vars()),
        "parse" => {
            let Some(path) = args.get(1) else {
                eprintln!("Usage: sigmaos-theme-set parse <file.theme>");
                process::exit(2);
            };
            let raw = fs::read_to_string(path).unwrap_or_else(|e| {
                eprintln!("Failed to read {path}: {e}");
                process::exit(1);
            });
            match ThemeSpec::parse(&raw) {
                Ok(spec) => println!("{}", spec.to_css_vars()),
                Err(err) => {
                    eprintln!("Parse error: {err}");
                    process::exit(1);
                }
            }
        }
        "apply" => {
            if args.len() < 3 {
                eprintln!("Usage: sigmaos-theme-set apply <file.theme> <target-dir>");
                process::exit(2);
            }
            let raw = fs::read_to_string(&args[1]).unwrap_or_else(|e| {
                eprintln!("Failed to read {}: {e}", args[1]);
                process::exit(1);
            });
            let spec = ThemeSpec::parse(&raw).unwrap_or_else(|e| {
                eprintln!("Invalid theme: {e}");
                process::exit(1);
            });
            if let Err(err) = spec.apply_to_dir(Path::new(&args[2])) {
                eprintln!("Apply failed: {err}");
                process::exit(1);
            }
            println!("Applied theme '{}' to {}", spec.name, args[2]);
        }
        "palette-css" => {
            let Some(path) = args.get(1) else {
                eprintln!("Usage: sigmaos-theme-set palette-css <colors-file>");
                process::exit(2);
            };
            let raw = fs::read_to_string(path).unwrap_or_else(|e| {
                eprintln!("Failed to read {path}: {e}");
                process::exit(1);
            });
            match PaletteSpec::parse(&raw) {
                Ok(palette) => print!("{}", palette.to_css_vars()),
                Err(err) => {
                    eprintln!("Palette error: {err}");
                    process::exit(1);
                }
            }
        }
        "render" => {
            if args.len() < 4 {
                eprintln!(
                    "Usage: sigmaos-theme-set render <colors-file> <templates-dir> <out-dir>"
                );
                process::exit(2);
            }
            let raw = fs::read_to_string(&args[1]).unwrap_or_else(|e| {
                eprintln!("Failed to read {}: {e}", args[1]);
                process::exit(1);
            });
            let palette = PaletteSpec::parse(&raw).unwrap_or_else(|e| {
                eprintln!("Invalid palette: {e}");
                process::exit(1);
            });
            match palette.render_dir(Path::new(&args[2]), Path::new(&args[3])) {
                Ok(n) => println!("Rendered {n} templates to {}", args[3]),
                Err(err) => {
                    eprintln!("Render failed: {err}");
                    process::exit(1);
                }
            }
        }
        other => {
            eprintln!("Unknown command: {other}");
            print_usage();
            process::exit(2);
        }
    }
}
