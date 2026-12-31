# Structure

One crate, flat, plus its pure half. Every module is one component or one hook family, and `lib.rs` is the whole public surface. The workspace's default members are both crates, so plain `cargo test` and `cargo clippy` cover both.

```
src/
├── lib.rs               # the exports, the CSS and JS string constants, the kit docs
├── palette_guard.rs     # status_uses: finds status-color references in a stylesheet, for the gates
│
│   # for every host
├── action_bar.rs        # ActionBar: the button row along a screen's bottom
├── action_dock.rs       # ActionDock, DockAction, DockFilter and DockPlace: the floating squircle bar of icon actions
├── banner.rs            # Banner, BannerStatus
├── button.rs            # Button, ButtonVariant
├── chip.rs              # Chip
├── menu_drawer.rs       # MenuDrawer, MenuRow and MenuSquare: an app menu as a side drawer at every width
├── nav_bar.rs           # NavBar, NavCtaIcon and BRAND_RESET_JS
├── nav_dropdown.rs      # NavDropdown
├── page_meta.rs         # PageMeta, SiteMeta: title, description, Open Graph and Twitter tags
├── panel.rs             # Panel: eyebrow, title or a host title bar, rule, body, actions
├── password_input.rs    # PasswordInput with its Show/Hide toggle
├── theme_picker.rs      # ThemePicker, DarkModeButton, ModeIcon
├── theme_ease.rs        # use_theme_ease: a picked theme or font fades in over the page
├── diagram.rs           # DiagramNode, DiagramArrow, DiagramDefs: boxes and arrows in an inline svg
├── entrance.rs          # CountUp, Decode, Figure, Replay: the figures that resolve on arrival
├── feed.rs              # Feed, FeedSection, FeedChannel: the narrow ruled column the sites' text pages share
├── card_viewer.rs       # CardViewer, CardSource: one card brought up off the page over the dimmed rest, styled by CARD_VIEWER_CSS
├── chart_tip.rs         # ChartTip: the chip over a chart's point
├── heat_grid.rs         # HeatGrid: a year of days, a column per week
├── heat_readout.rs      # HeatReadout, use_heat_pick: the tags under a heatmap, a picked day's for a few seconds on touch
├── heat_axis.rs         # HeatWeekdays, use_open_on_newest: the pinned weekday strip and the script that opens on the newest weeks
├── heatmap.rs           # Heatmap, HeatGhost: the whole scroller every host shows, and its loading shape
├── grid_cells.rs        # GridCells: the backdrop as shaded squares that rain in
├── splash.rs            # Splash: the opening overlay, flat on the page color under the host's mark
│
│   # the app kit, styled by APP_CSS
├── bottom_sheet.rs      # BottomSheet, and SheetFrame with SheetWide: the modal and drawer forms a wide window draws it as, and the side drawer it is at every width
├── alert_dialog.rs      # AlertDialog, DialogAction, ActionButton, DialogSpec, and the app-root DialogHost that draws them and answers Escape and Enter
├── page_header.rs       # PageHeader
├── theme_sheet.rs       # ThemeSheet: every theme as a row, a tap saves; arrows walk the rows, Enter closes
├── icons.rs             # the stroke icons and their paths: DockIcon, EyeIcon, EditIcon, CloneIcon, ShareIcon, PLUS, CHECK and the rest
├── held_enter.rs        # what a held Enter may press: its repeats are dropped in a one-line field, and once a drawer, a hint, a menu or a dialog opens or shuts under it
├── hint.rs              # HintDialog, InfoButton, HintLine, HintBullets, HintBullet, HintKey, HintChip, and the ScreenHint slot a screen offers its hint through
├── text_input.rs        # TextInput and FieldLabel: a labeled field with an optional "?" and error line
├── typed_text.rs        # use_typed_text: what a text box holds stays the box's own, for TextInput, PasswordInput and a host's own boxes: written again only when its text moves another way than typing
├── caret_places.rs      # where the caret goes when a filter, or a host's page, changes the text: beside the characters the filter kept
├── overlay_stack.rs     # OverlayBackStack and the use_overlay_back hooks
├── page_leave.rs        # closes an open sheet when the browser's Back or Forward changes the page
├── sheet_exit.rs        # draws a sheet opened from inside MenuDrawer after the drawer
├── lifecycle.rs         # use_app_lifecycle_root and use_on_resume: the app in the foreground or the background, from the page and the host's native events
├── page_kill.rs         # use_page_kill_recovery: a page iOS killed is rebuilt through the host, an overlay with Reload on a repeat
├── os_back.rs           # use_os_back: the iOS edge swipe and Android back, through the overlay stack to the host's go_back; fill_window lays the page over the whole window on iOS 18
├── boot.rs              # BOOT_HEAD, BOOT_BG, BootReveal: the WebView launch hides #main until the styles are in
├── toast_stack.rs       # ToastStack, behind the toast feature, with its optional screen for toasts that leave with it; lib.rs re-exports use_toast, Toasts and ToastOptions beside it
│
│   # the site kit, with the gallery base in SITE_CSS
├── theme_store.rs       # use_persisted_theme: the pick kept in localStorage
├── stats_strip.rs       # StatsStrip: three boxed figures with their source chips
└── gallery.rs           # GalleryFrame, GalleryFooter

orangui-core/src/        # no Dioxus, no web-sys; orangui re-exports what it already exported
├── lib.rs               # the module list
├── number.rs            # with_separators, short
├── chart_math.rs        # curve, area, tip_anchor, peak_indices
├── count_up.rs          # the rolling counter's frames and timing, for CountUp and Figure
├── decode.rs            # the decode's frames, wave fronts and shimmer, for Decode and the splash mark
├── rng.rs               # noise, Xorshift and Lcg: the seeded draws behind the motion
├── grid_rain.rs         # the backdrop's rain in numbers; grid-cells.js draws it and a test holds the two together
├── splash.rs            # the opening's timeline and paced
├── heat.rs              # the heatmap grid's measurements and PICK_MS
├── diagram.rs           # NODE_HEIGHT
├── toast.rs             # QUICK, NORMAL, LONG, and the carry mark
└── theme.rs             # ThemeConfig, ALLOWED_THEMES, THEME_GROUPS, COLORBLIND_THEMES, display_theme_name

assets/
├── themes.css           # 25 themes, a dark block each and a light one for all but the five dark-only themes, gruvbox dark in :root, and the sink and grid mixed from them
├── components.css       # the rules for the components above
├── grid-cells.js        # GridCells' canvas drawing: the rain, then one redraw per theme change
├── splash.js            # Splash on a prerendered page: the whole opening from first paint, before the app is up
├── boot-reveal.js       # BootReveal: shows #main once the linked stylesheets have loaded
├── app.css              # the app shell: screen, page header, alert dialog, settings lists, hints, labels and fields
├── site.css             # the sites: scroll reveal, gallery, footer
├── toast.css            # the toast stack
├── reveal.js            # elements marked data-reveal fade up as they scroll in
├── card-viewer.js       # CardViewer: the card grows from its source, leans, drags, springs home and flies off
├── card_viewer.css      # the card viewer, on its own for a host with cards to show
├── nav-glide.js         # nav items slide to their new places when a neighbor changes width
└── scroll-fade.js       # edge fades for browsers without scroll timelines

tests/
├── themes_palette.rs    # the palette gate on themes.css
├── themes_list.rs       # themes.css defines exactly the listed themes
└── status_colors.rs     # status colors only where they mean an outcome
```

## What is deliberately not here

Anything that knows a host. The crate names no product, no domain model and no route. A Magic card row, a deck chart, a changelog, a product's architecture diagram: those live in the host that owns them, built from the pieces here. If a change needs to know about the host, it belongs in the host.

## Dependencies

- `dioxus` with no platform feature, so any Dioxus target can consume the crate and cargo unifies the host's feature with it.
- `serde` for `ThemeConfig`, in orangui-core, which depends on nothing else.
- On the web, `gloo-timers`, `web-sys` and `serde_json` for the entrance timer and local storage; elsewhere `tokio`'s timer.
- On iOS, `objc2` and `tokio`'s channel for the edge-swipe recognizer; on Android, `jni` and `ndk-context` to open the home screen from a root screen. Those two are the only target-OS dependencies, for `use_os_back` and `use_page_kill_recovery`.
- `dioxus-primitives`, pinned to one commit, only behind the `toast` feature.
