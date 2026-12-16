pub use zacess_contrast_core as colour;
mod read;
mod terminal;
use colour::{Deficiency, Rgb, contrast_ratio, simulated_distance};
pub use read::parse;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const ANSI: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "purple",
    "cyan",
    "white",
    "brightBlack",
    "brightRed",
    "brightGreen",
    "brightYellow",
    "brightBlue",
    "brightPurple",
    "brightCyan",
    "brightWhite",
];

#[derive(Debug)]
pub struct Scheme {
    pub name: String,
    pub foreground: Option<Rgb>,
    pub background: Option<Rgb>,
    pub ansi: [Option<Rgb>; 16],
    pub selection: Option<Rgb>,
    pub selected: Option<Rgb>,
    pub cursor: Option<Rgb>,
    pub cursor_text: Option<Rgb>,
    pub dim: Option<Rgb>,
    pub dim_ansi: Option<[Option<Rgb>; 8]>,
    pub cursor_border: Option<Rgb>,
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rules {
    pub text: f64,
    pub non_text: f64,
    pub strict_ansi: bool,
    pub dim_slots: BTreeMap<String, Vec<usize>>,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            text: 4.5,
            non_text: 3.,
            strict_ansi: false,
            dim_slots: BTreeMap::new(),
        }
    }
}

impl Rules {
    pub fn validate(&self) -> Result<(), String> {
        if ![self.text, self.non_text]
            .iter()
            .all(|n| (1.0..=21.0).contains(n))
        {
            return Err("floors must be between 1 and 21".into());
        }
        if self.dim_slots.values().flatten().any(|i| *i >= 16) {
            return Err("dim slots must be between 0 and 15".into());
        }
        Ok(())
    }
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pass,
    Fail,
    Advisory,
    NotChecked,
}

#[derive(Debug, Serialize)]
pub struct Check {
    pub pair: String,
    pub foreground: Option<Rgb>,
    pub background: Option<Rgb>,
    pub measure: &'static str,
    pub value: Option<f64>,
    pub floor: f64,
    pub status: Status,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub scheme: String,
    pub checks: Vec<Check>,
}

impl Report {
    pub fn failed(&self) -> bool {
        self.checks.iter().any(|c| c.status == Status::Fail)
    }
}

pub fn grade(s: &Scheme, rules: &Rules) -> Result<Report, String> {
    rules.validate()?;
    let mut checks = Vec::new();
    let mut pair = |name: &str, fg: Option<Rgb>, bg: Option<Rgb>, floor: f64, advisory: bool| {
        let value = fg.zip(bg).map(|(a, b)| contrast_ratio(a, b));
        let status = match value {
            None => Status::NotChecked,
            Some(_) if advisory => Status::Advisory,
            Some(v) if v < floor => Status::Fail,
            _ => Status::Pass,
        };
        checks.push(Check {
            pair: name.into(),
            foreground: fg,
            background: bg,
            measure: "ratio",
            value,
            floor,
            status,
        });
    };
    pair("foreground", s.foreground, s.background, rules.text, false);
    pair("selection text", s.selected, s.selection, rules.text, false);
    pair("cursor text", s.cursor_text, s.cursor, rules.text, false);
    pair("cursor", s.cursor, s.background, rules.non_text, false);
    pair("dim text", s.dim, s.background, 4.5, false);
    let slots = rules.dim_slots.get(&s.name);
    for (i, name) in ANSI.iter().enumerate() {
        let dim = slots.is_some_and(|indices| indices.contains(&i));
        let background_role = s.background.is_some_and(|bg| {
            if bg.to_oklab().l < 0.5 {
                matches!(i, 0 | 8)
            } else {
                matches!(i, 7 | 15)
            }
        });
        let label = if dim {
            format!("dim {name}")
        } else {
            name.to_string()
        };
        pair(
            &label,
            s.ansi[i],
            s.background,
            if dim { 4.5 } else { rules.text },
            background_role && !rules.strict_ansi,
        );
    }
    if let Some(dim) = s.dim_ansi {
        for (i, fg) in dim.into_iter().enumerate() {
            let background_role = s.background.is_some_and(|bg| {
                if bg.to_oklab().l < 0.5 {
                    i == 0
                } else {
                    i == 7
                }
            });
            pair(
                &format!("faint {}", ANSI[i]),
                fg,
                s.background,
                4.5,
                background_role && !rules.strict_ansi,
            );
        }
    }
    if let Some(border) = s.cursor_border {
        pair(
            "cursor border",
            Some(border),
            s.background,
            rules.non_text,
            false,
        );
    }
    // a simulation warns about relying on colour alone without changing the WCAG result
    for (a, b) in [(1, 2), (9, 10), (4, 5), (12, 13), (3, 6), (11, 14)] {
        for d in Deficiency::ALL {
            let value = s.ansi[a]
                .zip(s.ansi[b])
                .map(|(a, b)| simulated_distance(a, b, d));
            let floor = 0.04;
            checks.push(Check {
                pair: format!("{} / {} ({})", ANSI[a], ANSI[b], d.name()),
                foreground: s.ansi[a],
                background: s.ansi[b],
                measure: "oklab_distance",
                value,
                floor,
                status: match value {
                    None => Status::NotChecked,
                    Some(v) if v < floor => Status::Advisory,
                    _ => Status::Pass,
                },
            });
        }
    }
    Ok(Report {
        scheme: s.name.clone(),
        checks,
    })
}
