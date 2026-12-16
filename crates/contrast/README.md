# Zacess Contrast

We check the colours a terminal scheme specifies. The report shows each
pair, its contrast and the minimum we expect.

```sh
cargo install zacess-contrast
zacess-contrast theme.toml
zacess-contrast --json scheme.yaml
```

Use `--sarif` for code scanning. Exit 1 means a pair failed. Exit 2 means we
could not complete the check. See the [guide](https://github.com/zacesshq/checks#reading-a-report).

## How we pair colours

We check text on its background, selected text on the selection and block
cursor text on the cursor. We also check the cursor against the background.
Cell references use a cell with the scheme's ordinary text and background.

- Windows Terminal JSON and iTerm2 plists follow the
  [rules in the main guide](https://github.com/zacesshq/checks#what-we-measure).
- [Alacritty](https://alacritty.org/config-alacritty.html#colors) TOML uses
  `colors.primary`, `colors.selection` and `colors.cursor`. We resolve
  `CellForeground` and `CellBackground` and check explicit dim colours at 4.5:1.
- [kitty](https://sw.kovidgoyal.net/kitty/conf/#opt-kitty.selection_foreground)
  uses one setting and value per line. Setting both selection colours to
  `none` swaps the cell colours. With just the foreground set to `none` the
  text keeps its colour. A [cursor](https://sw.kovidgoyal.net/kitty/conf/#opt-kitty.cursor)
  set to `none` reverses the cell. Otherwise `cursor_text_color background`
  uses the terminal background for the text.
- [Ghostty](https://ghostty.org/docs/config/reference#selection-foreground)
  uses `key = value` and indexed `palette` entries. We resolve `cell-foreground`
  and `cell-background` for selections and the
  [cursor](https://ghostty.org/docs/config/reference#cursor-color).
- [WezTerm](https://wezterm.org/config/appearance.html#defining-your-own-colors)
  TOML uses `[colors]` with `ansi` and `brights`. We check the cursor border
  separately. We honour [forced reversal](https://wezterm.org/config/lua/config/force_reverse_video_cursor.html)
  when specified. A selection foreground of `none` keeps the cell text.
- [Base16](https://github.com/tinted-theming/home/blob/main/styling.md) and
  [Base24](https://github.com/tinted-theming/base24/blob/main/styling.md)
  YAML use `base05` on `base00`, `base02` for the selection and `base05`
  for the caret. Neither specifies the text on those last two colours.
  Base16 repeats the six accent colours in the bright slots. Base24 has
  separate bright colours.

## What a file can tell us

For the six new formats use six hex digits for each colour. Quote colours
starting with `#` in YAML. We need the main foreground and background.
If a pair lacks a solid colour we show **not checked** and mark the missing
value. We do not fill gaps from installed themes or application defaults.
We read only the file you name. We do not follow includes or run commands.

Use UTF-8 with lines up to 4096 bytes. TOML, kitty and Ghostty files can be
up to 1 MiB. For YAML use a single `.yaml` or `.yml` document up to 256 KiB.
Give all the slots from `base00` through `base0F` or `base17` at the top
level or inside one `palette` mapping. We allow two mapping levels and 256
parser events. We reject anchors, aliases, tags and sequences.

## Test palettes

The [fixtures](https://github.com/zacesshq/checks/tree/main/fixtures/terminals)
use [Zacess Dark](https://github.com/zacesshq/themes/tree/main/editors/terminals)
under MIT. We kept the four published terminal files unchanged.
We also use [Nord](https://github.com/nordtheme/iterm2/blob/develop/license)
and [Tomorrow Night](https://github.com/chriskempson/tomorrow-theme/blob/master/LICENSE.md)
under MIT. We adapted their colours from
[iTerm2 Color Schemes](https://github.com/mbadolato/iTerm2-Color-Schemes/blob/master/licenses.yml)
to compare the same colours in different formats. All six YAML files are
test adaptations. The [fixture licence](https://github.com/zacesshq/checks/blob/main/fixtures/LICENSE)
includes the copyright notices.
