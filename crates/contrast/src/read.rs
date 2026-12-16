use super::{ANSI, Scheme, colour::Rgb};
use serde_json::Value;
use std::io::Cursor;

fn hex(value: &Value) -> Result<Option<Rgb>, String> {
    let raw = value.as_str().ok_or("expected a hex colour")?;
    let text = if raw.len() == 9
        && raw.starts_with('#')
        && raw[1..].bytes().all(|b| b.is_ascii_hexdigit())
    {
        if !raw[1..3].eq_ignore_ascii_case("ff") {
            return Ok(None);
        }
        format!("#{}", &raw[3..])
    } else {
        raw.into()
    };
    text.parse()
        .map(Some)
        .map_err(|_| "expected #RRGGBB or #AARRGGBB".into())
}

fn windows(s: &Value) -> Result<Scheme, String> {
    let required = |key: &str| hex(&s[key]).map_err(|e| format!("{key}: {e}"));
    let optional = |key: &str| {
        if s.get(key).is_none() {
            Ok(None)
        } else {
            required(key)
        }
    };
    let mut background = required("background")?;
    if s["backgroundImage"].as_str().is_some_and(|v| !v.is_empty())
        || s["opacity"].as_f64().is_some_and(|a| a < 100.)
        || s["useAcrylic"] == true
    {
        background = None
    }
    let selection = optional("selectionBackground")?;
    // atlas chooses black or white from the selection's OKLab lightness
    let selected = if s.get("selectionForeground").is_some() {
        optional("selectionForeground")?
    } else {
        selection.map(|c| {
            if c.to_oklab().l < 0.5 {
                Rgb::WHITE
            } else {
                Rgb::BLACK
            }
        })
    };
    let mut ansi = [None; 16];
    for (i, name) in ANSI.iter().enumerate() {
        ansi[i] = required(name)?;
    }
    Ok(Scheme {
        dim_ansi: None,
        cursor_border: None,
        name: s["name"]
            .as_str()
            .filter(|v| !v.trim().is_empty())
            .ok_or("missing scheme name")?
            .to_string(),
        foreground: required("foreground")?,
        background,
        ansi,
        selection,
        selected,
        cursor: optional("cursorColor")?,
        cursor_text: if s.get("cursorText").is_some() {
            optional("cursorText")?
        } else {
            background
        },
        dim: optional("dimForeground")?,
    })
}

fn iterm(bytes: &[u8], name: &str) -> Result<Scheme, String> {
    let v = plist::Value::from_reader(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let dict = v.as_dictionary().ok_or("expected a plist dictionary")?;
    let colour = |key: &str, required: bool| -> Result<Option<Rgb>, String> {
        let Some(value) = dict.get(key) else {
            return if required {
                Err(format!("missing {key}"))
            } else {
                Ok(None)
            };
        };
        let colour = value
            .as_dictionary()
            .ok_or_else(|| format!("invalid {key}"))?;
        let component = |channel: &str| -> Result<f64, String> {
            colour
                .get(&format!("{channel} Component"))
                .and_then(|c| {
                    c.as_real()
                        .or_else(|| c.as_signed_integer().map(|n| n as f64))
                })
                .filter(|v| (0.0..=1.0).contains(v))
                .ok_or_else(|| format!("invalid {channel} in {key}"))
        };
        if colour.contains_key("Alpha Component") && component("Alpha")? < 1. {
            return Ok(None);
        }
        if colour
            .get("Color Space")
            .and_then(plist::Value::as_string)
            .is_some_and(|s| !s.eq_ignore_ascii_case("srgb"))
        {
            return Ok(None);
        }
        let byte = |channel| component(channel).map(|v| (v * 255.).round() as u8);
        Ok(Some(Rgb::new(byte("Red")?, byte("Green")?, byte("Blue")?)))
    };
    let mut ansi = [None; 16];
    for (i, item) in ansi.iter_mut().enumerate() {
        *item = colour(&format!("Ansi {i} Color"), true)?
    }
    let mut background = colour("Background Color", true)?;
    if dict
        .get("Background Image Location")
        .and_then(plist::Value::as_string)
        .is_some_and(|s| !s.is_empty())
        || dict
            .get("Transparency")
            .and_then(plist::Value::as_real)
            .is_some_and(|a| a > 0.)
    {
        background = None
    }
    Ok(Scheme {
        dim_ansi: None,
        cursor_border: None,
        name: name.to_string(),
        background,
        ansi,
        foreground: colour("Foreground Color", true)?,
        selection: colour("Selection Color", false)?,
        selected: colour("Selected Text Color", false)?,
        cursor: colour("Cursor Color", false)?,
        cursor_text: colour("Cursor Text Color", false)?,
        dim: colour("Dim Color", false)?,
    })
}

pub fn parse(file_name: &str, bytes: &[u8]) -> Result<Vec<Scheme>, String> {
    if bytes.len() > 8 * 1024 * 1024 {
        return Err("scheme file exceeds 8 MiB".into());
    }
    if file_name.to_ascii_lowercase().ends_with(".itermcolors") {
        let name = std::path::Path::new(file_name)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or("missing file name")?;
        return Ok(vec![iterm(bytes, name)?]);
    }
    let lower = file_name.to_ascii_lowercase();
    let yaml = lower.ends_with(".yaml") || lower.ends_with(".yml");
    let json = matches!(
        bytes.iter().find(|b| !b.is_ascii_whitespace()),
        Some(b'{' | b'[')
    );
    if yaml || lower.ends_with(".toml") || (!lower.ends_with(".json") && !json) {
        if yaml && bytes.len() > 256 * 1024 {
            return Err("YAML scheme exceeds 256 KiB".into());
        }
        if !yaml && bytes.len() > 1024 * 1024 {
            return Err("terminal scheme exceeds 1 MiB".into());
        }
        let text = std::str::from_utf8(bytes)
            .map_err(|e| format!("invalid UTF-8 at byte {}", e.valid_up_to()))?;
        let stem = std::path::Path::new(file_name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(file_name);
        let name = text
            .lines()
            .next()
            .and_then(|l| l.strip_prefix("# Zacess "))
            .map(|n| format!("Zacess {}", n.trim()))
            .unwrap_or_else(|| stem.to_owned());
        if let Some(n) = text.lines().position(|l| l.len() > 4096) {
            return Err(format!("line {}: exceeds 4096 bytes", n + 1));
        }
        let scheme = if yaml {
            super::terminal::yaml(text, &name)?
        } else if lower.ends_with(".toml") {
            super::terminal::read_toml(text, &name)?
        } else if lower.ends_with(".ghostty")
            || text
                .lines()
                .find(|s| !s.trim().is_empty() && !s.trim_start().starts_with('#'))
                .is_some_and(|l| {
                    l.split_once('=')
                        .is_some_and(|(k, _)| !k.trim().contains(char::is_whitespace))
                })
        {
            super::terminal::ghostty(text, &name)?
        } else {
            super::terminal::kitty(text, &name)?
        };
        if scheme.foreground.is_none() {
            return Err("missing foreground colour".into());
        }
        return Ok(vec![scheme]);
    }
    let value: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    match value.get("schemes").unwrap_or(&value) {
        Value::Array(list) if !list.is_empty() => list.iter().map(windows).collect(),
        v @ Value::Object(_) => Ok(vec![windows(v)?]),
        _ => Err("expected a Windows Terminal scheme or non-empty schemes array".into()),
    }
}
