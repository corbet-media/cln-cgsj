//! The `cgsj` command line: `run` and `declaration` via `cgs::cli`, root store/workflow
//! commands via `cgs::cli::run_root`, and `schema` for `journey.funnel`.

#![forbid(unsafe_code)]

use std::path::Path;
use std::process::ExitCode;

use cgsj::generator::Journey;

fn print_usage() {
    eprintln!(
        "usage: cgsj <command> [options]

generator commands:
  declaration
  run --order <file> --store <dir> --door <cds or bundle>
  schema [--write | --check | <kind>]

store & workflow commands (forwarded to cgs):
  info | read | list | find | parts | note | offer | pick | plan | send | approve | manifest | reasons | propose | conform"
    );
}

fn reject_symlink(path: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => {
            Err(format!("{}: refusing to follow symlink", path.display()))
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["-h"] | ["--help"] | ["help"] => {
            print_usage();
            ExitCode::SUCCESS
        }
        ["schema", "--write"] => {
            let schema_dir = Path::new("schema");
            if let Err(msg) = reject_symlink(schema_dir) {
                eprintln!("{msg}");
                return ExitCode::FAILURE;
            }
            if let Err(e) = std::fs::create_dir_all(schema_dir) {
                eprintln!("schema: {e}");
                return ExitCode::FAILURE;
            }
            for (name, text) in cgsj::brief::schema_files() {
                let path = schema_dir.join(name);
                if let Err(msg) = reject_symlink(&path) {
                    eprintln!("{msg}");
                    return ExitCode::FAILURE;
                }
                if let Err(e) = std::fs::write(&path, text) {
                    eprintln!("{}: {e}", path.display());
                    return ExitCode::FAILURE;
                }
            }
            ExitCode::SUCCESS
        }
        ["schema", "--check"] => {
            let schema_dir = Path::new("schema");
            if let Err(msg) = reject_symlink(schema_dir) {
                eprintln!("{msg}");
                return ExitCode::FAILURE;
            }
            for (name, expected) in cgsj::brief::schema_files() {
                let path = schema_dir.join(name);
                if let Err(msg) = reject_symlink(&path) {
                    eprintln!("{msg}");
                    return ExitCode::FAILURE;
                }
                match std::fs::read_to_string(&path) {
                    Ok(actual) if actual == expected => {}
                    Ok(_) => {
                        eprintln!("stale schema: {}", path.display());
                        return ExitCode::from(3);
                    }
                    Err(e) => {
                        eprintln!("{}: {e}", path.display());
                        return ExitCode::FAILURE;
                    }
                }
            }
            ExitCode::SUCCESS
        }
        ["schema", kind] => match cgsj::brief::schema_for(kind) {
            Ok(val) => {
                println!("{val:#}");
                ExitCode::SUCCESS
            }
            Err(r) => {
                eprintln!("{}", serde_json::to_string(&r).unwrap_or(r.reason));
                ExitCode::FAILURE
            }
        },
        [
            "info" | "read" | "list" | "find" | "parts" | "note" | "offer" | "pick" | "plan"
            | "send" | "approve" | "manifest" | "reasons" | "propose" | "conform",
            ..,
        ] => ExitCode::from(cgs::cli::run_root(
            &args,
            &mut std::io::stdout(),
            &mut std::io::stderr(),
        )),
        _ => cgs::cli::main(Journey),
    }
}
