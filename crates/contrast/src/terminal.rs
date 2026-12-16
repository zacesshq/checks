//! Static terminal palette files only. Includes and terminal commands are never executed.
use super::{Scheme, colour::Rgb};
use std::collections::BTreeMap;

type Colour = Option<Rgb>;
type Fields = BTreeMap<String, (usize, String)>;
const KEYS: [&str; 8] = [
    "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
];

fn rgb(text: &str, field: &str) -> Result<Rgb, String> {
    let value = text.strip_prefix('#').unwrap_or(text);
    format!("#{value}")
        .parse()
        .map_err(|_| format!("{field}: expected a six digit RGB colour"))
}

fn empty(name: &str) -> Scheme {
    Scheme {
        name: name.to_owned(),
        foreground: None,
        background: None,
        ansi: [None; 16],
        selection: None,
        selected: None,
        cursor: None,
        cursor_text: None,
        dim: None,
        dim_ansi: None,
        cursor_border: None,
    }
}

fn get(table: &toml::Value, path: &str) -> Result<Colour, String> {
    let mut item = table;
    for part in path.split('.') {
        if !item.is_table() {
            return Err(format!("{path}: expected a table"));
        }
        let Some(entry) = item.get(part) else {
            return Ok(None);
        };
        item = entry;
    }
    let text = item
        .as_str()
        .ok_or_else(|| format!("{path}: expected a colour string"))?;
    // many Alacritty themes write 0x282a36, which the terminal reads the same way
    rgb(text.strip_prefix("0x").unwrap_or(text), path).map(Some)
}

/// [Alacritty colours](https://alacritty.org/config-alacritty.html#colors).
/// Cell references apply to the default cell. Missing settings are left unresolved.
fn alacritty(table: &toml::Value, name: &str) -> Result<Scheme, String> {
    let mut scheme = empty(name);
    let colors = table.get("colors").ok_or("missing colors table")?;
    scheme.foreground = get(colors, "primary.foreground")?;
    scheme.background = get(colors, "primary.background")?;
    if scheme.background.is_none() {
        return Err("missing colors.primary.background".into());
    }
    scheme.dim = get(colors, "primary.dim_foreground")?;
    if let Some(opacity) = table.get("window").and_then(|w| w.get("opacity"))
        && opacity
            .as_float()
            .or_else(|| opacity.as_integer().map(|v| v as f64))
            .filter(|v| (0.0..=1.0).contains(v))
            .ok_or("invalid window.opacity")?
            < 1.0
    {
        scheme.background = None;
    }
    let reference = |section: &str, key: &str| -> Result<Colour, String> {
        if let Some(t) = colors.get(section)
            && !t.is_table()
        {
            return Err(format!("expected a colors.{section} table"));
        }
        match colors
            .get(section)
            .and_then(|t| t.get(key))
            .and_then(|v| v.as_str())
        {
            Some("CellForeground") => Ok(scheme.foreground),
            Some("CellBackground") => Ok(scheme.background),
            _ => get(colors, &format!("{section}.{key}")),
        }
    };
    scheme.cursor = reference("cursor", "cursor")?;
    scheme.cursor_text = reference("cursor", "text")?;
    scheme.selection = reference("selection", "background")?;
    scheme.selected = reference("selection", "text")?;
    let mut dim = [None; 8];
    for (i, key) in KEYS.iter().enumerate() {
        scheme.ansi[i] = get(colors, &format!("normal.{key}"))?;
        scheme.ansi[i + 8] = get(colors, &format!("bright.{key}"))?;
        dim[i] = get(colors, &format!("dim.{key}"))?;
    }
    if colors.get("dim").is_some() {
        scheme.dim_ansi = Some(dim);
    }
    Ok(scheme)
}

fn line_of(text: &str, offset: usize) -> usize {
    text.as_bytes()[..offset.min(text.len())]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
        + 1
}

pub fn read_toml(text: &str, name: &str) -> Result<Scheme, String> {
    let table = toml::from_str::<toml::Value>(text).map_err(|e| {
        format!(
            "line {}: {}",
            line_of(text, e.span().map_or(0, |s| s.start)),
            e.message()
        )
    })?;
    let colors = table.get("colors").ok_or("missing colors table")?;
    let wez = [
        "foreground",
        "background",
        "ansi",
        "brights",
        "cursor_bg",
        "selection_bg",
    ]
    .iter()
    .any(|k| colors.get(k).is_some());
    let result = if wez {
        wezterm(&table, name)
    } else {
        alacritty(&table, name)
    };
    result.map_err(|e| {
        // several tables can specify a background, so a bare key can point at the wrong one
        let Some((key, _)) = e.split_once(':') else {
            return e;
        };
        let path = format!("colors.{key}");
        let mut section = "";
        for (i, line) in text.lines().enumerate() {
            let line = line.trim();
            if let Some(header) = line.strip_prefix('[').and_then(|h| h.split_once(']')) {
                section = header.0.trim();
            } else if let Some((field, _)) = line.split_once('=') {
                let field = field.trim();
                if (section.is_empty() && path == field) || path == format!("{section}.{field}") {
                    return format!("line {}: {e}", i + 1);
                }
            }
        }
        e
    })
}

fn fields(text: &str, ghost: bool) -> Result<Fields, String> {
    let mut result = Fields::new();
    for (index, line) in text.lines().enumerate() {
        let n = index + 1;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let split = if ghost {
            line.split_once('=')
        } else {
            line.split_once(char::is_whitespace)
        };
        let (key, raw) =
            split.ok_or_else(|| format!("line {n}: expected a setting and a colour"))?;
        let (key, raw) = if ghost && key.trim() == "palette" {
            let (slot, raw) = raw
                .split_once('=')
                .ok_or_else(|| format!("line {n}: expected palette = index=colour"))?;
            let slot = slot
                .trim()
                .parse::<u8>()
                .map_err(|_| format!("line {n}: invalid palette index"))?;
            (format!("color{slot}"), raw)
        } else {
            (key.trim().to_string(), raw)
        };
        let raw = raw.trim();
        if key.is_empty() || raw.is_empty() || key.contains(char::is_whitespace) {
            return Err(format!("line {n}: missing setting or colour"));
        }
        result.insert(key, (n, raw.to_string()));
    }
    Ok(result)
}

fn value<'a>(map: &'a Fields, key: &str) -> Option<&'a str> {
    map.get(key).map(|(_, v)| v.as_str())
}

fn colour(map: &Fields, key: &str) -> Result<Colour, String> {
    map.get(key)
        .map(|(n, v)| rgb(v, &format!("line {n}: {key}")))
        .transpose()
}

fn basics(map: &Fields, name: &str) -> Result<Scheme, String> {
    let mut scheme = empty(name);
    scheme.foreground = colour(map, "foreground")?;
    scheme.background = colour(map, "background")?;
    if scheme.background.is_none() {
        return Err("missing background colour".into());
    }
    for (i, slot) in scheme.ansi.iter_mut().enumerate() {
        *slot = colour(map, &format!("color{i}"))?;
    }
    Ok(scheme)
}

fn opacity(map: &Fields, key: &str) -> Result<bool, String> {
    let Some((n, v)) = map.get(key) else {
        return Ok(false);
    };
    let a = v
        .parse::<f32>()
        .ok()
        .filter(|n| (0.0..=1.0).contains(n))
        .ok_or_else(|| format!("line {n}: invalid {key}"))?;
    Ok(a < 1.0)
}

/// [kitty selection](https://sw.kovidgoyal.net/kitty/conf/#opt-kitty.selection_foreground)
/// and [cursor](https://sw.kovidgoyal.net/kitty/conf/#opt-kitty.cursor).
pub fn kitty(text: &str, name: &str) -> Result<Scheme, String> {
    let map = fields(text, false)?;
    let mut s = basics(&map, name)?;
    if opacity(&map, "background_opacity")?
        || value(&map, "background_image").is_some_and(|v| v != "none")
    {
        s.background = None;
    }
    if value(&map, "cursor") == Some("none") {
        s.cursor = s.foreground;
        s.cursor_text = s.background;
    } else {
        s.cursor = colour(&map, "cursor")?;
        s.cursor_text = if value(&map, "cursor_text_color") == Some("background") {
            s.background
        } else {
            colour(&map, "cursor_text_color")?
        };
    }
    let bg = value(&map, "selection_background") == Some("none");
    let fg = value(&map, "selection_foreground") == Some("none");
    s.selection = if bg && fg {
        s.foreground
    } else if bg {
        None
    } else {
        colour(&map, "selection_background")?
    };
    s.selected = if bg && fg {
        s.background
    } else if fg {
        s.foreground
    } else {
        colour(&map, "selection_foreground")?
    };
    Ok(s)
}

/// [Ghostty selection](https://ghostty.org/docs/config/reference#selection-foreground)
/// and [cursor](https://ghostty.org/docs/config/reference#cursor-color).
pub fn ghostty(text: &str, name: &str) -> Result<Scheme, String> {
    let map = fields(text, true)?;
    let mut s = basics(&map, name)?;
    if opacity(&map, "background-opacity")? || value(&map, "background-image").is_some() {
        s.background = None;
    }
    let cell = |key| match value(&map, key) {
        Some("cell-background") => Ok(s.background),
        Some("cell-foreground") => Ok(s.foreground),
        _ => colour(&map, key),
    };
    s.cursor = if opacity(&map, "cursor-opacity")? {
        None
    } else {
        cell("cursor-color")?
    };
    s.cursor_text = cell("cursor-text")?;
    s.selection = cell("selection-background")?;
    s.selected = cell("selection-foreground")?;
    Ok(s)
}

/// [WezTerm colour fields](https://wezterm.org/config/appearance.html#defining-your-own-colors)
/// and [forced reversal](https://wezterm.org/config/lua/config/force_reverse_video_cursor.html).
fn wezterm(table: &toml::Value, name: &str) -> Result<Scheme, String> {
    let colors = table.get("colors").ok_or("missing colors table")?;
    let name = table
        .get("metadata")
        .and_then(|m| m.get("name"))
        .and_then(|n| n.as_str())
        .unwrap_or(name);
    let mut s = empty(name);
    s.foreground = get(colors, "foreground")?;
    s.background = get(colors, "background")?;
    if s.background.is_none() {
        return Err("missing colors.background".into());
    }
    // selection transparency depends on the cells underneath
    let selection = colors.get("selection_bg").and_then(|v| v.as_str());
    s.selection =
        if selection.is_some_and(|v| v == "none" || (v.starts_with("rgba(") && v.ends_with(')'))) {
            None
        } else {
            get(colors, "selection_bg")?
        };
    s.selected = if colors.get("selection_fg").and_then(|v| v.as_str()) == Some("none") {
        s.foreground
    } else {
        get(colors, "selection_fg")?
    };
    if table
        .get("force_reverse_video_cursor")
        .and_then(|t| t.as_bool())
        == Some(true)
    {
        s.cursor = s.foreground;
        s.cursor_text = s.background;
        s.cursor_border = s.foreground;
    } else {
        s.cursor = get(colors, "cursor_bg")?;
        s.cursor_text = get(colors, "cursor_fg")?;
        s.cursor_border = get(colors, "cursor_border")?;
    }
    for (key, start) in [("ansi", 0), ("brights", 8)] {
        let Some(array) = colors.get(key) else {
            continue;
        };
        let list = array
            .as_array()
            .filter(|a| a.len() == 8)
            .ok_or_else(|| format!("{key}: expected eight colours"))?;
        for (i, v) in list.iter().enumerate() {
            s.ansi[i + start] = Some(rgb(
                v.as_str()
                    .ok_or_else(|| format!("{key}: expected colour {}", i + 1))?,
                key,
            )?);
        }
    }
    Ok(s)
}

/// [Base16](https://github.com/tinted-theming/home/blob/main/styling.md)
/// and [base24](https://github.com/tinted-theming/base24/blob/main/styling.md) ANSI assignments.
/// these are palette roles, so the application-specific selection ink and cursor ink stay unknown
pub fn yaml(text: &str, name: &str) -> Result<Scheme, String> {
    use saphyr_parser::{Event, Parser};
    let mut map = Fields::new();
    let mut pending: Option<String> = None;
    let mut depth = 0;
    let mut started = false;
    let mut nested = false;
    for (count, item) in Parser::new_from_str(text).enumerate() {
        let (event, span) = item.map_err(|e| format!("line {}: {e}", e.marker().line()))?;
        let n = span.start.line();
        if count >= 256 {
            return Err(format!("line {n}: more than 256 YAML events"));
        }
        match event {
            Event::StreamStart | Event::StreamEnd | Event::DocumentEnd => {}
            Event::DocumentStart(_) if !started => started = true,
            Event::MappingStart(0, None) if depth == 0 => depth = 1,
            Event::MappingStart(0, None)
                if depth == 1 && pending.as_deref() == Some("palette") && !nested =>
            {
                pending = None;
                nested = true;
                depth = 2;
            }
            Event::MappingEnd if depth > 0 && pending.is_none() => depth -= 1,
            Event::Scalar(value, _, 0, None) if depth > 0 => {
                if let Some(key) = pending.take() {
                    if key.starts_with("base")
                        && (key.len() != 6 || !key[4..].bytes().all(|b| b.is_ascii_hexdigit()))
                    {
                        return Err(format!("line {n}: invalid base colour key"));
                    }
                    if map.contains_key(&key) {
                        return Err(format!("line {n}: duplicate {key}"));
                    }
                    if key == "palette" {
                        return Err(format!("line {n}: expected a palette mapping"));
                    }
                    map.insert(key, (n, value.into_owned()));
                } else {
                    let key = value.to_ascii_lowercase();
                    if key.is_empty() || (depth == 2 && !key.starts_with("base")) {
                        return Err(format!("line {n}: invalid palette key"));
                    }
                    pending = Some(key);
                }
            }
            Event::Alias(_) => return Err(format!("line {n}: YAML aliases are not allowed")),
            _ => {
                return Err(format!(
                    "line {n}: use one mapping and at most one nested palette without anchors, sequences, tags or aliases"
                ));
            }
        }
    }
    let extended = match value(&map, "system") {
        Some("base24") => true,
        Some("base16") => false,
        None => map.keys().any(|k| k.starts_with("base1")),
        Some(_) => {
            return Err(format!(
                "line {}: expected system base16 or base24",
                map["system"].0
            ));
        }
    };
    let count = if extended { 24 } else { 16 };
    let mut slots = [None; 24];
    for (index, slot) in slots.iter_mut().take(count).enumerate() {
        let key = format!("base{index:02x}");
        *slot = Some(colour(&map, &key)?.ok_or_else(|| format!("missing {key} colour"))?);
    }
    for (key, (n, _)) in &map {
        if let Some(suffix) = key.strip_prefix("base")
            && usize::from_str_radix(suffix, 16).is_ok_and(|index| index >= count)
        {
            return Err(format!("line {n}: {key} outside this palette"));
        }
    }
    let mut scheme = empty(
        value(&map, "name")
            .or_else(|| value(&map, "scheme"))
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(name),
    );
    scheme.background = slots[0];
    scheme.foreground = slots[5];
    scheme.selection = slots[2];
    scheme.cursor = slots[5];
    let bright = if extended {
        [18, 20, 19, 22, 23, 21]
    } else {
        [8, 11, 10, 13, 14, 12]
    };
    for (index, slot) in [0, 8, 11, 10, 13, 14, 12, 5, 3]
        .into_iter()
        .chain(bright)
        .chain([7])
        .enumerate()
    {
        scheme.ansi[index] = slots[slot];
    }
    Ok(scheme)
}
