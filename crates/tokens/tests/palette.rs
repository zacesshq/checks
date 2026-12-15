use std::process::Command;
use zacess_contrast_core::{Rgb, contrast_ratio};
use zacess_tokengen::generate;

fn brand() -> [Rgb; 3] {
    ["#111111", "#ffffff", "#ffd400"].map(|v| v.parse().unwrap())
}

#[test]
fn every_entry_uses_the_emitted_srgb_value() {
    let (tokens, proof) = generate(brand(), 7., true).unwrap();
    assert_eq!(tokens.scales.len(), 33);
    for pair in &proof {
        let mode = &tokens.modes[&pair.mode];
        let foreground = mode
            .colours
            .get(&pair.foreground)
            .or_else(|| tokens.scales.get(&pair.foreground))
            .unwrap();
        let measured = contrast_ratio(*foreground, mode.colours[&pair.background]);
        assert_eq!(measured, pair.ratio);
        assert!(measured >= pair.floor);
        assert!(!matches!(pair.background.as_str(), "rule" | "line"));
    }
    for (name, mode) in &tokens.modes {
        for (key, colour) in &tokens.scales {
            for bg in ["bg", "band", "mark", "ink", "paper"] {
                let allowed = proof
                    .iter()
                    .any(|r| r.mode == *name && r.foreground == *key && r.background == bg);
                assert_eq!(
                    allowed,
                    contrast_ratio(*colour, mode.colours[bg]) >= mode.text_floor
                );
            }
        }
    }
}

#[test]
fn a_broken_link_fails_before_css_is_returned() {
    let (mut tokens, _) = generate(brand(), 7., true).unwrap();
    let light = &mut tokens.modes.get_mut("light").unwrap().colours;
    light.insert("link".into(), Rgb::WHITE);
    assert!(tokens.css().unwrap_err().contains("light link on bg"));
}

#[test]
fn independent_inputs_and_custom_floors() {
    let seeds = ["#8420aa", "#ffee88", "#ffa020"].map(|s| s.parse().unwrap());
    let (tokens, proof) = generate(seeds, 5.25, false).unwrap();
    assert_ne!(
        tokens.scales,
        generate(brand(), 5.25, false).unwrap().0.scales
    );
    assert_eq!(tokens.modes["high-contrast"].text_floor, 7.);
    assert!(
        proof
            .iter()
            .filter(|p| p.foreground != "focus")
            .all(|p| p.ratio >= 5.25)
    );
    assert!(tokens.css().unwrap().contains("prefers-color-scheme: dark"));
    assert_eq!(
        tokens.css().unwrap(),
        generate(seeds, 5.25, false).unwrap().0.css().unwrap()
    );
    for floor in [0., 22., f64::NAN] {
        assert!(generate(brand(), floor, false).is_err())
    }
    assert!(generate(brand(), 21., true).is_err());
}

#[test]
fn flags_seeds_that_cannot_be_distinguished_by_hue() {
    let (tokens, _) = generate([Rgb::BLACK, Rgb::WHITE, Rgb::WHITE], 4.5, false).unwrap();
    assert_eq!(tokens.advisories.len(), 3);
}

#[test]
fn command_refuses_bad_colours_and_unproven_combinations() {
    for mark in ["#111111", "bad"] {
        let result = Command::new(env!("CARGO_BIN_EXE_zacess-tokengen"))
            .args([
                "#111111", "#ffffff", mark, "--preset", "zacess", "--out", "unused",
            ])
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert!(!std::path::Path::new("unused").exists());
    }
}
