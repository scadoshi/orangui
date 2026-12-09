<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/orangutan-dark.png">
  <img src="docs/orangutan-light.png" alt="An orangutan in ASCII art, cropped to the face" width="720">
</picture>

# orangui

The Dioxus UI kit behind my apps and sites. The name is orangutan, a call sign of mine, plus GUI.

It runs in:

- [zwipe](https://github.com/scadoshi/zwipe), the app and zwipe.net
- [cairn](https://github.com/scadoshi/cairn), a counter app
- [portfolio](https://github.com/scadoshi/portfolio), where the [orangui page](https://scottyfermo.com/projects/orangui/) shows every piece live

## Use

```toml
[dependencies]
orangui = { git = "https://github.com/scadoshi/orangui" }
```

Turn on `features = ["toast"]` if you want toasts. Then inline the stylesheets in this order:

1. `THEMES_CSS`
2. `COMPONENTS_CSS`
3. `APP_CSS` for an app, `SITE_CSS` for a site (and `DIALOG_CSS` if the site shows the kit's dialogs)

A client without Dioxus, such as a terminal app, can take the pure half on its own: the number formats, chart math, theme list and the count-up, decode and rain frames, with no Dioxus or browser dependency.

```toml
[dependencies]
orangui-core = { git = "https://github.com/scadoshi/orangui", package = "orangui-core" }
```

Three markers tune the kit's behavior from your own markup:

- `data-hint-anchor` makes an element the spot a `HintDialog` drops from when it opens the hint. A button or link that opens a hint already counts as the anchor. Mark anything else that opens one, and mark a `?` whose label isn't a plain `?` so it lights while its hint shows.
- `data-hint-floor` marks a header bar the hint card must stay below. The kit's `.app-nav` and `.nav-wrapper` and a `.screen`'s `header` count already.
- `.round` keeps a round button round on iOS, where the kit masks buttons and chips to a squircle.

Variables tune it from your own sheet:

- `--dock-button-size` sizes the dock's buttons (2.4rem by default). Set it on `:root` or an element around both your screens and the `ToastStack`, so the toasts clear the dock by the same size.
- `--on-accent-primary`, `--on-color-error`, `--on-color-success` and `--on-color-warning`, in every theme, are the ink for text on a button filled with that tone. Reuse them for your own filled buttons.
- Buttons and chips are filled, never outlined. A `Button` is the neutral gray (the text color at `--gray-rest`, 12%) unless you mark it `primary`, the accent, for the one action a screen or form exists for, or `danger`, the red. Cancel, Back and Close stay gray. A selected `Chip` takes the accent. Inside a raised surface (a dialog, a hint, a side form, a banner) the gray's hover and press ease toward the surface, since deepening it there would drop the text under 4.5:1.
- A sheet is a drawer on the right by default. Set `BottomSheet { side: Pull::Left, .. }` to put it on the left; you can change `side` while it is open (a details drawer stepping between cards so it never covers the one it shows), and it slides in from its new edge, its handle and pull following.
- A sheet's header reads title, then its `?` and any trailing action, then a plain × alone at the right. A form label sits left in the text color.
- `--heat-color` is the color a `Heatmap`'s cells fill toward (the theme's `--accent-primary` by default). Name a theme variable, such as `var(--palette-6)`, so it follows the theme.
- `--heat-pitch` is a unitless number of pixels from one heatmap cell to the next (13 by default). The whole grid, its labels and its loading ghost scale with it, and a cell stays 11/13 of the pitch.

`ThemeSheet` lists every theme for the app's theme by default. To pick something else with it, such as an app icon, hand it your own signal as `theme`, draw each row's preview with `thumb` (it gets the row's theme and renders inside a `.theme-thumb` carrying that theme's class), put a row of your own above the themes with `leading`, controls in the header with `trailing`, and your Save as `children`. `title` names the sheet ("Themes" by default). A `theme` whose name no row has lights no row.

`MenuDrawer` is an app menu as a raised drawer along the right edge at every width: your rows (`MenuRow`, or a `ul` of links, the one with `aria-current="page"` lit) over a row of `MenuSquare` icons. Mark the current screen's row or square `lit` rather than hiding it: the menu never changes between screens. With `NavBar { fold: NavFold::Drawer }`, the hamburger opens a `MenuDrawer` of the bar's links and trailing item in place of the drop-down panel; above the fold they sit in the bar. The bar tells which from whether its hamburger shows, so a host that folds wider with `NAV_FOLD_CSS` gets the same.

`GroupHeading` is a fold group's head: a heading sized to its content holding the `FoldCaret`, your title (a name or pips) and a muted `count`, with no fill until a mouse is over it. You hold the fold state and pass `open` and `on_toggle`; `level: HeadingLevel::H3` makes it an `h3`, and an `accessory` (a price, a button) follows it as blocks 8px apart. `FoldCaret` on its own is the round chevron, pointing right and turning down inside anything marked `aria-expanded="true"`.

Mark a filled row in a list `.list-row`: the text at 6%, the accent tint under a mouse and a slight grow where motion is welcome. Mark a loading ghost `.list-row-ghost` or `aria-hidden` and it stays still.

In a confirm dialog the one affirmative action takes the accent fill, a destructive one is red and Cancel is gray. Mark any other choice gray with `ActionButton::neutral()`. A click on the dim never closes a confirm; Escape does.

Your own sheet can load before or after them. The rules the kit sticks to, and the tests that check them, are in [context/](context/).
