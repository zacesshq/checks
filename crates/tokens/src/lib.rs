use serde::Serialize;
use std::{collections::BTreeMap, fmt::Write};
use zacess_contrast_core::{Deficiency, Oklch, Rgb, contrast_ratio, simulated_distance};

type Colours = BTreeMap<String, Rgb>;

#[derive(Debug, Serialize)]
pub struct Mode {
    pub colours: Colours,
    pub rule: String,
    pub text_floor: f64,
}

#[derive(Debug, Serialize)]
pub struct Pair {
    pub mode: String,
    pub foreground: String,
    pub background: String,
    pub ratio: f64,
    pub floor: f64,
}

#[derive(Debug, Serialize)]
pub struct Advisory {
    pub first: String,
    pub second: String,
    pub simulation: String,
    pub distance: f64,
}

#[derive(Debug, Serialize)]
pub struct Tokens {
    pub seeds: [Rgb; 3],
    pub scales: Colours,
    pub modes: BTreeMap<String, Mode>,
    pub advisories: Vec<Advisory>,
}

fn tone(seed: Rgb, l: f64) -> Rgb {
    let colour = seed.to_oklch();
    Oklch::new(l, colour.c, colour.h).to_rgb()
}

// decide on the quantised sRGB value that CSS will actually display
fn nearest(seed: Rgb, backgrounds: &[Rgb], floor: f64) -> Result<Rgb, String> {
    let passes = |c: Rgb| backgrounds.iter().all(|&b| contrast_ratio(c, b) >= floor);
    if passes(seed) {
        return Ok(seed);
    }
    let original = seed.to_oklch().l;
    (0..=1000)
        .map(|n| n as f64 / 1000.)
        .filter_map(|l| {
            let c = tone(seed, l);
            passes(c).then_some(((original - l).abs(), c))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|p| p.1)
        .ok_or_else(|| format!("no foreground meets {floor}:1 on the required surfaces"))
}

fn warnings(seeds: [Rgb; 3]) -> Vec<Advisory> {
    let mut flags = Vec::new();
    let names = ["ink", "paper", "mark"];
    for (i, j) in [(0, 1), (0, 2), (1, 2)] {
        for d in Deficiency::ALL {
            let distance = simulated_distance(seeds[i], seeds[j], d);
            if distance < 0.04 {
                flags.push(Advisory {
                    first: names[i].into(),
                    second: names[j].into(),
                    simulation: d.name().into(),
                    distance,
                });
            }
        }
    }
    flags
}

pub fn generate(seeds: [Rgb; 3], floor: f64, site: bool) -> Result<(Tokens, Vec<Pair>), String> {
    if !(1.0..=21.0).contains(&floor) {
        return Err("target must be between 1 and 21".into());
    }
    let [ink, paper, mark] = seeds;
    let mut scales = Colours::new();
    for (name, seed) in ["ink", "paper", "mark"].into_iter().zip(seeds) {
        for i in 0..=10 {
            scales.insert(format!("{name}-{}", i * 10), tone(seed, i as f64 / 10.));
        }
    }
    let preferences: BTreeMap<String, Colours> =
        serde_json::from_str(include_str!("site.json")).map_err(|e| e.to_string())?;
    let mut modes = BTreeMap::new();
    for name in ["light", "dark", "high-contrast"] {
        let dark = name == "dark";
        let high = name == "high-contrast";
        let target = if high { floor.max(7.) } else { floor };
        let bg = if high {
            Rgb::BLACK
        } else if dark {
            tone(ink, 0.15)
        } else {
            tone(paper, 0.99)
        };
        let mut c = Colours::from([
            ("ink".into(), ink),
            ("paper".into(), paper),
            ("mark".into(), mark),
            ("bg".into(), bg),
            (
                "band".into(),
                if high {
                    bg
                } else if dark {
                    tone(ink, 0.21)
                } else {
                    tone(paper, 0.96)
                },
            ),
            (
                "text".into(),
                if high {
                    Rgb::WHITE
                } else if dark {
                    paper
                } else {
                    ink
                },
            ),
            (
                "muted".into(),
                tone(ink, if dark || high { 0.85 } else { 0.36 }),
            ),
            ("link".into(), mark),
            (
                "line".into(),
                tone(ink, if dark || high { 0.6 } else { 0.8 }),
            ),
            ("focus".into(), if dark || high { mark } else { ink }),
        ]);
        if site && !high {
            // the site has a separate blue link hue and tinted neutrals outside its three seeds
            if !dark {
                c.insert("bg".into(), paper);
            }
            c.extend(preferences[name].clone());
        } else {
            let surfaces = [c["bg"], c["band"]];
            for key in ["text", "muted", "link", "focus"] {
                let value = nearest(c[key], &surfaces, if key == "focus" { 3. } else { target })?;
                c.insert(key.into(), value);
            }
            let ink = nearest(ink, &[paper], target)?;
            c.insert("ink".into(), ink);
            c.insert("mark".into(), nearest(mark, &[ink], target)?);
        }
        let base = if dark || high { c["paper"] } else { c["ink"] };
        let opacity = if dark || high { "0.04" } else { "0.045" };
        let rule = format!("rgba({}, {}, {}, {opacity})", base.r, base.g, base.b);
        modes.insert(
            name.into(),
            Mode {
                colours: c,
                rule,
                text_floor: target,
            },
        );
    }
    let tokens = Tokens {
        seeds,
        scales,
        modes,
        advisories: warnings(seeds),
    };
    let proof = tokens.prove()?;
    Ok((tokens, proof))
}

impl Tokens {
    pub fn prove(&self) -> Result<Vec<Pair>, String> {
        let mut pairs = Vec::new();
        for (name, mode) in &self.modes {
            let c = &mode.colours;
            let mut add = |fg: &str, bg: &str, required: bool| -> Result<(), String> {
                let a = c
                    .get(fg)
                    .or_else(|| self.scales.get(fg))
                    .ok_or("missing foreground")?;
                let b = c.get(bg).ok_or("missing surface")?;
                let floor = if fg == "focus" { 3. } else { mode.text_floor };
                let ratio = contrast_ratio(*a, *b);
                if ratio >= floor {
                    pairs.push(Pair {
                        mode: name.clone(),
                        foreground: fg.into(),
                        background: bg.into(),
                        ratio,
                        floor,
                    });
                } else if required {
                    return Err(format!(
                        "{name} {fg} on {bg} measures {ratio}:1 and needs {floor}:1"
                    ));
                }
                Ok(())
            };
            for surface in ["bg", "band"] {
                for text in ["text", "muted", "link", "focus"] {
                    add(text, surface, true)?
                }
            }
            add("ink", "mark", true)?;
            add("paper", "ink", true)?;
            add("ink", "paper", true)?;
            for key in self.scales.keys() {
                for bg in ["bg", "band", "mark", "ink", "paper"] {
                    add(key, bg, false)?
                }
            }
        }
        Ok(pairs)
    }

    pub fn css(&self) -> Result<String, String> {
        self.prove()?;
        let mut out = String::new();
        let block = |out: &mut String, selector: &str, name: &str, band: bool| {
            let mode = &self.modes[name];
            writeln!(out, "{selector} {{").unwrap();
            for (key, colour) in &mode.colours {
                if !band || !matches!(key.as_str(), "ink" | "paper" | "mark") {
                    writeln!(out, "  --{key}: {colour};").unwrap();
                }
            }
            if !band {
                writeln!(out, "  --rule: {};", mode.rule).unwrap()
            }
            if name == "light" {
                for (key, colour) in &self.scales {
                    writeln!(out, "  --{key}: {colour};").unwrap()
                }
            }
            writeln!(
                out,
                "  color-scheme: {};\n}}",
                if name == "light" { "light" } else { "dark" }
            )
            .unwrap();
        };
        block(&mut out, ":root", "light", false);
        out.push_str("@media (prefers-color-scheme: dark) {\n");
        block(&mut out, ":root:not([data-theme=\"light\"])", "dark", false);
        out.push_str("}\n");
        block(&mut out, ":root[data-theme=\"dark\"]", "dark", false);
        block(&mut out, ".band-dark", "dark", true);
        block(
            &mut out,
            ":root[data-theme=\"high-contrast\"]",
            "high-contrast",
            false,
        );
        Ok(out)
    }
}
