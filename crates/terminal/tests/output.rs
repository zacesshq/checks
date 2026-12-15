use std::time::Duration;
use zacess_terminal::{Output, Palette, Rgb, Status};

fn output(tty: bool, reader: Option<bool>, env: &[(&str, &str)]) -> Output {
    let mut ansi = [Rgb::BLACK; 16];
    ansi[10] = Rgb::WHITE;
    Output::from_env(tty, reader, |key| {
        env.iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.to_string())
    })
    .with_palette(Palette {
        ansi,
        background: Rgb::BLACK,
    })
}
#[test]
fn environment_and_explicit_preferences() {
    for out in [
        output(false, None, &[]),
        output(true, Some(true), &[]),
        output(true, None, &[("NO_COLOR", "1")]),
        output(true, None, &[("TERM", "dumb")]),
        output(true, None, &[("ZACESS_SCREEN_READER", "1")]),
    ] {
        assert_eq!(out.status(Status::Ok, "ready"), "ok ready");
    }
    let out = output(true, None, &[]);
    assert_eq!(out.status(Status::Ok, "done"), "\x1b[92mok\x1b[39m done");
    assert_eq!(out.status(Status::Fail, "missing"), "fail missing");
    assert_eq!(out.status(Status::Warn, "low"), "warn low");
    assert_eq!(
        out.error("Missing file", "Choose a path"),
        "Missing file\nChoose a path"
    );
    assert!(!out.status(Status::Fail, "\x1b[31mx\r").contains('\x1b'));
}
#[test]
fn slow_lines_keep_first_and_last() {
    for mut out in [
        output(true, Some(true), &[]),
        output(true, None, &[("REDUCE_MOTION", "1")]),
    ] {
        let at = Duration::from_secs;
        assert_eq!(
            out.progress(at(0), "start", false).as_deref(),
            Some("start")
        );
        assert!(out.progress(at(3), "wait", false).is_none());
        assert!(out.progress(at(5), "half", false).is_some());
        assert_eq!(out.progress(at(5), "done", true).as_deref(), Some("done"));
    }
}
#[test]
fn columns_use_display_width_and_keep_every_label() {
    let headers = ["Key", "Value"];
    let rows: &[&[&str]] = &[&["東京", "7"]];
    let table = |out: Output| out.table(&headers, rows).unwrap();
    assert_eq!(table(output(true, None, &[])), "Key   Value\n東京  7");
    for out in [
        output(true, Some(true), &[]),
        output(true, None, &[]).with_width(10),
    ] {
        assert_eq!(table(out), "Key: 東京\nValue: 7");
    }
    assert!(
        output(false, None, &[])
            .table(&headers, &[&["one"]])
            .is_err()
    );
}

#[test]
fn explicit_off_beats_the_reader_setting() {
    let out = output(true, Some(false), &[("ZACESS_SCREEN_READER", "1")]);
    assert_eq!(out.table(&["Name"], &[&["A"]]).unwrap(), "Name\nA");
}

#[test]
fn command_flags_override_the_setting_for_one_run() {
    use zacess_terminal::screen_reader_flag;
    for (setting, expected) in [
        (None, false),
        (Some("0"), false),
        (Some("1"), true),
        (Some("true"), true),
        (Some("yes"), true),
        (Some(""), false),
        (Some("other"), false),
    ] {
        for (arg, reader) in [
            ("check", expected),
            ("--screen-reader", true),
            ("--no-screen-reader", false),
        ] {
            let mut out = Output::from_env(true, screen_reader_flag(arg), |key| {
                if key == "ZACESS_SCREEN_READER" {
                    setting.map(String::from)
                } else {
                    None
                }
            });
            let line = out.table(&["Name"], &[&["A"]]).unwrap();
            assert_eq!(
                line,
                if reader { "Name: A" } else { "Name\nA" },
                "{setting:?} {arg}"
            );
            out.progress(Duration::ZERO, "start", false);
            assert_eq!(
                out.progress(Duration::from_secs(1), "next", false)
                    .is_none(),
                reader
            );
        }
    }
}
