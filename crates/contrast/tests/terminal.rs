use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::Command;
use zacess_contrast::{Rules, Status, colour::Rgb, grade, parse};

const WINDOWS: &[u8] = include_bytes!("../../../fixtures/zacess.json");
const CONFIG: &str = include_str!("../../../fixtures/rules.json");

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

#[test]
fn generated_schemes_agree_on_all_sixteen_slots() {
    let rules: Rules = serde_json::from_str(CONFIG).unwrap();
    let schemes = parse("zacess.json", WINDOWS).unwrap();
    assert_eq!(schemes.len(), 10);
    for scheme in schemes {
        let file = format!("{}.itermcolors", scheme.name);
        let plist = parse(&file, &std::fs::read(fixtures().join(&file)).unwrap())
            .unwrap()
            .remove(0);
        assert_eq!(scheme.ansi, plist.ansi);
        assert_eq!(scheme.background, plist.background);
        for item in [&scheme, &plist] {
            let report = grade(item, &rules).unwrap();
            assert_eq!(report.checks.len(), 39);
            assert!(!report.failed(), "{}", item.name);
            assert!(report.checks[..4].iter().all(|c| c.status == Status::Pass));
            assert!(report.checks[5..21].iter().all(|c| c.value.is_some()));
        }
    }
}

#[test]
fn dim_slots_keep_the_floor_and_bright_colours_follow_the_level() {
    let mut rules: Rules = serde_json::from_str(CONFIG).unwrap();
    rules.text = 7.;
    let schemes = parse("test.json", WINDOWS).unwrap();
    let light = grade(&schemes[0], &rules).unwrap();
    assert_eq!(light.checks[6].floor, 4.5);
    assert_eq!(light.checks[14].floor, 4.5);
    assert_eq!(light.checks[12].status, Status::Advisory);
    assert_eq!(light.checks[20].status, Status::Advisory);
    let dark = grade(&schemes[1], &rules).unwrap();
    assert_eq!(dark.checks[14].floor, 7.);
    assert_eq!(dark.checks[3].floor, 3.);
    assert_eq!(dark.checks[5].status, Status::Advisory);
    assert_eq!(dark.checks[13].status, Status::Advisory);
}

fn sample() -> Value {
    serde_json::from_slice::<Value>(WINDOWS).unwrap()["schemes"][0].take()
}

#[test]
fn translucent_backgrounds_and_missing_roles_are_not_guessed() {
    for (key, value) in [
        ("opacity", json!(75)),
        ("backgroundImage", json!("wallpaper")),
        ("background", json!("#40ffffff")),
    ] {
        let mut input = sample();
        input[key] = value;
        input.as_object_mut().unwrap().remove("selectionBackground");
        let scheme = parse("a.json", &serde_json::to_vec(&input).unwrap())
            .unwrap()
            .remove(0);
        let report = grade(&scheme, &Rules::default()).unwrap();
        assert!(
            report.checks[..21]
                .iter()
                .all(|c| c.status == Status::NotChecked && c.value.is_none())
        );
    }
    let mut plist = plist::Value::from_file(fixtures().join("Zacess Light.itermcolors")).unwrap();
    plist
        .as_dictionary_mut()
        .unwrap()
        .get_mut("Background Color")
        .unwrap()
        .as_dictionary_mut()
        .unwrap()
        .insert("Alpha Component".into(), 0.7.into());
    let mut bytes = vec![];
    plist.to_writer_binary(&mut bytes).unwrap();
    assert_eq!(
        parse("sample.itermcolors", &bytes).unwrap()[0].background,
        None
    );
}

#[test]
fn checks_the_actual_surfaces_and_unrounded_boundary() {
    let mut scheme = parse("a", WINDOWS).unwrap().remove(0);
    scheme.foreground = Some(Rgb::new(119, 119, 119));
    scheme.selected = scheme.selection;
    scheme.cursor_text = scheme.cursor;
    scheme.dim = scheme.background;
    scheme.ansi[1] = scheme.ansi[2];
    let r = grade(&scheme, &Rules::default()).unwrap();
    for i in [0, 1, 2, 4] {
        assert_eq!(r.checks[i].status, Status::Fail)
    }
    assert_eq!(r.checks[3].status, Status::Pass);
    assert!(
        r.checks[21..24]
            .iter()
            .all(|c| c.status == Status::Advisory && c.value == Some(0.))
    );
    let custom = Rules {
        text: 4.,
        non_text: 20.,
        ..Default::default()
    };
    let r = grade(&scheme, &custom).unwrap();
    assert_eq!(r.checks[0].status, Status::Pass);
    assert_eq!(r.checks[3].status, Status::Fail);
}

#[test]
fn malformed_inputs_never_pass() {
    for bytes in [b"{}".as_slice(), b"[]", br#"{"schemes":[]}"#, b"not json"] {
        assert!(parse("x.json", bytes).is_err());
        assert!(parse("x.itermcolors", bytes).is_err());
    }
    for config in [
        r#"{"text":0}"#,
        r#"{"non_text":22}"#,
        r#"{"dim_slots":{"X":[16]}}"#,
    ] {
        assert!(
            serde_json::from_str::<Rules>(config)
                .unwrap()
                .validate()
                .is_err()
        );
    }
}

#[test]
fn exit_codes_and_output_are_stable() {
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_zacess-contrast"))
            .current_dir(fixtures())
            .args(args)
            .output()
            .unwrap()
    };
    let plain = run(&["zacess.json"]);
    assert_eq!(plain.status.code(), Some(0));
    let text = String::from_utf8(plain.stdout).unwrap();
    assert!(text.contains("advisory") && text.contains("not checked") && !text.contains('\x1b'));
    let strict = run(&["--json", "--strict-ansi", "zacess.json"]);
    assert_eq!(strict.status.code(), Some(1));
    let reports: Value = serde_json::from_slice(&strict.stdout).unwrap();
    assert_eq!(reports[6]["checks"][5]["value"], 1.);
    assert_eq!(reports[6]["checks"][5]["status"], "fail");
    for args in [&["rules.json"][..], &["--bad"], &["--level", "bad"], &[]] {
        assert_eq!(run(args).status.code(), Some(2));
    }
}
