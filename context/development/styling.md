# Styling

How the stylesheets are written, and the three gates `cargo test` holds them to.

## The cascade

A host includes the sheets in this order: `THEMES_CSS`, then `COMPONENTS_CSS`, then `APP_CSS` (apps) or `SITE_CSS` (websites), each as an inline `<style>`. That order is what makes component rules resolve theme variables. A component rule never carries a color literal: it names a theme variable, so it resolves to whichever theme the host has active.

**The kit does not rely on load order.** Where the host's own sheet lands against the kit's differs by host. Dioxus appends head elements in hook order, so a host that mounts its `document::Link` after the kit's `document::Style` sheets puts its own sheet last; a prerendered page that links the host sheet in its head template puts it first. Both work, and the kit's rules behave the same either way:

- Structure is plain. What a component cannot work without sits in the plain class rule: display, position, grid and flex structure, stacking, the keyframes and an animation's name and fill.
  - A plain kit rule beats a host's universal or element rule in either order.
  - A host is not expected to change structure. Where it must, it uses a selector more specific than the kit's, which also wins in either order.
- Defaults are soft. A value a host is expected to tune (a size, a padding, a color default, a width, an animation's duration and delay, a menu's side) sits in a `:where(...)` rule, which has zero specificity.
  - Any host rule of class specificity or higher overrides it, before or after: `:where(.chart-line) { stroke-width: 2 }` gives way to a host's `.chart-line { stroke-width: 1.6 }`.
  - Soft rules sit just above the class rule they belong to, and a comment says which values are soft.
- Resets go in a layer. A host's universal reset (`* { margin: 0; padding: 0 }`) also has zero specificity, so between it and a soft default the one later in the page wins, and a host that loads last zeroes every soft margin and padding.
  - An element reset (`p { margin: 0 }`) outranks a soft default in any order.
  - A host whose reset touches a property the kit sets softly puts the reset in a cascade layer. Layered rules lose to every unlayered rule, so the kit's soft defaults win wherever the sheets land, and the reset still beats the browser's defaults:

```css
/* Layered, so every unlayered rule (the kit's soft defaults included) wins over it. */
@layer reset { * { margin: 0; padding: 0; } }
```

Class names are the public surface as much as the Rust names. A host styles against them, so renaming one is a breaking change. Every section of `components.css` opens with a one-line comment naming the component it styles, in the form `/* ---- Panel (orangui::Panel) ---- */`.

## Colors: three tiers, one job each

| Tier | Variables | Job | Decorative use |
|---|---|---|---|
| Semantic accents | `--accent-primary`, `--accent-secondary`, `--accent-tertiary` | title and link, selected state, eyebrow | no |
| Status | `--color-success`, `--color-warning`, `--color-error` and their `--border-*` twins | outcomes: saved, over budget, failed | never |
| Palette | `--palette-1` to `--palette-6` | variety with no meaning: tags, chart series, chip tints, logo stripes | only here |
| Syntax | `--syntax-keyword`, `-type`, `-function`, `-string`, `-constant`, `-comment`, `-macro`, `-attribute`, `-punctuation` | code: a host's highlighter colors each token class from these | no |

No variable crosses tiers. A status variable means an outcome and ships with its context (a toast, a check, an error box); a palette slot means nothing.

A slot may hold the same hex as a status color, since in half the themes the only green and yellow are the success and warning colors. The reservation is on the variable, not the color.

Slot order is fixed across themes, so a given element has the same temperature everywhere and neighbors in a row alternate warm and cool:

| Slot | Role | Gruvbox dark |
|---|---|---|
| 1 | cool, the theme's blue | `#83a598` |
| 2 | warm, the theme's orange or red-orange | `#fe8019` |
| 3 | the theme's green | `#b8bb26` |
| 4 | the theme's violet or pink | `#d3869b` |
| 5 | the theme's yellow | `#fabd2f` |
| 6 | the theme's cyan or aqua | `#8ec07c` |

The tinted tags take their color the same way: `.tag` and `.stat-chip` read `--tone`, and a modifier sets it, `-p1` to `-p6` for a palette slot, `-muted` and `-money` for those variables, and `-success`, `-warning` and `-error` only where the chip reports an outcome. The number in `tag-p2` is the slot, so it is the same color on every host.

Where a theme has fewer than six hues, slots repeat the theme's own published shades. Nothing is invented. Values come from published palettes, with the source in a comment above each theme block. The four accessibility themes (protanopia, deuteranopia, tritanopia, achromatopsia) are built from the deficiency outward instead.

## Themes

A theme is a `.theme-{name}-dark` block and a `.theme-{name}-light` block in `assets/themes.css`, and its name is in `ALLOWED_THEMES` in `src/theme.rs`. The `:root` block repeats gruvbox dark as the default.

- Each block defines every variable the components reference: backgrounds, text, borders, the three accents, the three status colors with their borders, `--color-money`, `--color-stat`, the six palette slots, the eleven syntax slots and the shadows.
- `--color-star` is the color of a starred thing: its star and its marker. Every theme takes its own `--color-warning`, and `--ink-color-star` its warning ink, from a default at the end of the sheet that sits at no specificity, so a theme block may name its own `--color-star` (with its ink) and keep it.
- `--color-stat` is the color of a number shown beside a price, such as a creature's power and toughness. On a dark theme it is `--palette-5`. On a light theme it is `--palette-5` when that reads at least as well as `--color-money` on `--bg-primary`, and otherwise `--palette-5` darkened at the same hue until it does.
- `--ink-<tone>` is the text color for each chip tone: the three accents, `--palette-1` to `--palette-6`, `--text-muted`, `--color-money` and the three status colors. It is the tone itself where the tone reads at 4.6:1 on everything a chip of that tone sits on (its 12% tint over `--bg-primary`, `--bg-sink` and `--bg-raised`, and each background bare), and otherwise the tone moved toward black on a light theme or white on a dark one in OKLab, just far enough to reach it. 4.6 is 4.5 with a margin for the grounds a page paints between those four. The tint and outline stay the tone; only the text takes the ink. A rule that sets `--tone` sets `--tone-ink` beside it, and a component reads `var(--ink-<tone>, <the tone>)`. Any text the kit draws in a tone (a title, a label, a button, a link, a tag) reads the ink the same way, so it reads at 4.5:1 in every theme; a disabled control keeps its dimmed color. Text a component colors from an inline style takes `ink_color(\"--tone\")`.
- `--on-accent-primary`, `--on-color-error`, `--on-color-success` and `--on-color-warning` are the ink for text on a button filled with that tone. Each is the theme's own `--bg-primary` or `--text-primary`, whichever reads better, where that reads at 4.6:1 on the fill and on its hover and press (the fill moved 12% and 20% toward the ink turned inside out); otherwise black or white, whichever reads better.
- Five mana colors, `--mana-white`, `--mana-blue`, `--mana-black`, `--mana-red` and `--mana-green`, for zwipe's mana pips (the named exception in `CLAUDE.md`). Each comes from the theme: a color already in its block, or one from the upstream palette it is named after, never an invented one; the colorblind themes stay inside their own block. Stand-ins stay in the theme: blue may be a teal or aqua, black a dark gray, purple or blue-black, red an orange, green an olive, white a cream or pale yellow. On a light theme white may be the background (zwipe outlines the pip). Such a block also sets `--mana-white-ink: var(--text-primary)`, the ink for a White chip's ring, glyph and picked fill. A host reads it as `var(--mana-white-ink, var(--mana-white))`. On a dark theme black takes a border or muted gray rather than the background. The five should sit about 8 apart in OKLab; achromatopsia uses five gray steps. A `/* mana: ... */` comment above them names any pick that is not obvious.
- Three more are derived from them at the end of the sheet, on whichever element carries the theme class: `--bg-sink` (the background under the panels, darkened on a dark theme and lifted toward white on a light one), and `--grid-line` and `--grid-size` (the grid drawn on the sink).

## Host variables

A host tunes these from its own sheet, on `:root` or any element around the component:

- `--dock-button-size`: the dock's buttons (2.4rem). Toasts clear a dock under them by its measured height (`toast-clear.js`).
- `--heat-color`: the color a heatmap's cells fill toward (`--accent-primary`). Point it at a theme variable so it follows the theme.
- `--heat-pitch`: a unitless pixel count from one heatmap cell to the next (13). `.heat-scroll` turns it into `--heat-scale`, which the grid, the axis and the ghost multiply their pixel sizes by, so a cell stays 11/13 of the pitch. It is unitless because dividing one CSS length by another does not work on iOS WebKit.
- `.theme-thumb`: the box a `ThemeSheet` row's `thumb` renders into, carrying the row's theme class so the preview draws in that theme. The kit only lines it up at the row's right edge; the host sizes what it draws.

## Icons

Every icon is a filled outline on the 24-unit grid, in the text color with no stroke. `.action-dock-icon` sets `fill: currentColor; stroke: none`, and `tests/icon_paths_close.rs` keeps every public path closed.

At its repin a host replaces each stroked path it passes to `DockIcon`, `DockAction` or `IconButton`, or draws in `.action-dock-icon`, with a closed outline. An open line fills as a wedge or draws nothing. A path that has to stay a stroke, such as a caret, takes a class of its own that sets `fill: none` and a stroke, as `.collapse-caret-glyph`, `.nav-dropdown-caret-glyph` and `.external-arrow` do.

## The gates

- `tests/themes_palette.rs`: every theme block carries `--palette-1` to `--palette-6`, `--color-money` and `--color-stat`, each slot reads on the block's `--bg-primary` at 3:1 or better, and `--color-stat` follows its rule above. Pairs closer than 15 in OKLab are printed, never failed, since published colors stay as published. The accessibility themes are the exception: their six are built, so every pair must stay 8 apart under the deficiency they are built for.
- `tests/themes_ink.rs`: every theme block carries an `--ink-<tone>` for each chip tone, each reads at 4.5:1 or better on its tint and bare backgrounds, and a tone that already reads at 4.6 is its own ink. A hue that does not read as text on those grounds carries an `--ink-hue-<hue>` that does. The `:root` defaults carry every ink too. Every block's `--on-*` ink reads at 4.5:1 on its fill at rest, on hover and pressed, and is the theme's own color where one reads.
- `tests/filled_controls.rs`: every button and chip is filled with no outline, and each label reads at 4.5:1 on its fill in every theme: the gray at `--gray-rest`, `--gray-hover` and `--gray-press` on the page and on a raised surface, read from the stylesheet, and the accent and red at rest, hover and press. A sheet's × reads on the page and raised.
- `tests/button_stays_put.rs`: no hover or press rule moves or resizes what it styles, and a raised surface that a layout lays flat on the page reads the page's steps, `--gray-hover-flat` and `--gray-press-flat`.
- `tests/text_ink.rs`: every rule in the kit's sheets that colors text with a chip tone reads it through `var(--ink-<tone>, var(--<tone>))`. Disabled controls are exempt, and so is `:where(.chart-line)`, whose color is a stroke.
- `tests/themes_syntax.rs`: every theme block carries the eleven `--syntax-*` slots, each a hex or one of the block's own palette or text variables. The values are the theme's editor scheme (gruvbox.nvim for Gruvbox, catppuccin/nvim for Catppuccin, and so on), with the source in a `/* syntax: ... */` comment, so code on a host looks like the theme does in an editor. A theme with no editor scheme of its own, such as the terminal-only omarchy themes and the accessibility themes, maps them from its palette. `--syntax-parameter` and `--syntax-member` (function parameters and field access) are `var(--text-primary)` wherever the editor scheme leaves them the plain text color.
- `tests/themes_mana.rs`: every theme block and `:root` carries the five `--mana-*` hexes, `:root` repeating gruvbox dark, and no two of a block's five sit under 3 apart in OKLab. Pairs under 8 are printed, never failed: miasma has no blue, so its olive blue slot sits close to its green.
- `tests/status_colors.rs`: every status variable reference in the crate's own sheets sits under a selector in the test's allowlist, each of which marks an outcome. Decoration that wants a color takes a palette slot. A host holds its own stylesheet to the same rule with `status_uses`.
- `tests/soft_defaults.rs`: every value a host tunes today sits in a `:where()` rule, and no plain rule sets a property that a `:where()` rule sets for the same selector, since that plain rule would beat a host rule of equal specificity whenever the kit's sheet loads last.
- `src/theme.rs`: the theme list and the stylesheet name the same themes, alphabetically, each with both blocks.
