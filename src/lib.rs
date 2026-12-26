//! orangui: a Dioxus UI kit, so every app and site that uses it shares one look.
//!
//! The components depend only on base `dioxus` (no platform features) so any
//! Dioxus target can consume them; a host enables its own web, mobile or
//! desktop feature and cargo unifies. The native pieces, [`use_os_back`] and,
//! behind the `links` feature, `open_url`, branch on the target OS rather
//! than on a Dioxus feature. Styling ships alongside as string
//! constants to inline through `document::Style`: [`THEMES_CSS`] (the 25
//! palettes, each dark and, but for the dark-only five, light) and
//! [`COMPONENTS_CSS`] (the components' rules), then one opt-in sheet per kind of host.
//!
//! Three kits sit on the shared base. The app kit ([`BottomSheet`],
//! [`AlertDialog`] and its [`DialogHost`], [`PageHeader`], [`ThemeSheet`] with [`ThemeRow`],
//! [`ActionDock`] with [`DockAction`] and [`DockFilter`] on the [`icons`],
//! [`TextInput`], the hint pieces with [`HintDialog`], the Font option ([`FontFaces`],
//! [`use_persisted_font`], [`font_first_paint_js`], [`FontChoice`]), the overlay back stack,
//! the OS back bridge [`use_os_back`] with [`fill_window`], the killed-page
//! recovery [`use_page_kill_recovery`], the lifecycle
//! ([`use_app_lifecycle_root`], [`use_on_resume`]), the launch guard ([`BOOT_HEAD`],
//! [`BOOT_BG`], [`BootReveal`]), behind the `toast` feature `ToastStack`
//! with `use_toast`, `Toasts` and `ToastOptions`, and behind the `links`
//! feature `open_url` and `use_in_app_links`, which open
//! links in the in-app browser) is for apps and styled by [`APP_CSS`]. The site kit
//! ([`use_persisted_theme`], [`StatsStrip`], [`GalleryFrame`], [`REVEAL_JS`],
//! [`NAV_GLIDE_JS`], [`SCROLL_FADE_JS`]) is for websites, with the gallery
//! base in [`SITE_CSS`]. [`HeatGrid`] draws a year of days for any surface
//! that shows one, and [`HeatReadout`] names its totals and a picked day.
//! [`Heatmap`] puts them together into the one scroller every host shows.
//! [`LinkButton`] and the [`icons`]' `ExternalArrow` mark a link that leaves, on any surface.
//! [`CardViewer`] brings one card up off any page over the dimmed rest of it, styled by [`CARD_VIEWER_CSS`].
//! [`RowLink`] draws a row in a list of pages, a title over a summary, the whole row one link.
//! [`Feed`], [`FeedSection`] and [`FeedChannel`] lay a page out as one narrow column of ruled
//! sections, for the sites, styled by [`SITE_CSS`].
//!
//! The theme model ([`ThemeConfig`], [`ALLOWED_THEMES`], [`RETIRED_THEMES`], [`THEME_GROUPS`], [`COLORBLIND_THEMES`],
//! [`display_theme_name`]) lives here beside the palettes it names. A host that
//! stores a user's theme elsewhere keeps its own list and checks it against
//! this one in a test.
//!
//! **CSS cascade order matters:** load themes first, then components, then the
//! opt-in sheet (`THEMES_CSS`, then `COMPONENTS_CSS`, then `APP_CSS` or
//! `SITE_CSS`), then the host's own sheet. That order makes component rules
//! resolve theme variables; the host's place in it is a recommendation, not
//! something the kit depends on. Dioxus appends head elements in hook order, so
//! a host that mounts its `document::Link` after the kit's `document::Style`
//! puts its sheet last, and a prerendered page may put it first. Either way,
//! structure sits in plain class rules and the values a host tunes sit in
//! zero-specificity `:where()` rules, which a host rule of class specificity
//! or higher overrides. What the order does not cover is a host's universal or
//! element reset (`* { margin: 0 }`): it would zero the soft defaults, so it
//! goes in a cascade layer, which loses to every unlayered rule:
//!
//! ```css
//! @layer reset { * { margin: 0; padding: 0; } }
//! ```

mod action_bar;
mod action_dock;
mod alert_dialog;
mod banner;
mod boot;
mod bottom_sheet;
mod button;
mod card_viewer;
mod chart_tip;
mod chip;
mod clear_wrap;
mod collapse;
mod diagram;
mod entrance;
mod feed;
mod font;
mod gallery;
mod grid_cells;
mod heat_axis;
mod heat_grid;
mod heat_readout;
mod heatmap;
mod hint;
mod hold_countdown;
mod icon_button;
mod icon_text;
pub mod icons;
mod ink;
mod js_str;
mod lifecycle;
mod link_button;
#[cfg(feature = "links")]
mod links;
mod menu_drawer;
mod more_menu;
mod nav_bar;
mod nav_dropdown;
mod os_back;
mod overlay_stack;
mod page_header;
mod page_keys;
mod page_kill;
mod page_leave;
mod page_meta;
mod palette_guard;
mod panel;
mod password_input;
mod popout;
mod press_hold;
mod release_card;
mod row_link;
mod sheet_exit;
mod sheet_focus;
mod shortcuts_sheet;
mod skeleton;
mod splash;
mod stats_strip;
mod text_input;
mod theme_cursor;
mod theme_ease;
mod theme_picker;
mod theme_search;
mod theme_sheet;
mod theme_store;
#[cfg(feature = "toast")]
mod toast_stack;

pub use action_bar::ActionBar;
pub use action_dock::{ActionDock, DockAction, DockFilter, DockPlace};
pub use alert_dialog::{
    ActionButton, AlertDialog, DialogAction, DialogForm, DialogHost, DialogHostView, DialogSpec,
    use_dialog_host, use_hosted_dialog,
};
pub use banner::{Banner, BannerStatus};
pub use boot::{BOOT_BG, BOOT_HEAD, BootReveal};
pub use bottom_sheet::{
    BottomSheet, Pull, SheetDim, SheetDrag, SheetFrame, SheetHandle, SheetWide, use_sheet_drag,
    use_sheet_drag_toward,
};
pub use button::{Button, ButtonVariant};
pub use card_viewer::{CardSource, CardViewer};
pub use chart_tip::ChartTip;
pub use chip::Chip;
pub use clear_wrap::ClearWrap;
pub use collapse::{
    CollapseAll, CollapseBody, CollapseCaret, CollapseHeader, CollapseSet, Shut, use_collapse_set,
};
pub use diagram::{DIAGRAM_NODE_HEIGHT, DiagramArrow, DiagramDefs, DiagramNode, DiagramTone};
/// The toast handle and its types from `dioxus-primitives`, so a host calls
/// `use_toast` below [`ToastStack`] with no dependency of its own on that crate.
#[cfg(feature = "toast")]
#[doc(no_inline)]
pub use dioxus_primitives::toast::{ToastOptions, ToastType, Toasts, use_toast};
pub use entrance::{CountUp, Decode, Figure, Replay};
pub use feed::{Feed, FeedChannel, FeedSection};
pub use font::{FontChoice, FontFaces, WEB_FONT_FILES, font_first_paint_js, use_persisted_font};
pub use gallery::{GalleryFooter, GalleryFrame};
pub use grid_cells::{GRID_CELLS_JS, GridCells};
pub use heat_axis::{HeatScrollParts, HeatWeekdays, open_on_newest_js, use_open_on_newest};
pub use heat_grid::{
    HEAT_CELL, HEAT_GAP, HEAT_ROWS, HEAT_STEP, HeatCell, HeatGrid, HeatHit, heat_span,
    use_scroll_to_end,
};
pub use heat_readout::{HEAT_PICK_MS, HeatPick, HeatReadout, use_heat_pick};
pub use heatmap::{HEAT_LEFT, HEAT_TOP, HEATMAP_PARTS, HeatGhost, Heatmap};
pub use hint::{
    HintBullet, HintBullets, HintChip, HintDialog, HintKey, HintLine, InfoButton, ScreenHint,
    use_screen_hint, use_screen_hint_slot,
};
pub use hold_countdown::use_hold_countdown;
pub use icon_button::IconButton;
pub use icon_text::{IconText, names_an_icon, spoken};
pub use ink::ink_color;
pub use lifecycle::{
    AppLifecycle, AppPhase, use_app_lifecycle, use_app_lifecycle_root, use_on_resume,
};
pub use link_button::LinkButton;
#[cfg(feature = "links")]
pub use links::{OpenUrlError, open_url, use_in_app_links};
pub use menu_drawer::{MenuDrawer, MenuRow, MenuSquare, use_press_hold};
pub use more_menu::{MORE_DOTS, MORE_OPTIONS, MoreMenu, MoreMenuGhost, MoreMenuItem};
pub use nav_bar::{BRAND_RESET_JS, NavBar, NavCtaIcon};
pub use nav_dropdown::NavDropdown;
#[doc(inline)]
pub use orangui_core::chart_math::{area, curve, peak_indices, tip_anchor};
#[doc(inline)]
pub use orangui_core::font::Font;
#[doc(inline)]
pub use orangui_core::number::with_separators;
#[doc(inline)]
pub use orangui_core::page_keys::{
    CARD, IN_THEMES, KeyGroup, KeyRow, NAVIGATION, PAGE, PageKey, SWIPE, page_groups,
};
#[doc(inline)]
pub use orangui_core::theme::{
    ALLOWED_THEMES, COLORBLIND_THEMES, DARK_ONLY_THEMES, DEFAULT_THEME, FoundGroup, RETIRED_THEMES,
    THEME_GROUPS, ThemeConfig, ThemeGroup, current_theme, display_theme_name, filter_theme_groups,
    is_dark_only, theme_classes, top_theme,
};
#[doc(inline)]
pub use orangui_core::toast::{
    CARRY_MARK as TOAST_CARRY_MARK, LIFE as TOAST_LIFE, LONG as TOAST_LONG, NORMAL as TOAST_NORMAL,
    QUICK as TOAST_QUICK, carry_title,
};
pub use os_back::{fill_window, use_os_back};
pub use overlay_stack::{
    OVERLAY_Z, OverlayBackStack, OverlayLift, overlay_z, use_overlay_back, use_overlay_back_action,
    use_overlay_back_stack,
};
pub use page_header::PageHeader;
pub use page_keys::{
    COMPUTER_QUERY, POINTER_QUERY, PRESSED_KEY, PageKeys, THEMES_ACTION, open_themes_js,
    use_computer, use_page_keys, use_pointer,
};
pub use page_kill::{REPEAT_WINDOW, use_page_kill_recovery};
pub use page_meta::{PageMeta, SiteMeta};
pub use palette_guard::{StatusUse, status_uses};
pub use panel::Panel;
pub use password_input::PasswordInput;
pub use release_card::{ReleaseCard, ReleaseTag};
pub use row_link::{RowLevel, RowLink};
pub use sheet_focus::{OpenFocus, use_sheet_entry, use_sheet_focus, use_sheet_keys};
pub use shortcuts_sheet::{
    PageShortcuts, SHORTCUTS_TITLE, ShortcutGroup, ShortcutRow, ShortcutsSheet,
};
pub use skeleton::{GhostText, Skeleton, SkeletonBar};
pub use splash::{SPLASH_JS, Splash, SplashGate};
pub use stats_strip::StatsStrip;
pub use text_input::{FieldLabel, TextInput};
pub use theme_ease::use_theme_ease;
pub use theme_picker::{
    DARK_ONLY_LABEL, DarkModeButton, ModeIcon, ModePair, ModeSquare, PaletteIcon, ThemePicker,
};
pub use theme_sheet::{ThemeRow, ThemeSheet};
pub use theme_store::use_persisted_theme;
#[cfg(feature = "toast")]
pub use toast_stack::{LiveToasts, ToastStack, use_live_toasts};

/// The more options menu's rules, for [`MoreMenu`] and the popout it drops: on their own,
/// so a host that has its own leaves them out. Load it after [`COMPONENTS_CSS`].
pub const MORE_MENU_CSS: &str = include_str!("../assets/more_menu.css");
/// The card viewer's rules, for [`CardViewer`], on their own since only a host with cards to show
/// needs them. Load it after [`COMPONENTS_CSS`].
pub const CARD_VIEWER_CSS: &str = include_str!("../assets/card_viewer.css");
/// The shared component rules, the `NavBar`'s hamburger-width rules
/// ([`NAV_FOLD_CSS`]) among them under `@media (max-width: 60rem)`.
pub const COMPONENTS_CSS: &str = concat!(
    include_str!("../assets/components.css"),
    "\n@media (max-width: 60rem) {\n",
    include_str!("../assets/nav_fold.css"),
    "}\n"
);
/// The `NavBar`'s hamburger-width rules: the toggle in place of the bar's links
/// and the narrow shape of what stays beside it. [`COMPONENTS_CSS`]
/// already holds them under `@media (max-width: 60rem)`; a host whose bar
/// needs more room adds them under its own wider query, after
/// `COMPONENTS_CSS`, to fold sooner.
pub const NAV_FOLD_CSS: &str = include_str!("../assets/nav_fold.css");
/// The 25 theme palettes, each dark and, but for the dark-only five, light.
pub const THEMES_CSS: &str = include_str!("../assets/themes.css");
/// The apps' keyboard inset: the strip of the page the on-screen keyboard
/// hides, in pixels, kept in `--keyboard-inset` on the root, which the
/// `.action-dock` rules in [`COMPONENTS_CSS`] add to the dock's bottom so it
/// rises above the keyboard. Inline it once with `document::Script`; it does
/// nothing where the visual viewport API is missing.
pub const KEYBOARD_INSET_JS: &str = include_str!("../assets/keyboard-inset.js");
/// The sites' scroll reveal: elements marked `data-reveal` (every [`Panel`])
/// that start below the fold fade up as they scroll in. Inline it with
/// `document::Script`; [`SITE_CSS`] styles the `.reveal-pending` and
/// `.reveal-in` classes it sets.
pub const REVEAL_JS: &str = include_str!("../assets/reveal.js");
/// The sites' nav glide: the children of every element marked
/// `data-nav-glide` (the [`NavBar`] links and persistent slot, and the
/// [`ThemePicker`]) slide to their new places when a neighbor changes width.
/// Inline it with `document::Script`.
pub const NAV_GLIDE_JS: &str = include_str!("../assets/nav-glide.js");
/// The sites' scroll fade for browsers without scroll timelines (Firefox,
/// older Safari): sets the edge fades on every `.scroll-fade-x`,
/// `.diagram-scroll` and `.scroll-fade-y` from the
/// scroll position, which [`COMPONENTS_CSS`] animates where it can, and does
/// nothing elsewhere. Inline it with `document::Script`.
pub const SCROLL_FADE_JS: &str = include_str!("../assets/scroll-fade.js");
/// The apps' header that hides as the content scrolls: a `.header-hides` child of a `.screen`
/// slides up point for point as its `.screen-content` scrolls down, its children fading into its
/// background, and comes back the same way on any scroll up; at the top, and on content too short
/// to scroll it all the way away, it is fully shown. It
/// holds still while a drawer or a dialog is open. The header pads the status bar's inset itself
/// and keeps that part over the strip. [`APP_CSS`] holds its fade.
///
/// The sites' header does the same as the page itself scrolls: a [`NavBar`] with
/// `hides_on_scroll`, wherever its hamburger shows. The whole bar fades, its line too, and once
/// the finger is off and the page has rested 140ms partway it eases to the nearer end. It stays
/// shown while a drawer or a dialog is open, while the keyboard's focus is in it and on a page too
/// short to scroll it away, and a new window width shows it whole at once. [`COMPONENTS_CSS`]
/// holds its styles.
///
/// Inline it once with `document::Script`.
pub const HEADER_HIDE_JS: &str = include_str!("../assets/header-hide.js");
/// The sites' shared base: the scroll reveal for [`REVEAL_JS`], the gallery
/// ([`GalleryFrame`], [`GalleryFooter`]) and the footer (`.site-footer`),
/// for the websites only. Load it after [`COMPONENTS_CSS`].
pub const SITE_CSS: &str = include_str!("../assets/site.css");
/// The app shell's rules: the screen and page header ([`SCREEN_CSS`]), then
/// the settings lists and hints, then the alert dialog's ([`DIALOG_CSS`]), for
/// the apps only. Load it after [`COMPONENTS_CSS`]. Sites leave it out: they
/// style these class names their own way.
pub const APP_CSS: &str = concat!(
    include_str!("../assets/screen.css"),
    include_str!("../assets/app.css"),
    "\n",
    include_str!("../assets/dialog.css")
);
/// The app screen's frame and page header ([`PageHeader`]): `.screen`, its
/// scrolling `.screen-content` and the header's corner buttons. The head of
/// [`APP_CSS`], and on its own for a site that opens an app screen over its
/// page; such a site scopes it to that screen, since it styles `.page-header`
/// its own way.
pub const SCREEN_CSS: &str = include_str!("../assets/screen.css");
/// The alert dialog's rules ([`AlertDialog`], drawn by [`DialogHostView`]):
/// part of [`APP_CSS`], and on its own for a site that shows the kit's
/// dialogs. Load it after [`COMPONENTS_CSS`].
pub const DIALOG_CSS: &str = include_str!("../assets/dialog.css");
/// The toast stack's rules, for [`ToastStack`]. Load it after the app's own
/// stylesheet.
#[cfg(feature = "toast")]
pub const TOAST_CSS: &str = include_str!("../assets/toast.css");
/// Fades a leaving toast out from where it sat, drifting it up a little (only fading under
/// reduced motion), since the toast library takes its element out of the page outright, and
/// glides the toasts that stay to their new places as one arrives or leaves.
/// [`ToastStack`] installs it once a page.
#[cfg(feature = "toast")]
pub const TOAST_LEAVE_JS: &str = include_str!("../assets/toast-leave.js");
/// Eases each toast to the width it takes when the stack changes, a toast arriving or leaving or
/// the stack opening or closing, rather than letting it jump there. [`ToastStack`] installs it
/// once a page.
#[cfg(feature = "toast")]
pub const TOAST_WIDTH_JS: &str = include_str!("../assets/toast-width.js");
/// Lifts the toast stack off its corner only while a shown dock sits under it, by the dock's
/// height and one gap, measured from where each dock is at the page's width.
/// [`ToastStack`] installs it once a page.
#[cfg(feature = "toast")]
pub const TOAST_CLEAR_JS: &str = include_str!("../assets/toast-clear.js");
