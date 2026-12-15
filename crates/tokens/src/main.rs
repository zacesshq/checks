use std::{env, fs, path::PathBuf, process::ExitCode};
use zacess_contrast_core::Rgb;
use zacess_tokengen::generate;

const USAGE: &str = "zacess-tokengen INK PAPER MARK --out DIR [--target RATIO] [--preset zacess] [--check] [--sarif]";

fn run(log: &mut zacess_sarif::Log, sarif: bool, source: &mut String) -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut colours = Vec::new();
    let mut path = None;
    let mut floor = None;
    let mut site = false;
    let mut check = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            "--sarif" => (),
            "--check" => check = true,
            "--out" => path = Some(PathBuf::from(args.next().ok_or(USAGE)?)),
            "--target" => {
                floor = Some(
                    args.next()
                        .ok_or(USAGE)?
                        .parse::<f64>()
                        .map_err(|_| USAGE)?,
                )
            }
            "--preset" if args.next().as_deref() == Some("zacess") => site = true,
            _ => colours.push(arg.parse::<Rgb>().map_err(|_| USAGE)?),
        }
    }
    let dest = path.ok_or(USAGE)?;
    *source = dest.join("tokens.css").display().to_string();
    let (tokens, pairs) = generate(
        colours.try_into().map_err(|_| USAGE)?,
        floor.unwrap_or(if site { 7. } else { 4.5 }),
        site,
    )?;
    let outputs = [
        ("tokens.css", tokens.css()?),
        (
            "tokens.json",
            serde_json::to_string_pretty(&tokens).map_err(|e| e.to_string())? + "\n",
        ),
        (
            "pairs.json",
            serde_json::to_string_pretty(&pairs).map_err(|e| e.to_string())? + "\n",
        ),
    ];
    if !check {
        fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    }
    for (name, content) in outputs {
        let file = dest.join(name);
        if check {
            if !fs::read_to_string(&file).is_ok_and(|actual| actual == content) {
                *source = file.display().to_string();
                return Err(format!(
                    "{name} is missing or differs from the verified output"
                ));
            }
        } else {
            fs::write(file, content).map_err(|e| e.to_string())?;
        }
    }
    if sarif {
        for warning in &tokens.advisories {
            log.add(
                "tokens.simulation",
                "warning",
                source,
                format!(
                    "Check {} and {} under {}. Distance {}",
                    warning.first, warning.second, warning.simulation, warning.distance
                ),
            );
        }
        return Ok(());
    }
    println!(
        "{} verified pairs across {} modes",
        pairs.len(),
        tokens.modes.len()
    );
    for warning in &tokens.advisories {
        println!(
            "Check {} and {} under {}. Distance {:.4}",
            warning.first, warning.second, warning.simulation, warning.distance
        );
    }
    Ok(())
}
fn main() -> ExitCode {
    let sarif = env::args().any(|v| v == "--sarif");
    let mut log = zacess_sarif::Log::default();
    let mut source = String::from("tokens.css");
    let result = run(&mut log, sarif, &mut source);
    if sarif {
        if let Err(e) = &result {
            log.add("tokens.invalid", "error", &source, e.clone());
        }
        log.print("zacess-tokengen");
    }
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}", e.escape_debug());
            ExitCode::FAILURE
        }
    }
}
