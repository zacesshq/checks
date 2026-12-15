use std::{env, io::IsTerminal, time::Duration};
use unicode_width::UnicodeWidthStr;
pub use zacess_contrast_core::Rgb;
use zacess_contrast_core::contrast_ratio;

#[derive(Clone, Copy)]
pub enum Status {
    Ok,
    Warn,
    Fail,
}

pub struct Palette {
    pub background: Rgb,
    pub ansi: [Rgb; 16],
}

pub struct Output {
    colour: bool,
    reader: bool,
    reduced: bool,
    width: usize,
    palette: Option<Palette>,
    last: Option<Duration>,
}

fn clean(value: &str) -> String {
    let mut text = String::with_capacity(value.len());
    for c in value.chars() {
        if c.is_control() {
            text.extend(c.escape_default())
        } else {
            text.push(c)
        }
    }
    text
}

// leave other options for the host command to parse
pub fn screen_reader_flag(arg: &str) -> Option<bool> {
    match arg {
        "--screen-reader" => Some(true),
        "--no-screen-reader" => Some(false),
        _ => None,
    }
}

impl Output {
    pub fn detect(stream: &impl IsTerminal, screen_reader: Option<bool>) -> Self {
        Self::from_env(stream.is_terminal(), screen_reader, |name| {
            env::var(name).ok()
        })
    }

    pub fn from_env(
        tty: bool,
        screen_reader: Option<bool>,
        get: impl Fn(&str) -> Option<String>,
    ) -> Self {
        let enabled = |key| matches!(get(key).as_deref(), Some("1" | "true" | "yes"));
        let reader = screen_reader.unwrap_or_else(|| enabled("ZACESS_SCREEN_READER"));
        let plain = !tty || reader || get("TERM").as_deref() == Some("dumb");
        let reduced = plain || enabled("REDUCE_MOTION");
        Self {
            colour: !plain && get("NO_COLOR").is_none_or(|s| s.is_empty()),
            reader: plain,
            reduced,
            width: get("COLUMNS").and_then(|s| s.parse().ok()).unwrap_or(80),
            palette: None,
            last: None,
        }
    }

    pub fn with_palette(mut self, palette: Palette) -> Self {
        self.palette = Some(palette);
        self
    }
    pub fn with_width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }

    fn label(&self, status: Status, word: &str) -> String {
        // never infer colours from slot names on an unknown theme
        if self.colour
            && let Some(p) = &self.palette
        {
            let slot = match status {
                Status::Ok => 2,
                Status::Warn => 3,
                Status::Fail => 1,
            };
            for i in [slot, slot + 8] {
                if contrast_ratio(p.ansi[i], p.background) >= 4.5 {
                    let code = if i < 8 { 30 + i } else { 90 + i - 8 };
                    return format!("\x1b[{code}m{word}\x1b[39m");
                }
            }
        }
        word.into()
    }

    pub fn status(&self, status: Status, message: &str) -> String {
        let word = match status {
            Status::Ok => "ok",
            Status::Warn => "warn",
            Status::Fail => "fail",
        };
        format!("{} {}", self.label(status, word), clean(message))
    }

    // preserve the established output for scripts that parse profile checks
    pub fn profile_result(&self, ok: bool) -> String {
        if ok {
            self.label(Status::Ok, "pass")
        } else {
            self.label(Status::Fail, "FAIL")
        }
    }

    pub fn error(&self, message: &str, action: &str) -> String {
        format!("{}\n{}", clean(message), clean(action))
    }

    pub fn progress(&mut self, elapsed: Duration, message: &str, done: bool) -> Option<String> {
        let gap = Duration::from_secs(if self.reduced { 5 } else { 1 });
        if !done && self.last.is_some_and(|t| elapsed.saturating_sub(t) < gap) {
            return None;
        }
        self.last = (!done).then_some(elapsed);
        Some(clean(message))
    }

    pub fn table(&self, headers: &[&str], rows: &[&[&str]]) -> Result<String, &'static str> {
        if headers.is_empty() || rows.iter().any(|row| row.len() != headers.len()) {
            return Err("Check the number of columns");
        }
        let grid: Vec<Vec<String>> = std::iter::once(headers)
            .chain(rows.iter().copied())
            .map(|r| r.iter().map(|s| clean(s)).collect())
            .collect();
        let widths: Vec<usize> = (0..headers.len())
            .map(|i| grid.iter().map(|row| row[i].width()).max().unwrap_or(0))
            .collect();
        if self.reader || widths.iter().sum::<usize>() + 2 * (headers.len() - 1) > self.width {
            return Ok(grid[1..]
                .iter()
                .map(|row| {
                    grid[0]
                        .iter()
                        .zip(row)
                        .map(|(key, val)| format!("{key}: {val}"))
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .collect::<Vec<_>>()
                .join("\n\n"));
        }
        Ok(grid
            .iter()
            .map(|row| {
                row.iter()
                    .zip(&widths)
                    .map(|(s, w)| format!("{}{}", s, " ".repeat(w - s.width())))
                    .collect::<Vec<_>>()
                    .join("  ")
                    .trim_end()
                    .to_string()
            })
            .collect::<Vec<_>>()
            .join("\n"))
    }
}
