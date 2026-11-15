//! Export a project file without opening the app.
//!
//!   cargo run -p panelboss-core --example export -- panel.json [out-dir]
//!
//! Writes `<name>.svg`, `<name>.dxf` and `<name>.stp` next to the project, or
//! into `out-dir`, and prints the design-rule check results.

use std::path::PathBuf;
use std::{env, fs, process};

use panelboss_core::checks::{check, Severity};
use panelboss_core::export::iso8601_utc_now;
use panelboss_core::{export_dxf, export_stp, export_svg, Panel};

fn main() {
    let mut args = env::args_os().skip(1);
    let Some(input) = args.next().map(PathBuf::from) else {
        eprintln!("usage: export <panel.json> [out-dir]");
        process::exit(2);
    };
    let out_dir = args
        .next()
        .map(PathBuf::from)
        .or_else(|| input.parent().map(PathBuf::from))
        .unwrap_or_default();

    let json = fs::read_to_string(&input)
        .unwrap_or_else(|e| fail(&format!("cannot read {}: {e}", input.display())));
    let panel: Panel =
        serde_json::from_str(&json).unwrap_or_else(|e| fail(&format!("invalid project file: {e}")));

    let name = input.file_stem().unwrap_or_default().to_string_lossy();
    let outputs = [
        ("svg", export_svg(&panel)),
        ("dxf", export_dxf(&panel)),
        ("stp", export_stp(&panel, &iso8601_utc_now())),
    ];
    for (ext, contents) in outputs {
        let path = out_dir.join(format!("{name}.{ext}"));
        fs::write(&path, contents)
            .unwrap_or_else(|e| fail(&format!("cannot write {}: {e}", path.display())));
        println!("wrote {}", path.display());
    }

    for issue in check(&panel) {
        let tag = match issue.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "note",
        };
        println!("{tag}: {}", issue.message);
    }
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    process::exit(1);
}
