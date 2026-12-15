use std::{env, fs, process::ExitCode};
use zacess_contrast::{Report, Rules, Status, colour::floor2, grade, parse};

const USAGE: &str =
    "zacess-contrast [--json|--sarif] [--level aa|aaa] [--config FILE] [--strict-ansi] FILE ...";

fn table(report: &Report) {
    println!("\n{}", report.scheme.escape_debug());
    println!(
        "{:<12} {:<41} {:<7} {:<7} {:>7} {:>6}  Measure",
        "Result", "Pair", "First", "Second", "Value", "Floor"
    );
    for c in &report.checks {
        let status = match c.status {
            Status::Pass => "pass",
            Status::Fail => "fail",
            Status::Advisory => "advisory",
            Status::NotChecked => "not checked",
        };
        let value = match c.value {
            Some(v) if c.measure == "ratio" => format!("{:.2}", floor2(v)),
            Some(v) => format!("{:.4}", (v * 10000.).floor() / 10000.),
            None => "-".into(),
        };
        println!(
            "{status:<12} {:<41} {:<7} {:<7} {value:>7} {:>6}  {}",
            c.pair,
            c.foreground.map(|v| v.hex()).unwrap_or_default(),
            c.background.map(|v| v.hex()).unwrap_or_default(),
            c.floor,
            c.measure
        );
    }
}

fn run() -> Result<bool, String> {
    let mut args = env::args().skip(1);
    let mut sarif = false;
    let mut log = zacess_sarif::Log::default();
    let (mut json, mut strict) = (false, false);
    let mut files = Vec::new();
    let mut rules = Rules::default();
    let mut level = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(false);
            }
            "--sarif" => sarif = true,
            "--json" => json = true,
            "--strict-ansi" => strict = true,
            "--level" => {
                level = Some(match args.next().as_deref() {
                    Some("aaa") => 7.,
                    Some("aa") => 4.5,
                    _ => return Err(USAGE.into()),
                })
            }
            "--config" => {
                let file = args.next().ok_or(USAGE)?;
                let bytes = fs::read(file).map_err(|e| e.to_string())?;
                rules = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
                rules.validate()?;
            }
            "--" => {
                files.extend(args);
                break;
            }
            _ if arg.starts_with('-') => return Err(USAGE.into()),
            _ => files.push(arg),
        }
    }
    if (sarif && json) || files.is_empty() {
        return Err(USAGE.into());
    }
    if let Some(floor) = level {
        rules.text = floor;
    }
    rules.strict_ansi |= strict;
    let mut reports = Vec::new();
    for file in files {
        let bytes = fs::read(&file).map_err(|e| format!("{file}: {e}"))?;
        for scheme in parse(&file, &bytes).map_err(|e| format!("{file}: {e}"))? {
            let report = grade(&scheme, &rules)?;
            if sarif {
                for c in &report.checks {
                    let (id, level) = match c.status {
                        Status::Pass => continue,
                        Status::Fail => ("contrast.required", "error"),
                        Status::Advisory => ("contrast.advisory", "warning"),
                        Status::NotChecked => ("contrast.unchecked", "note"),
                    };
                    let measured = c
                        .value
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "not checked".into());
                    log.add(
                        id,
                        level,
                        &file,
                        format!(
                            "{} / {} ({} {}, floor {})",
                            report.scheme, c.pair, c.measure, measured, c.floor
                        ),
                    );
                }
            }
            reports.push(report);
        }
    }
    if sarif {
        log.print("zacess-contrast");
    } else if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&reports).map_err(|e| e.to_string())?
        )
    } else {
        for report in &reports {
            table(report);
        }
    }
    Ok(reports.iter().any(Report::failed))
}

fn main() -> ExitCode {
    match run() {
        Ok(failed) => ExitCode::from(u8::from(failed)),
        Err(e) => {
            eprintln!("{}", e.escape_debug());
            ExitCode::from(2)
        }
    }
}
