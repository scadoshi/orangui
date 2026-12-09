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

Two variables do the same from your own sheet:

- `--dock-button-size` sizes the dock's buttons (2.4rem by default). Set it on `:root` or an element around both your screens and the `ToastStack`, so the toasts clear the dock by the same size.
- `--on-accent-primary`, `--on-color-error`, `--on-color-success` and `--on-color-warning`, in every theme, are the ink for text on a button filled with that tone. Reuse them for your own filled buttons.

In a confirm dialog the one affirmative action takes the accent fill, a destructive one is red and Cancel is gray. Mark any other choice gray with `ActionButton::neutral()`. A click on the dim never closes a confirm; Escape does.

Your own sheet can load before or after them. The rules the kit sticks to, and the tests that check them, are in [context/](context/).
