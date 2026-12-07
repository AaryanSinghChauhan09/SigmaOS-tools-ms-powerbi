//! SigmaOS-tools-ms-powerbi — DAX measure spec CLI.
//!
//! Spec file lines:
//!   dataset <name...>                     dataset name (rest of line)
//!   measure <table>|<name>|<expr>[|<fmt>]  DAX measure (| separated;
//!                                         expression may not contain |)
//! Prints each measure's dax_definition().

use std::io::Write;
use std::process::ExitCode;
use tools_ms_powerbi::{DaxMeasure, PbiDataset};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 || args[0] != "dataset" {
        eprintln!("usage: ms-powerbi dataset <spec-file>");
        return ExitCode::from(2);
    }
    let text = match std::fs::read_to_string(&args[1]) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error reading {}: {e}", args[1]);
            return ExitCode::FAILURE;
        }
    };
    let mut ds = PbiDataset::default();
    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let err = |m: &str| {
            eprintln!("{}:{}: {m}", args[1], lineno + 1);
            ExitCode::FAILURE
        };
        if let Some(rest) = line.strip_prefix("dataset ") {
            ds.name = rest.trim().to_string();
            continue;
        }
        let Some(rest) = line.strip_prefix("measure ") else {
            return err("expected 'dataset <name>' or 'measure <table>|<name>|<expr>[|<fmt>]'");
        };
        let parts: Vec<&str> = rest.split('|').collect();
        if parts.len() < 3 || parts.len() > 4 {
            return err("measure needs table|name|expr or table|name|expr|format");
        }
        let (table, name, expr) = (parts[0].trim(), parts[1].trim(), parts[2].trim());
        if table.is_empty() || name.is_empty() || expr.is_empty() {
            return err("empty table, name, or expression");
        }
        let mut m = DaxMeasure::new(table, name, expr);
        if let Some(f) = parts.get(3) {
            m = m.with_format(f.trim());
        }
        ds.add_measure(m);
    }
    let out = std::io::stdout();
    let mut w = out.lock();
    writeln!(w, "dataset '{}' measures={}", ds.name, ds.measure_count()).ok();
    let mut names: Vec<&String> = ds.measures.keys().collect();
    names.sort();
    for n in names {
        writeln!(w, "  {}", ds.get_measure(n).unwrap().dax_definition()).ok();
    }
    ExitCode::SUCCESS
}
