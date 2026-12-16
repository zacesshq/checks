use std::{fs, path::Path};
use zacess_contrast::{Rules, Scheme, Status, colour::Rgb, grade, parse};

fn sample(name: &str, extension: &str) -> Scheme {
    let file = format!("{name}.{extension}");
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/terminals")
        .join(&file);
    let data = fs::read(path).unwrap();
    parse(&file, &data).unwrap().remove(0)
}

#[test]
fn all_four_terminals_agree_on_shared_pairs_and_scores() {
    for label in ["zacess", "nord", "tomorrow"] {
        let kitty = sample(label, "kitty.conf");
        let rules = Rules::default();
        let expected = grade(&kitty, &rules).unwrap();
        for ext in ["alacritty.toml", "ghostty", "wezterm.toml"] {
            let other = sample(label, ext);
            let actual = grade(&other, &rules).unwrap();
            assert_eq!(kitty.ansi, other.ansi);
            for check in &expected.checks {
                let found = actual.checks.iter().find(|c| c.pair == check.pair).unwrap();
                assert_eq!(
                    (
                        found.foreground,
                        found.background,
                        &found.status,
                        found.value
                    ),
                    (
                        check.foreground,
                        check.background,
                        &check.status,
                        check.value
                    ),
                    "{label} {ext} {}",
                    check.pair
                );
            }
            assert_eq!(expected.failed(), actual.failed());
        }
    }
}

#[test]
fn base16_and_base24_follow_the_terminal_mapping() {
    for label in ["zacess", "nord", "tomorrow"] {
        let base = sample(label, "base16.yaml");
        let extended = sample(label, "base24.yaml");
        let source = sample(label, "kitty.conf");
        for palette in [&base, &extended] {
            assert_eq!(palette.foreground, source.foreground);
            assert_eq!(palette.background, source.background);
            assert_eq!(palette.selection, source.selection);
            assert_eq!(palette.cursor, source.foreground);
            assert_eq!(palette.ansi[1..7], source.ansi[1..7]);
            let report = grade(palette, &Rules::default()).unwrap();
            assert_eq!(report.checks[1].status, Status::NotChecked);
            assert_eq!(report.checks[2].status, Status::NotChecked);
        }
        assert_eq!(base.ansi[9..15], base.ansi[1..7]);
        assert_eq!(extended.ansi[9..15], source.ansi[9..15]);
    }
}

#[test]
fn explicit_cell_references_and_missing_ink_are_distinct() {
    let fg = Some(Rgb::WHITE);
    let bg = Some(Rgb::BLACK);
    for (name, text) in [
        (
            "a.toml",
            "[colors.primary]\nforeground='#ffffff'\nbackground='#000000'\n[colors.cursor]\ntext='CellBackground'\ncursor='CellForeground'",
        ),
        (
            "kitty.conf",
            "foreground #ffffff\nbackground #000000\ncursor none\ncursor_text_color #ffffff",
        ),
        (
            "ghostty",
            "foreground=ffffff\nbackground=000000\ncursor-color=cell-foreground\ncursor-text=cell-background",
        ),
        (
            "w.toml",
            "force_reverse_video_cursor=true\n[colors]\nforeground='#ffffff'\nbackground='#000000'",
        ),
    ] {
        let scheme = parse(name, text.as_bytes()).unwrap().remove(0);
        assert_eq!((scheme.cursor, scheme.cursor_text), (fg, bg));
        assert_eq!(scheme.selection, None);
        assert_eq!(scheme.selected, None);
        assert_eq!(scheme.ansi, [None; 16]);
    }
    let scheme = parse(
        "kitty.conf",
        b"foreground #ffffff\nbackground #000000\nselection_background none\nselection_foreground none",
    ).unwrap().remove(0);
    assert_eq!((scheme.selection, scheme.selected), (fg, bg));
}

#[test]
fn invalid_input_has_context_and_limits() {
    for (name, text) in [
        (
            "a.toml",
            "[colors.primary]\nforeground='no'\nbackground='#ffffff'",
        ),
        ("w.toml", "[colors]\nbackground='#ffffff'\nansi=['#000000']"),
        ("kitty.conf", "foreground #dddddd\nbackground missing"),
        ("ghostty", "foreground=ffffff\npalette=999=ffffff"),
        (
            "a.yml",
            "system: base16\npalette: &anchor {base00: '000000'}\nother: *anchor",
        ),
        ("a.yaml", "palette:\n  base00:\n    nested: black"),
        ("a.yaml", "palette: {base00: '010101', base00: '020202'}"),
        ("a.yaml", "a: [1,2]"),
    ] {
        let error = parse(name, text.as_bytes()).unwrap_err();
        assert!(error.contains("line "), "{name}: {error}");
    }
    for name in ["a.yml", "a.toml", "kitty.conf", "ghostty"] {
        assert!(parse(name, &vec![b' '; 8 * 1024 * 1024 + 1]).is_err());
        assert!(parse(name, b"\xff").is_err());
    }
    assert!(
        parse("a.yml", &vec![b' '; 256 * 1024 + 1])
            .unwrap_err()
            .contains("256 KiB")
    );
    assert!(
        parse("a.yml", b"base00: '000000'")
            .unwrap_err()
            .contains("missing base01")
    );
    assert!(
        parse("a.toml", b"[colors.primary]\nforeground='#112233'")
            .unwrap_err()
            .contains("missing")
    );
    assert!(
        parse(
            "kitty.conf",
            b"foreground #ffffff\nbackground #000000\nbackground_opacity 0.4"
        )
        .unwrap()[0]
            .background
            .is_none()
    );
}

#[test]
fn selection_uses_the_specified_cell_or_remains_unmeasured() {
    for (name, text) in [
        (
            "a.toml",
            "[colors.primary]\nforeground='ffffff'\nbackground='000000'\n[colors.selection]\ntext='CellForeground'\nbackground='CellBackground'",
        ),
        (
            "kitty.conf",
            "foreground #ffffff\nbackground #000000\nselection_foreground none\nselection_background #000000",
        ),
        (
            "ghostty",
            "foreground=ffffff\nbackground=000000\nselection-foreground=cell-foreground\nselection-background=cell-background",
        ),
        (
            "w.toml",
            "[colors]\nforeground='ffffff'\nbackground='000000'\nselection_fg='none'\nselection_bg='000000'",
        ),
    ] {
        let scheme = parse(name, text.as_bytes()).unwrap().remove(0);
        assert_eq!(
            (scheme.selected, scheme.selection),
            (Some(Rgb::WHITE), Some(Rgb::BLACK))
        );
    }
    let scheme = parse("w.toml", b"[colors]\nforeground='ffffff'\nbackground='000000'\nselection_fg='none'\nselection_bg='rgba(1,2,3,0.5)'").unwrap().remove(0);
    assert_eq!(scheme.selection, None);
}

#[test]
fn yaml_accepts_flat_slots_but_bounds_work_before_grading() {
    let flat = (0..16)
        .map(|i| format!("base{i:02X}: '123abc'\n"))
        .collect::<String>();
    assert!(parse("flat.yml", flat.as_bytes()).is_ok());
    let many = (0..130)
        .map(|i| format!("field{i}: value\n"))
        .collect::<String>();
    assert!(
        parse("many.yml", many.as_bytes())
            .unwrap_err()
            .contains("256 YAML events")
    );
    for invalid in [
        "---\na: b",
        "other: *missing",
        "other: !colour red",
        "palette: {base00: {key: value}}",
    ] {
        assert!(parse("bad.yaml", format!("{flat}{invalid}").as_bytes()).is_err());
    }
    let long_line = format!("name: A\n#{}", "x".repeat(4096));
    assert!(
        parse("long.yml", long_line.as_bytes())
            .unwrap_err()
            .contains("line 2")
    );
}

#[test]
fn alacritty_accepts_both_spellings_of_a_colour() {
    let spell = |mark: &str| {
        let text =
            format!("[colors.primary]\nforeground='{mark}f8f8f2'\nbackground='{mark}282a36'");
        let scheme = parse("a.toml", text.as_bytes()).unwrap().remove(0);
        (scheme.foreground, scheme.background)
    };
    assert_eq!(spell("0x"), spell("#"));
}

#[test]
fn toml_errors_point_to_the_matching_table() {
    let data = b"[colors.primary]\nbackground='000000'\nforeground='ffffff'\n[colors.selection]\nbackground='wrong'";
    let message = parse("dark.toml", data).unwrap_err();
    assert!(message.contains("line 5"), "{message}");
}
