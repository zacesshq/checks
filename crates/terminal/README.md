# Accessible terminal output

```rust
use zacess_terminal::{Output, Status, screen_reader_flag};

let flag = std::env::args().skip(1).take_while(|a| a != "--")
    .filter_map(|a| screen_reader_flag(&a)).last();
let output = Output::detect(&std::io::stdout(), flag);
println!("{}", output.status(Status::Ok, "Checked 10 profiles"));
println!("{}", output.error("The file is missing.", "Choose an existing profile."));
```

## Choose screen reader mode

Set `ZACESS_SCREEN_READER=1` to enable it across commands. With no flag we use the
setting. An unset variable or `0` leaves it off. We also accept `yes` and `true`.
For a single command `--screen-reader` enables the mode and `--no-screen-reader`
disables it. The flag always wins. The example uses the last flag before `--`.
With a command parser pass `Some(true)`, `Some(false)` or `None` for an omitted flag.
Disabling this mode leaves pipe handling, `TERM=dumb`, `NO_COLOR` and reduced motion intact.

## Five rules for output

1. Give every result a word. We use `ok`, `warn` and `fail`. The Profile adapter keeps
   the existing `pass` and `FAIL` tokens. State an error before the recovery step.
2. Check the stream you write to. Pipes, `TERM=dumb` and a non-empty `NO_COLOR`
   disable colour. We escape embedded control characters in messages.
3. Only use a known palette. Pass the current background and 16 ANSI slots in
   `with_palette(Palette { background, ansi })` if your host knows them. We check the
   normal and bright status slots against that background at 4.5:1 using Profile's
   contrast maths. We use plain words when the palette is unknown or both slots fail.
   We send no terminal queries and never change the palette.
4. Let the reader choose. Pass your screen reader flag to `detect` or set
   `ZACESS_SCREEN_READER=1`. We use plain labelled fields and progress lines.
   Send elapsed time from the start to `progress` and print each returned line once.
   We allow a line every five seconds in this mode or with `REDUCE_MOTION=1`.
   The normal interval is one second. The last line always prints. No mode redraws.
5. Keep tables readable. `table(&["Name", "Result"], &[&["Dark", "pass"]])`
   checks display widths and switches to one labelled field per line for narrow
   output. Supply measured columns with `with_width`. Otherwise we read `COLUMNS`
   and fall back to 80.

From the workspace run `cargo test -p zacess-terminal`. To compare with a local Profile
checkout, run `python3 scripts/profile-proof.py ../zacess-profile`. The test uses a
temporary source copy and compares both streams and exit status for each starter profile.
