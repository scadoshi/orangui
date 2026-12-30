//! A centered dialog for the apps: a title, a body and a row of actions over
//! a dim. Styled by `assets/app.css`.
//!
//! A `position: fixed` overlay inside a screen's scroll container gets
//! trapped by it in a mobile WebView, and the dim stops at the content
//! column. So dialogs draw at the app root: the host provides a
//! [`DialogHost`] from [`use_dialog_host`] and mounts [`DialogHostView`]
//! beside its router, and a dialog anywhere below describes itself into the
//! host with [`AlertDialog`] or [`use_hosted_dialog`].
//!
//! Closing fades the dim and the dialog out before they leave the DOM, and a
//! clear layer over the page takes every press for the double-click window, so
//! the second press of a double tap never lands on what was under the dialog.
//! Every label is the host's: the kit draws the buttons it is given.
//!
//! A click on the dim does nothing, so a stray tap never drops a confirm. On
//! a keyboard, Escape closes the open dialog, and Enter runs its first enabled non-danger primary action, if it
//! has one, unless a button or link inside the dialog has focus and answers
//! Enter itself. Enter never reaches the page under an open dialog.
//!
//! The spec is built once, when the dialog opens. An action that has to
//! change while it shows (a countdown, a field that must not be empty, a
//! request in flight) is a [`DialogAction::Button`] built from an
//! [`ActionButton`], whose label and disabled state are signals the host
//! owns.

use std::cell::RefCell;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::dioxus_core::Runtime;
use dioxus::prelude::*;
use dioxus::signals::{Owner, SyncStorage, UnsyncStorage};

use crate::held_enter::install_held_enter;
use crate::icons::{DockIcon, ExternalArrow};
use crate::press_hold::HOLD_SENT_JS;
use crate::sheet_focus::QUIET_FOCUS_JS;
use crate::use_overlay_back;

/// One button in a dialog's action row. `Dismiss`, `Confirm`, `Link` and
/// `Icon` close the dialog; a [`Button`](DialogAction::Button) closes it or
/// not, as its [`ActionButton`] says.
///
/// Exhaustive on purpose: hosts read an action row back by naming every kind, so a new kind
/// should fail those matches until each decides what it shows.
#[derive(Clone, PartialEq, Debug)]
pub enum DialogAction {
    /// Closes the dialog and does nothing else: Cancel, Got it.
    Dismiss(String),
    /// Closes the dialog, then runs `on_confirm`. `danger` draws it in the
    /// error color, for an action that cannot be undone.
    Confirm {
        /// The button's text.
        label: String,
        /// Marks the action as destructive.
        danger: bool,
        /// Runs after the dialog starts closing.
        on_confirm: Callback<()>,
    },
    /// A link styled as a button, and the dialog closes. It opens in a new
    /// tab, which an app's WebView hands to the system browser, except a
    /// `mailto:` link in the browser.
    Link {
        /// The link's text.
        label: String,
        /// Where it goes.
        href: String,
    },
    /// A button the host drives: disabled from a signal, relabeled from a
    /// signal, running async work under a busy label, or leaving the dialog
    /// open. See [`ActionButton`].
    Button(ActionButton),
    /// A small icon button, drawn as the kit's icon buttons are
    /// (`btn-action btn-icon` around a [`DockIcon`](crate::icons::DockIcon)),
    /// with the `alert-dialog-icon` class. It closes the dialog, then runs
    /// `on_click`, as [`Confirm`](DialogAction::Confirm) does. Enter never
    /// presses it, and it never counts against a lone dismiss button.
    Icon {
        /// Its name for a screen reader and its tooltip.
        label: String,
        /// The icon, one SVG path as [`DockIcon`](crate::icons::DockIcon) takes.
        path: &'static str,
        /// Runs after the dialog starts closing.
        on_click: Callback<()>,
    },
}

impl From<ActionButton> for DialogAction {
    fn from(button: ActionButton) -> Self {
        DialogAction::Button(button)
    }
}

/// The future an [`ActionButton::busy`] handler returns: `true` closes the
/// dialog, `false` keeps it open.
type BusyFuture = Pin<Box<dyn Future<Output = bool>>>;

/// What clicking an [`ActionButton`] does.
#[derive(Clone)]
enum Run {
    /// Starts closing the dialog, then runs the handler.
    Close(Rc<RefCell<dyn FnMut()>>),
    /// Runs the handler; the dialog stays open.
    StayOpen(Rc<RefCell<dyn FnMut()>>),
    /// Shows the busy label and holds the dialog open while the future runs,
    /// then closes it if the future returns `true`.
    Busy {
        label: String,
        work: Rc<RefCell<dyn FnMut() -> BusyFuture>>,
    },
}

impl PartialEq for Run {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Run::Close(a), Run::Close(b)) | (Run::StayOpen(a), Run::StayOpen(b)) => {
                Rc::ptr_eq(a, b)
            }
            (Run::Busy { label: la, work: a }, Run::Busy { label: lb, work: b }) => {
                la == lb && Rc::ptr_eq(a, b)
            }
            _ => false,
        }
    }
}

/// How an [`ActionButton`] with a handler is drawn: the accent fill of the
/// dialog's confirm, the gray of a secondary choice, or the error fill of an
/// action that cannot be undone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tone {
    Affirm,
    Neutral,
    Danger,
}

/// A dialog action whose state can change while the dialog shows. Build one
/// with [`ActionButton::new`] and the methods below, and pass it as
/// `DialogAction::Button(..)` or `.into()`.
///
/// With no handler it closes the dialog, like [`DialogAction::Dismiss`].
/// The label and the disabled state are read from signals the host owns, so
/// they update in place; the dialog reads them when it draws, never at open.
///
/// ```
/// # use dioxus::prelude::*;
/// # use orangui::{ActionButton, DialogAction};
/// # fn _f(seconds: Signal<u8>, mut flipped: Signal<bool>) {
/// // Disabled through a countdown, relabeled each second.
/// let label = use_memo(move || match seconds() {
///     0 => "Delete".to_string(),
///     n => format!("Delete ({n})"),
/// });
/// let delete: DialogAction = ActionButton::new("Delete")
///     .danger()
///     .live_label(label)
///     .disabled(use_memo(move || seconds() > 0))
///     .on_click(|| { /* runs as the dialog closes */ })
///     .into();
/// // A toggle that leaves the dialog open.
/// let flip: DialogAction = ActionButton::new("Flip")
///     .stay_open(move || flipped.toggle())
///     .into();
/// # }
/// ```
#[derive(Clone, PartialEq)]
pub struct ActionButton {
    label: String,
    live_label: Option<ReadSignal<String>>,
    tone: Tone,
    disabled: Option<ReadSignal<bool>>,
    /// The disabled state [`settle`](Self::settle) kept, once `disabled` is gone.
    settled_disabled: bool,
    run: Option<Run>,
}

impl fmt::Debug for ActionButton {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ActionButton")
            .field("label", &self.label)
            .field("live_label", &self.live_label.is_some())
            .field("tone", &self.tone)
            .field("disabled", &self.disabled.is_some())
            .field("settled_disabled", &self.settled_disabled)
            .field("run", &self.run.is_some())
            .finish()
    }
}

impl ActionButton {
    /// A button with this text that closes the dialog.
    pub fn new(label: impl Into<String>) -> Self {
        ActionButton {
            label: label.into(),
            live_label: None,
            tone: Tone::Affirm,
            disabled: None,
            settled_disabled: false,
            run: None,
        }
    }

    /// Draws the button in the error color, for an action that cannot be
    /// undone.
    #[must_use]
    pub fn danger(mut self) -> Self {
        self.tone = Tone::Danger;
        self
    }

    /// Draws a button with a handler in gray, as Cancel is, for a choice
    /// that is neither the dialog's confirm nor destructive, such as "Keep
    /// mine" beside "Use theirs". Enter never presses it. A button without a
    /// handler is gray already.
    ///
    /// ```
    /// # use dioxus::prelude::*;
    /// # use orangui::{ActionButton, DialogAction};
    /// # fn _f(mut kept: Signal<bool>) {
    /// let keep: DialogAction = ActionButton::new("Keep mine")
    ///     .neutral()
    ///     .on_click(move || kept.set(true))
    ///     .into();
    /// # }
    /// ```
    #[must_use]
    pub fn neutral(mut self) -> Self {
        self.tone = Tone::Neutral;
        self
    }

    /// Takes the text from `label` while the dialog shows, in place of the
    /// text given to [`new`](Self::new), which stays as the fallback once the
    /// signal is gone.
    ///
    /// ```
    /// # use dioxus::prelude::*;
    /// # use orangui::ActionButton;
    /// # fn _f(seconds: Signal<u8>) {
    /// let label = use_memo(move || format!("Delete ({})", seconds()));
    /// let delete = ActionButton::new("Delete").live_label(label);
    /// # }
    /// ```
    #[must_use]
    pub fn live_label(mut self, label: impl Into<ReadSignal<String>>) -> Self {
        self.live_label = Some(label.into());
        self
    }

    /// Disables the button while `disabled` is true. A `Signal<bool>` passes
    /// as it is; a condition over other state passes as a `use_memo`.
    ///
    /// ```
    /// # use dioxus::prelude::*;
    /// # use orangui::ActionButton;
    /// # fn _f(name: Signal<String>) {
    /// let save = ActionButton::new("Save")
    ///     .disabled(use_memo(move || name().trim().is_empty()));
    /// # }
    /// ```
    #[must_use]
    pub fn disabled(mut self, disabled: impl Into<ReadSignal<bool>>) -> Self {
        self.disabled = Some(disabled.into());
        self
    }

    /// Starts closing the dialog, then runs `handler`, as
    /// [`DialogAction::Confirm`] does.
    ///
    /// ```
    /// # use dioxus::prelude::*;
    /// # use orangui::ActionButton;
    /// # fn _f(mut saved: Signal<bool>) {
    /// let save = ActionButton::new("Save").on_click(move || saved.set(true));
    /// # }
    /// ```
    #[must_use]
    pub fn on_click(mut self, handler: impl FnMut() + 'static) -> Self {
        self.run = Some(Run::Close(Rc::new(RefCell::new(handler))));
        self
    }

    /// Runs `handler` and leaves the dialog open, for a toggle inside it.
    ///
    /// ```
    /// # use dioxus::prelude::*;
    /// # use orangui::ActionButton;
    /// # fn _f(mut flipped: Signal<bool>) {
    /// let flip = ActionButton::new("Flip").stay_open(move || flipped.toggle());
    /// # }
    /// ```
    #[must_use]
    pub fn stay_open(mut self, handler: impl FnMut() + 'static) -> Self {
        self.run = Some(Run::StayOpen(Rc::new(RefCell::new(handler))));
        self
    }

    /// Runs `work` with the dialog held open: the button shows `busy_label`,
    /// and every action and Escape are inert until the future finishes (the
    /// OS back gesture still closes it). It resolves to `true` to close the
    /// dialog, or `false` to keep it open with its body as it was, for a
    /// request that failed. Work that outlives its dialog changes nothing in
    /// the one opened next.
    ///
    /// ```
    /// # use dioxus::prelude::*;
    /// # use orangui::ActionButton;
    /// # async fn clone_deck(_name: String) -> Result<(), ()> { Ok(()) }
    /// # fn _f(name: Signal<String>) {
    /// let save = ActionButton::new("Save")
    ///     .disabled(use_memo(move || name().trim().is_empty()))
    ///     .busy("Cloning...", move || async move {
    ///         clone_deck(name()).await.is_ok()
    ///     });
    /// # }
    /// ```
    #[must_use]
    pub fn busy<F>(
        mut self,
        busy_label: impl Into<String>,
        mut work: impl FnMut() -> F + 'static,
    ) -> Self
    where
        F: Future<Output = bool> + 'static,
    {
        let work = move || -> BusyFuture { Box::pin(work()) };
        self.run = Some(Run::Busy {
            label: busy_label.into(),
            work: Rc::new(RefCell::new(work)),
        });
        self
    }

    /// The text and whether the button takes clicks, given what the dialog's
    /// actions are doing.
    fn face(&self, activity: Activity) -> (String, bool) {
        let label = match (&self.run, activity) {
            (Some(Run::Busy { label, .. }), Activity::ThisRunning) => label.clone(),
            _ => self
                .live_label
                .and_then(|l| l.try_read().ok().map(|l| l.clone()))
                .unwrap_or_else(|| self.label.clone()),
        };
        let disabled = self.settled_disabled
            || self
                .disabled
                .is_some_and(|d| d.try_read().is_ok_and(|d| *d));
        (label, !(disabled || activity != Activity::Idle))
    }

    /// Keeps the label and the disabled state as they are and lets go of the signals behind
    /// them. For a screen on its way out: reading a `ReadSignal` whose scope is gone panics,
    /// `try_read` included.
    fn settle(&mut self) {
        if let Some(label) = self.live_label.take()
            && let Ok(label) = label.try_peek()
        {
            self.label.clone_from(&label);
        }
        if let Some(disabled) = self.disabled.take() {
            self.settled_disabled = disabled.try_peek().is_ok_and(|d| *d);
        }
    }
}

/// What a dialog's actions are doing, from one button's point of view.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Activity {
    /// Nothing is running.
    Idle,
    /// This button's own busy work is running.
    ThisRunning,
    /// Another action's busy work is running.
    OtherRunning,
}

/// What a dialog draws: its title, its body, and its actions left to right.
#[derive(Clone, PartialEq, Debug)]
pub struct DialogSpec {
    /// The heading.
    pub title: String,
    /// The body, inside the scrolling `.alert-dialog-description`.
    pub body: Element,
    /// The action row.
    pub actions: Vec<DialogAction>,
    /// How it shows: a centered dialog over a dim, or a hint dropped from its "?".
    pub form: DialogForm,
}

/// How a hosted dialog shows.
///
/// Exhaustive on purpose: the host view draws each form its own way.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum DialogForm {
    /// Centered over a dimmed, blurred page that ignores clicks.
    #[default]
    Modal,
    /// A floating card dropped from whatever opened it (the button, link or `[data-hint-anchor]`
    /// clicked just before), or near the top when nothing did, never over the status bar or the
    /// app's header (`.app-nav`, `.nav-wrapper`, a `.screen`'s `header`, or `[data-hint-floor]`).
    /// No dim: a click outside, its ×, or Escape closes it. An opener that is a "?" (a `?` label,
    /// `.info-button`, `.page-header-corner` or `[data-hint-anchor]`) stays lit while it shows.
    /// Phones draw it the screen's width less a margin.
    Hint,
}

/// The state of a screen that went away under its dialog, kept alive until the dialog has faded
/// out and its running work is done, since the body and the work may still read and write it.
/// Empty while the screen is up.
#[derive(Default)]
struct KeptState(RefCell<Vec<(Owner<UnsyncStorage>, Owner<SyncStorage>)>>);

impl KeptState {
    /// Keeps the state of the current scope and each one above it, up to `host`'s, which
    /// outlives the dialog.
    fn keep_up_to(&self, host: ScopeId) {
        let Some(runtime) = Runtime::try_current() else {
            return;
        };
        let mut scope = runtime.try_current_scope_id();
        let mut kept = Vec::new();
        while let Some(id) = scope.filter(|id| *id != host) {
            kept.push((runtime.scope_owner(id), runtime.scope_owner(id)));
            scope = runtime.parent_scope(id);
        }
        self.0.replace(kept);
    }
}

/// The dialog on screen, with the owner that put it there.
#[derive(Clone)]
struct Shown {
    spec: DialogSpec,
    owner: u64,
    /// Which opening this is. Work begun in one opening leaves every other alone.
    opening: u64,
    /// The owner's close: sets its open signal false.
    close: Callback<()>,
    /// Fading out; inert until the animation ends and the slot clears.
    leaving: bool,
    /// The index of the action whose busy work is running.
    running: Option<usize>,
    /// Holds the owner's state once its screen is gone.
    kept: Rc<KeptState>,
}

/// The app root's dialog slot. A `Copy` handle; create it with
/// [`use_dialog_host`], provide it with `use_context_provider` above the
/// router, and mount [`DialogHostView`] beside the router.
#[derive(Clone, Copy)]
pub struct DialogHost {
    slot: Signal<Option<Shown>>,
    /// The number of the last close, while its press hold covers the page.
    hold: Signal<Option<u64>>,
}

/// Creates the dialog slot.
#[must_use]
pub fn use_dialog_host() -> DialogHost {
    DialogHost {
        slot: use_signal(|| None),
        hold: use_signal(|| None),
    }
}

impl fmt::Debug for DialogHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DialogHost").finish_non_exhaustive()
    }
}

impl DialogHost {
    /// Starts the fade out of `owner`'s dialog and, if it started, sets the
    /// owner's `close` and then runs `then`: what a `Confirm` or an `Icon`
    /// does on a click.
    fn close_then(self, owner: u64, close: Callback<()>, then: Callback<()>) {
        if self.leave(owner) {
            close.call(());
            then.call(());
        }
    }

    /// Starts the fade out of `owner`'s dialog and the press hold over the
    /// page, if it is the one showing and is not already leaving, and gives
    /// back the focus a modal took. Returns whether it started.
    fn leave(self, owner: u64) -> bool {
        let mut slot = self.slot;
        let form = slot
            .peek()
            .as_ref()
            .filter(|s| s.owner == owner && !s.leaving)
            .map(|s| s.spec.form);
        if form.is_some()
            && let Some(shown) = slot.write().as_mut()
        {
            shown.leaving = true;
            let mut hold = self.hold;
            hold.set(Some(NEXT_HOLD.fetch_add(1, Ordering::Relaxed)));
        }
        // Moving focus can run a host's blur listener at once, so nothing is borrowed here.
        if form == Some(DialogForm::Modal) {
            document::eval(&format!("{QUIET_FOCUS_JS} {DIALOG_SHUT_JS}"));
        }
        form.is_some()
    }

    /// Closes `owner`'s dialog as its screen goes away, with the buttons as they last read and
    /// the screen's state in `kept`. Called as the screen drops, while its state is still there.
    fn screen_left(self, owner: u64, kept: &KeptState) {
        kept.keep_up_to(self.slot.origin_scope());
        let mut slot = self.slot;
        let mine = slot.peek().as_ref().is_some_and(|s| s.owner == owner);
        if mine && let Some(shown) = slot.write().as_mut() {
            for action in &mut shown.spec.actions {
                if let DialogAction::Button(button) = action {
                    button.settle();
                }
            }
        }
        self.leave(owner);
    }

    /// The number of the opening showing or fading out, if it is `owner`'s.
    fn opening(self, owner: u64) -> Option<u64> {
        self.slot
            .peek()
            .as_ref()
            .filter(|s| s.owner == owner)
            .map(|s| s.opening)
    }

    /// Runs a click on `owner`'s action `index`, which [`ActionButton`]'s
    /// `run` describes: `None` closes the dialog, the rest as each says.
    /// Does nothing once the dialog is leaving.
    fn activate(self, owner: u64, close: Callback<()>, index: usize, run: Option<&Run>) {
        let Some(kept) = self
            .slot
            .peek()
            .as_ref()
            .filter(|s| s.owner == owner && !s.leaving)
            .map(|s| Rc::clone(&s.kept))
        else {
            return;
        };
        match run {
            None => {
                if self.leave(owner) {
                    close.call(());
                }
            }
            Some(Run::Close(handler)) => {
                if self.leave(owner) {
                    close.call(());
                    (handler.borrow_mut())();
                }
            }
            Some(Run::StayOpen(handler)) => (handler.borrow_mut())(),
            Some(Run::Busy { work, .. }) => {
                let opening = self.opening(owner);
                let work = (work.borrow_mut())();
                self.set_running(owner, Some(index));
                spawn(async move {
                    let done = work.await;
                    // Back can close the dialog while the work runs, and its owner can open it
                    // again: that opening is not this work's to close or to relabel.
                    if self.opening(owner) != opening {
                        return;
                    }
                    // Work that closes the dialog keeps its busy label through the fade out, so
                    // the button never shows its own label again as the dialog leaves.
                    if done && self.leave(owner) {
                        close.call(());
                    } else {
                        self.set_running(owner, None);
                    }
                    drop(kept);
                });
            }
        }
    }

    /// Marks `owner`'s action `index` as running busy work, or clears it with
    /// `None`. Does nothing once another dialog holds the slot.
    fn set_running(self, owner: u64, index: Option<usize>) {
        let mut slot = self.slot;
        let mine = slot.peek().as_ref().is_some_and(|s| s.owner == owner);
        if mine && let Some(shown) = slot.write().as_mut() {
            shown.running = index;
        }
    }
}

static NEXT_OWNER: AtomicU64 = AtomicU64::new(1);

/// Numbers each opening of a dialog.
static NEXT_OPENING: AtomicU64 = AtomicU64::new(1);

/// Numbers each close, so a second one within the hold starts its own.
static NEXT_HOLD: AtomicU64 = AtomicU64::new(1);

/// Whether a [`DialogAction::Link`] to `href` opens in a new tab, with
/// `rel="noopener noreferrer"`: always in an app, whose WebView hands it to
/// the system browser, and in the browser for anything but a `mailto:` link,
/// so the page keeps its state. A `mailto:` link never leaves the page, and a
/// new tab for it would stay blank.
fn link_opens_tab(href: &str) -> bool {
    cfg!(not(target_arch = "wasm32")) || !href.starts_with("mailto:")
}

/// The page-wide keys for an open dialog, installed once per page by [`DialogHostView`]. Escape
/// clicks the dialog's hidden escape button, so it closes the dialog and holds while busy work
/// runs, or the open dim when a host's own dialog has no such button; on an open hint it clicks
/// the hint's ×. Either way it is marked taken, so a sheet under the dialog or the hint stays
/// open. No other key is the hint's. Enter clicks the first enabled `.alert-dialog-action`, which
/// is a non-danger `Confirm` or a non-danger [`ActionButton`] with a handler. With none, and every
/// action an enabled dismiss button (an `OK` or `Close`), it clicks the first, so the dialog
/// closes; a danger action or a [`DialogAction::Link`] among them leaves Enter doing nothing.
/// Either way the page under the dialog never sees it, and a focused button or link inside the
/// dialog keeps its own Enter. The repeats of a held Enter press nothing while a dialog is open,
/// wherever the key went down; in a text area of a dialog that was already open they type lines.
/// Tab and Shift+Tab go round the dialog's own controls, never to the page under it. With no dialog
/// open the keys pass through, except the repeats of an Enter that was down while one was open:
/// they press nothing, since focus is back on what opened it. Focus going into a hosted dialog
/// leaves what had it in `window.__oranguiDialogFrom`, for [`DIALOG_SHUT_JS`].
const DIALOG_KEYS_JS: &str = r#"
if (!window.__oranguiDialogKeys) {
    window.__oranguiDialogKeys = true;
    let pressedInDialog = false;
    document.addEventListener('keydown', (e) => {
        const dialog = document.querySelector('.alert-dialog[data-state="open"]');
        if (!e.repeat) pressedInDialog = !!dialog;
        else if (dialog) pressedInDialog = true;
        if (!dialog) {
            if (e.repeat && e.key === 'Enter' && pressedInDialog) {
                e.preventDefault();
                e.stopPropagation();
                return;
            }
            const hint = document.querySelector('.hint-popover[data-state="open"]');
            if (hint && e.key === 'Escape') {
                e.preventDefault();
                hint.querySelector('.hint-close').click();
            }
            return;
        }
        if (e.key === 'Escape') {
            // Taken, busy or not: the dialog redraws before the sheet's own key listener runs, which
            // then finds the sheet on top.
            e.preventDefault();
            // The kit's dialogs carry a hidden escape button; a host's own dialog without one
            // closes the way a click on its dim does.
            const escape = dialog.querySelector('.alert-dialog-escape');
            const overlay = document.querySelector('.alert-dialog-overlay[data-state="open"]');
            if (escape) escape.click();
            else if (overlay) overlay.click();
            return;
        }
        if (e.key === 'Tab') {
            const items = [...dialog.querySelectorAll('a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])')].filter((el) => el.offsetParent !== null && el.tabIndex >= 0 && !el.closest('[inert]') && getComputedStyle(el).visibility !== 'hidden');
            if (!items.length) return;
            e.preventDefault();
            const at = items.indexOf(document.activeElement);
            const next = at < 0 ? (e.shiftKey ? items[items.length - 1] : items[0]) : items[(at + (e.shiftKey ? items.length - 1 : 1)) % items.length];
            next.focus();
            return;
        }
        if (e.key !== 'Enter' || e.isComposing) return;
        const focus = document.activeElement;
        if (e.repeat) {
            // A text area in the dialog types its lines; anything else would be a press.
            if (focus && focus.tagName === 'TEXTAREA' && dialog.contains(focus)) return;
            e.preventDefault();
            e.stopPropagation();
            return;
        }
        const onControl = focus && (focus.tagName === 'BUTTON' || focus.tagName === 'A');
        if (onControl && dialog.contains(focus)) return;
        e.preventDefault();
        e.stopPropagation();
        const primary = dialog.querySelector('.alert-dialog-actions .alert-dialog-action:not([disabled])');
        if (primary) { primary.click(); return; }
        const actions = dialog.querySelectorAll('.alert-dialog-actions > :not(.alert-dialog-icon)');
        const cancels = dialog.querySelectorAll('.alert-dialog-actions > button.alert-dialog-cancel:not([disabled])');
        if (actions.length > 0 && actions.length === cancels.length) cancels[0].click();
    }, true);
    document.addEventListener('focusin', (e) => {
        const dialog = e.target.closest('.alert-dialog[data-state="open"]');
        const from = e.relatedTarget;
        if (dialog && dialog.querySelector('.alert-dialog-escape') && from && !dialog.contains(from)) window.__oranguiDialogFrom = from;
    });
}
"#;

/// Takes focus out of a dialog as it starts to close, back to what had it before it went in, or to
/// the page when that is gone or in a closed sheet. Focus that never went in, or already went
/// somewhere else, stays. It runs before the dialog redraws as closed and before its action does
/// anything, so a sheet the action opens takes focus from the opener, not from a closed button.
const DIALOG_SHUT_JS: &str = r"
{
    const was = window.__oranguiDialogFrom;
    delete window.__oranguiDialogFrom;
    const a = document.activeElement;
    const inClosed = !!a && !!a.closest('.alert-dialog');
    if (was && was.isConnected && !was.closest('[inert], .bottom-sheet:not(.show)') && (!a || a === document.body || inClosed)) window.__oranguiFocus(was);
    if (inClosed && document.activeElement === a) a.blur();
}
";

/// Keeps the host's slot in step with `open`: when it turns true the dialog
/// `build` returns is shown, when it turns false the dialog fades out, and
/// another owner's dialog is never touched. Registers `open` with the
/// [`OverlayBackStack`](crate::OverlayBackStack), so the OS back gesture
/// closes the dialog first.
///
/// The spec is built when `open` turns true. A body that changes while it is
/// showing does so through its own components and signals, and an action
/// through the signals its [`ActionButton`] reads.
///
/// A screen that goes away under its open dialog closes it: the dialog fades
/// out as it last read, its actions run nothing, and busy work already under
/// way finishes. The screen's signals stay readable until both are done.
pub fn use_hosted_dialog(open: Signal<bool>, build: impl Fn() -> DialogSpec + 'static) {
    let host = use_context::<DialogHost>();
    let owner = use_hook(|| NEXT_OWNER.fetch_add(1, Ordering::Relaxed));
    let close = use_callback(move |()| {
        let mut open = open;
        open.set(false);
    });
    use_overlay_back(open);
    let kept = use_hook(|| Rc::new(KeptState::default()));
    // The effect's closure lives in the state `kept` holds, so a strong handle there would keep
    // both forever.
    let kept_by_scope = Rc::downgrade(&kept);
    use_drop(move || host.screen_left(owner, &kept));
    use_effect(move || {
        if open() {
            let Some(kept) = kept_by_scope.upgrade() else {
                return;
            };
            let mut slot = host.slot;
            // A rebuild while the dialog is open, from a signal `build` reads, is no new opening.
            let still_open = slot
                .peek()
                .as_ref()
                .filter(|s| s.owner == owner && !s.leaving)
                .map(|s| s.opening);
            let opening =
                still_open.unwrap_or_else(|| NEXT_OPENING.fetch_add(1, Ordering::Relaxed));
            slot.set(Some(Shown {
                spec: build(),
                owner,
                opening,
                close,
                leaving: false,
                running: None,
                kept,
            }));
        } else {
            host.leave(owner);
        }
    });
}

/// A dialog drawn by the app root's [`DialogHostView`]. `open` is the
/// caller's, so it keeps the state that drives the dialog; the dialog sets it
/// false when any action, Escape or the OS back gesture closes it.
/// `children` is the body. Renders nothing in place.
#[component]
pub fn AlertDialog(
    open: Signal<bool>,
    title: String,
    actions: Vec<DialogAction>,
    children: Element,
) -> Element {
    let spec = DialogSpec {
        title,
        body: children,
        actions,
        form: DialogForm::Modal,
    };
    let mut latest = use_hook(|| CopyValue::new(spec.clone()));
    latest.set(spec);
    use_hosted_dialog(open, move || latest.cloned());
    rsx! {}
}

/// The keyframes a closing dialog or hint runs on its own box in dialog.css, with and without
/// reduced motion. The one that ends takes the dialog out of the page, so a closed dialog never
/// stays behind at opacity 0 holding its buttons in the Tab order.
const LEAVE_ANIMATIONS: [&str; 3] = ["alert-dialog-shrink", "alert-dialog-out", "hint-out"];

/// Starts the press hold's clock as the layer goes in rather than at the next frame, which a busy
/// page draws late. The layer takes presses until that frame too. A clock already running is left
/// alone, so the hold never gets longer. Either way [`HOLD_SENT_JS`] counts from the clock's start.
const HOLD_CLOCK_JS: &str = r"for (const layer of document.querySelectorAll('.press-hold')) for (const clock of layer.getAnimations()) { if (clock.startTime === null) { clock.effect.updateTiming({ fill: 'backwards' }); clock.startTime = performance.now(); } window.__oranguiHoldSent(layer, clock.startTime); }";

/// The clear layer that takes every press for a moment after a dialog or a hint closes, one for
/// the close numbered `hold`. A drag begun on it scrolls nothing and selects no text. dialog.css
/// times it, and its end takes it out of the page.
#[component]
fn PressHold(hold: u64) -> Element {
    let host = use_context::<DialogHost>();
    use_effect(|| {
        document::eval(HOLD_SENT_JS);
        document::eval(HOLD_CLOCK_JS);
    });
    rsx! {
        div {
            class: "press-hold",
            aria_hidden: "true",
            onwheel: move |evt| evt.prevent_default(),
            onmousedown: move |evt| evt.prevent_default(),
            onanimationend: move |_| {
                let mut held = host.hold;
                if *held.peek() == Some(hold) {
                    held.set(None);
                }
            },
        }
    }
}

/// Draws the dialog in the [`DialogHost`], if any, above everything, holds
/// presses off the page for a moment as it closes, and listens for Escape and
/// Enter while one is open.
#[component]
pub fn DialogHostView() -> Element {
    let host = use_context::<DialogHost>();
    let hold = *host.hold.read();
    rsx! {
        HostedDialog {}
        // Keyed by the close, so a new one starts the layer's clock over.
        for hold in hold {
            PressHold { key: "{hold}", hold }
        }
    }
}

/// The dialog in the host's slot, and the page scripts dialogs need.
#[component]
fn HostedDialog() -> Element {
    let host = use_context::<DialogHost>();
    use_effect(|| {
        document::eval(DIALOG_KEYS_JS);
        install_held_enter();
        document::eval(HINT_PLACE_JS);
    });
    let hint_open = host
        .slot
        .read()
        .as_ref()
        .is_some_and(|shown| shown.spec.form == DialogForm::Hint && !shown.leaving);
    use_effect(use_reactive!(|hint_open| {
        document::eval(if hint_open {
            "window.__oranguiHint && window.__oranguiHint.place()"
        } else {
            "window.__oranguiHint && window.__oranguiHint.unlight()"
        });
    }));
    let Some(shown) = host.slot.read().clone() else {
        return rsx! {};
    };
    let Shown {
        spec,
        owner,
        opening: _,
        close,
        leaving,
        running,
        kept: _,
    } = shown;
    let state = if leaving { "closed" } else { "open" };
    let busy = running.is_some();
    let dismiss = move || {
        if !busy && host.leave(owner) {
            close.call(());
        }
    };
    let gone = move |evt: Event<AnimationData>| {
        if LEAVE_ANIMATIONS.contains(&evt.animation_name().as_str()) {
            let mut slot = host.slot;
            if slot
                .peek()
                .as_ref()
                .is_some_and(|s| s.owner == owner && s.leaving)
            {
                slot.set(None);
            }
        }
    };
    let row = Row {
        host,
        owner,
        close,
        running,
    };
    match spec.form {
        DialogForm::Modal => rsx! {
            div { class: "alert-dialog-overlay", "data-state": state }
            div {
                class: "alert-dialog",
                role: "dialog",
                aria_modal: "true",
                "data-state": state,
                onanimationend: gone,
                button {
                    class: "alert-dialog-escape",
                    r#type: "button",
                    hidden: true,
                    tabindex: "-1",
                    onclick: move |_| dismiss(),
                }
                h2 { class: "alert-dialog-title", "{spec.title}" }
                div { class: "alert-dialog-description", {spec.body} }
                div { class: "alert-dialog-actions", {row.actions(spec.actions)} }
            }
        },
        DialogForm::Hint => rsx! {
            div {
                class: "hint-catcher",
                "data-state": state,
                onclick: move |_| {
                    dismiss();
                    // A press beside the hint is often on its way to the page, so the next one
                    // goes through.
                    let mut hold = host.hold;
                    hold.set(None);
                },
            }
            div {
                class: "hint-popover",
                role: "dialog",
                aria_label: "{spec.title}",
                "data-state": state,
                onanimationend: gone,
                div { class: "hint-head",
                    h2 { class: "hint-title", "{spec.title}" }
                    button {
                        class: "hint-close",
                        r#type: "button",
                        aria_label: "Close",
                        onclick: move |_| dismiss(),
                        "×"
                    }
                }
                div { class: "hint-text", {spec.body} }
                if !spec.actions.is_empty() {
                    div { class: "hint-foot", {row.actions(spec.actions)} }
                }
            }
        },
    }
}

/// Places an open hint under the "?" that opened it and lights that "?", installed once per page
/// by [`DialogHostView`]. A click on a "?" notes it; a hint opening within a second of that drops
/// from it, clamped inside the window, and any other hint sits near the top. Phones take the
/// position from the stylesheet and only the top from here. A click on another "?" lands on the
/// hint's catcher, which closes the hint; that "?" is then pressed, so one click swaps the hints.
/// A hint a sheet opens by itself stays unseen until the sheet is in, then drops from its "?".
/// A hint a page opens by itself drops from the "?" beside that page's title, once the title is in.
/// The page's header is a limit for a hint on the page, and none for one in a sheet, which covers it.
const HINT_PLACE_JS: &str = r#"
if (!window.__oranguiHint) {
    let anchor = null;
    let at = 0;
    // When the last click was, and the page titles that were up as it landed, with a ? and all.
    let pressed = { at: -1000, pages: [], titles: [] };
    let lit = null;
    // Counts openings and closes, so a wait begun before one ends there.
    let turn = 0;
    let queued = false;
    let floor = 8;
    // The kit's --space-2, measured in the card on each open, since a host may scale it.
    let margin = 8;
    const space = (pop) => {
        const probe = document.createElement('div');
        probe.style.cssText = 'position:absolute;visibility:hidden;width:var(--space-2)';
        pop.appendChild(probe);
        const width = probe.getBoundingClientRect().width;
        probe.remove();
        return width || 8;
    };
    // A hint drops from whatever opened it: the button or link clicked just before it opens.
    document.addEventListener('click', (e) => {
        const hit = e.target.closest && e.target.closest('[data-hint-anchor], button, a, [role="button"]');
        if (hit) { anchor = hit; at = performance.now(); }
        pressed = { at: performance.now(), pages: pageQuestions(), titles: pageTitles().map((title) => ({ title, name: title.textContent })) };
    }, true);
    // The opener lights while its hint is open when it is a ?: the kit's, or any marked one.
    const isQuestion = (el) => el.matches('.info-button, .page-header-corner, [data-hint-anchor]') || el.textContent.trim() === '?';
    // A click on the catcher over another ? presses that ? once the hint has let go. The hint's
    // own ? only closes it, and so does anything else under the catcher.
    document.addEventListener('click', (e) => {
        if (!e.target.matches || !e.target.matches('.hint-catcher') || !open()) return;
        const under = document.elementsFromPoint(e.clientX, e.clientY).find((el) => el !== e.target);
        const next = under && under.closest('.info-button, .page-header-corner, [data-hint-anchor], button');
        if (!next || next === lit || !isQuestion(next)) return;
        const until = performance.now() + 1000;
        const press = () => {
            if (!open()) next.click();
            else if (performance.now() < until) requestAnimationFrame(press);
        };
        requestAnimationFrame(press);
    }, true);
    // The lowest edge of the app's header bar, so a card never sits under it.
    const headerBottom = () => {
        let bottom = 0;
        for (const head of document.querySelectorAll('[data-hint-floor], .app-nav, .nav-wrapper, .screen > header')) {
            const box = head.getBoundingClientRect();
            if (box.height && box.top < innerHeight / 3) bottom = Math.max(bottom, box.bottom);
        }
        return bottom;
    };
    const open = () => document.querySelector('.hint-popover[data-state="open"]');
    const QUESTIONS = '.sheet-header :is(.info-button, .page-header-corner)';
    // A sheet with its own ? that is still on its way in: sliding, or laid out by its host and
    // about to (`drawer-priming`).
    const opening = () => [...document.querySelectorAll('.bottom-sheet')].some((sheet) =>
        sheet.querySelector(QUESTIONS) && (sheet.matches('.drawer-priming')
            || (sheet.matches('.show') && sheet.getAnimations().some((a) => a.playState === 'running'))));
    // The ? of the sheet on top. The sheet is looked for at its ?'s place, since a ? takes no
    // hits on the frame its sheet shows, and the hint and its catcher already cover the window.
    const topQuestion = () => [...document.querySelectorAll('.bottom-sheet.show')]
        .flatMap((sheet) => [...sheet.querySelectorAll(QUESTIONS)])
        .find((el) => {
            const box = el.getBoundingClientRect();
            const top = box.height && document.elementsFromPoint(box.left + box.width / 2, box.top + box.height / 2)
                .find((hit) => hit.closest('.bottom-sheet, .sheet-backdrop'));
            return top && top.closest('.bottom-sheet') === el.closest('.bottom-sheet');
        });
    const pageTitles = () => [...document.querySelectorAll('h1')].filter((title) => !title.closest('.bottom-sheet'));
    // Each page's own ? with its title: the one on its h1's line. A ? further down is a setting's.
    const pageQuestions = () => pageTitles().flatMap((title) => {
        const line = title.getBoundingClientRect();
        return [...title.parentElement.querySelectorAll('.info-button, .page-header-corner')].filter((el) => {
            const box = el.getBoundingClientRect();
            const middle = box.top + box.height / 2;
            return box.height && middle > line.top && middle < line.bottom;
        }).slice(0, 1).map((el) => ({ el, name: title.textContent }));
    });
    // Changes where a thing is or how it shows, and ends: no mere marker, nothing that repeats forever.
    const MOVES = /^(transform|translate|scale|rotate|opacity|top|right|bottom|left|margin)/;
    const moves = (a) => a.playState === 'running' && a.effect.getComputedTiming().endTime < Infinity
        && a.effect.getKeyframes().some((frame) => Object.keys(frame).some((key) => MOVES.test(key)));
    // A page fading or sliding, in or out: something around its ? is.
    const moving = (el) => el && (el.getAnimations().some(moves) || moving(el.parentElement)
        || (getComputedStyle(el).opacity < 1 && !el.getAnimations().some((a) => a.playState === 'running')));
    // What may still lie over a page's ? as its hint opens: the hint, a menu or sheet going out.
    const PASSING = '.hint-catcher, .hint-popover, .press-hold, .bottom-sheet, .sheet-backdrop, .nav-panel, .nav-dropdown-content';
    // The ? of the page on top, the first in its order, with no sheet over it. One that was up
    // with the same title at the click is no pick: that page is being left, or its own button
    // opened the hint.
    const pageQuestion = (before) => {
        if (document.querySelector('.bottom-sheet.show')) return null;
        return pageQuestions().find(({ el, name }) => {
            if (before.some((old) => old.el === el && old.name === name) || moving(el.parentElement)) return false;
            const box = el.getBoundingClientRect();
            return el.contains(document.elementsFromPoint(box.left + box.width / 2, box.top + box.height / 2)
                .find((hit) => !hit.closest(PASSING)) || null);
        })?.el;
    };
    // Runs `then` once no sheet is on its way in, a second at most, nor a page, half a second at
    // most. The card waits unseen by
    // a filter, which none of its animations set, so a close still plays and lets the host drop
    // it. Then it drops in anew.
    const settled = (pop, then, coming) => {
        const start = performance.now();
        const mine = turn;
        const wait = () => performance.now() - start < (opening() ? 1000 : coming() ? 500 : 0);
        if (!wait()) { then(); return; }
        pop.style.filter = 'opacity(0)';
        const look = () => {
            if (open() !== pop || mine !== turn) return;
            if (wait()) { requestAnimationFrame(look); return; }
            then();
            pop.style.animation = 'none';
            pop.style.filter = '';
            void pop.offsetWidth;
            pop.style.animation = '';
        };
        requestAnimationFrame(look);
    };
    // Below the ? when the card fits there, above it when it fits there, else as low as the
    // window lets it sit whole, never higher than the floor under the status bar and the
    // header; across, from the ?'s left edge, kept inside the window. A ? in a side drawer
    // keeps its card between the drawer's paddings, as wide as they allow.
    const put = (pop, from) => {
        const box = from.getBoundingClientRect();
        const sheet = from.closest('.sheet-form-drawer > .bottom-sheet');
        const side = sheet && sheet.getBoundingClientRect();
        const pad = 2 * margin;
        // The width goes first: the card's place and height below are read at it. In a drawer that
        // is the drawer's, on a phone the stylesheet pins both edges.
        pop.style.right = side ? 'auto' : '';
        pop.style.width = side ? `${side.width - 2 * pad}px` : '';
        const h = pop.offsetHeight;
        const least = side ? side.left + pad : margin;
        const most = side ? side.right - pad - pop.offsetWidth : innerWidth - pop.offsetWidth - margin;
        const x = Math.max(least, Math.min(box.left, most));
        let y = Math.max(floor, box.bottom + margin);
        if (y + h > innerHeight - margin) {
            const above = box.top - margin - h;
            y = above >= floor ? above : Math.max(floor, innerHeight - h - margin);
        }
        pop.style.left = side ? `${x}px` : '';
        pop.style.setProperty('--hint-x', `${x}px`);
        pop.style.setProperty('--hint-y', `${y}px`);
        pop.classList.add('hint-anchored');
    };
    // The card follows its ? as the page scrolls or the window resizes, once a frame, and
    // closes once the ? has left the window.
    const follow = () => {
        if (!lit || queued) return;
        queued = true;
        requestAnimationFrame(() => {
            queued = false;
            const pop = open();
            if (!pop || !lit || !lit.isConnected) return;
            const box = lit.getBoundingClientRect();
            if (box.bottom <= 0 || box.top >= innerHeight) {
                const close = pop.querySelector('.hint-close');
                if (close) close.click();
                return;
            }
            put(pop, lit);
        });
    };
    addEventListener('scroll', follow, { capture: true, passive: true });
    addEventListener('resize', follow);
    window.__oranguiHint = {
        place() {
            turn += 1;
            // Unseen until it has its place, or a frame of it shows at the default spot.
            const early = open();
            if (early) early.style.filter = 'opacity(0)';
            requestAnimationFrame(() => {
                const pop = open();
                if (!pop) return;
                // A card reused for a second hint starts from the default spot.
                pop.classList.remove('hint-anchored');
                pop.style.left = '';
                pop.style.right = '';
                pop.style.width = '';
                pop.style.filter = '';
                pop.style.removeProperty('--hint-x');
                pop.style.removeProperty('--hint-y');
                margin = space(pop);
                // Under the status bar (dialog.css's --hint-floor, a step over the default spot)
                // and under the header.
                const bar = pop.offsetTop - margin;
                floor = Math.max(bar, headerBottom() + margin);
                if (pop.offsetTop < floor) pop.style.setProperty('--hint-y', `${floor}px`);
                if (lit) lit.classList.remove('hint-lit');
                lit = null;
                const fresh = anchor && anchor.isConnected && performance.now() - at < 1000;
                let from = fresh && anchor.getBoundingClientRect().height ? anchor : null;
                anchor = null;
                const { pages, titles } = performance.now() - pressed.at < 1000 ? pressed : { pages: [], titles: [] };
                // A title that came after the click and is still easing in, or a moment in which its
                // ? may still be drawn. A pressed ? waits for none.
                let soon = performance.now() + 150;
                // A page with no title yet: one may still come, and its ? has its moment from then.
                const untitled = () => {
                    if (pageTitles().length) return false;
                    soon = performance.now() + 150;
                    return true;
                };
                const coming = () => !(from && isQuestion(from)) && !document.querySelector('.bottom-sheet.show')
                    && (untitled() || (!pageQuestion(pages) && pageTitles().some((title) => (moving(title) || performance.now() < soon)
                        && !titles.some((old) => old.title === title && old.name === title.textContent))));
                settled(pop, () => {
                    // A hint a sheet opens by itself drops from that sheet's own ?, not from
                    // the button that opened the sheet.
                    if (!from || !isQuestion(from)) from = topQuestion() || from;
                    // One a page opens by itself drops from the page's, not from the link to it.
                    if (!from || !isQuestion(from)) from = pageQuestion(pages) || from;
                    if (!from || !from.isConnected) return;
                    // The page's header is no limit in a sheet, which covers it.
                    if (from.closest('.bottom-sheet')) floor = bar;
                    put(pop, from);
                    if (isQuestion(from)) from.classList.add('hint-lit');
                    lit = from;
                }, coming);
            });
        },
        unlight() {
            turn += 1;
            if (lit) lit.classList.remove('hint-lit');
            lit = null;
        },
    };
}
"#;

/// What an action row needs to wire its buttons to the open dialog.
#[derive(Clone, Copy)]
struct Row {
    host: DialogHost,
    owner: u64,
    close: Callback<()>,
    running: Option<usize>,
}

impl Row {
    /// The buttons for `actions`, left to right.
    fn actions(self, actions: Vec<DialogAction>) -> Element {
        let Self {
            host,
            owner,
            close,
            running,
        } = self;
        let busy = running.is_some();
        let dismiss = move || {
            if !busy && host.leave(owner) {
                close.call(());
            }
        };
        rsx! {
            for (index , action) in actions.into_iter().enumerate() {
                match action {
                    DialogAction::Dismiss(label) => rsx! {
                        button {
                            class: "alert-dialog-cancel",
                            r#type: "button",
                            disabled: busy,
                            onclick: move |_| dismiss(),
                            "{label}"
                        }
                    },
                    DialogAction::Confirm { label, danger, on_confirm } => rsx! {
                        button {
                            class: if danger { "alert-dialog-action-danger" } else { "alert-dialog-action" },
                            r#type: "button",
                            disabled: busy,
                            onclick: move |_| host.close_then(owner, close, on_confirm),
                            "{label}"
                        }
                    },
                    DialogAction::Link { label, href } => {
                        let new_tab = link_opens_tab(&href);
                        rsx! {
                            a {
                                class: "alert-dialog-cancel",
                                href,
                                target: new_tab.then_some("_blank"),
                                rel: new_tab.then_some("noopener noreferrer"),
                                aria_disabled: if busy { "true" },
                                onclick: move |evt| {
                                    if busy {
                                        evt.prevent_default();
                                    }
                                    dismiss();
                                },
                                "{label}"
                                if new_tab {
                                    ExternalArrow {}
                                }
                            }
                        }
                    }
                    DialogAction::Button(button) => {
                        let this_running = running == Some(index);
                        let activity = match running {
                            None => Activity::Idle,
                            Some(i) if i == index => Activity::ThisRunning,
                            Some(_) => Activity::OtherRunning,
                        };
                        let (label, enabled) = button.face(activity);
                        let class = match (&button.run, button.tone) {
                            (_, Tone::Danger) => "alert-dialog-action-danger",
                            (None, Tone::Affirm | Tone::Neutral) => "alert-dialog-cancel",
                            (Some(_), Tone::Neutral) => "alert-dialog-action-neutral",
                            (Some(_), Tone::Affirm) => "alert-dialog-action",
                        };
                        let run = button.run;
                        rsx! {
                            button {
                                class,
                                r#type: "button",
                                disabled: !enabled,
                                aria_busy: if this_running { "true" },
                                onclick: move |_| {
                                    if enabled {
                                        host.activate(owner, close, index, run.as_ref());
                                    }
                                },
                                "{label}"
                            }
                        }
                    }
                    DialogAction::Icon { label, path, on_click } => rsx! {
                        button {
                            class: "btn-action btn-icon alert-dialog-icon",
                            r#type: "button",
                            "aria-label": "{label}",
                            title: "{label}",
                            disabled: busy,
                            onclick: move |_| host.close_then(owner, close, on_click),
                            DockIcon { path }
                        }
                    },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use dioxus::dioxus_core::NoOpMutations;

    use super::*;
    use crate::use_overlay_back_stack;

    #[test]
    fn tab_and_shift_tab_go_round_the_open_dialog() {
        assert!(
            DIALOG_KEYS_JS.contains("if (e.key === 'Tab') {"),
            "{DIALOG_KEYS_JS}"
        );
        assert!(
            DIALOG_KEYS_JS
                .contains("items[(at + (e.shiftKey ? items.length - 1 : 1)) % items.length]"),
            "wraps both ways, never leaving for the page under it: {DIALOG_KEYS_JS}"
        );
    }

    #[test]
    fn a_hints_escape_is_taken_so_the_sheet_under_it_stays() {
        let hint = DIALOG_KEYS_JS
            .split_once("if (hint && e.key === 'Escape') {")
            .and_then(|(_, rest)| rest.split_once('}'))
            .map_or("", |(body, _)| body);
        assert!(hint.contains("e.preventDefault();"), "{DIALOG_KEYS_JS}");
        assert!(
            hint.contains("hint.querySelector('.hint-close').click();"),
            "{DIALOG_KEYS_JS}"
        );
    }

    #[test]
    fn a_dialogs_escape_is_taken_so_the_sheet_under_it_stays() {
        let dialog = DIALOG_KEYS_JS
            .split_once("if (e.key === 'Escape') {")
            .and_then(|(_, rest)| rest.split_once("return;"))
            .map_or("", |(body, _)| body);
        let (before, after) = dialog.split_once("e.preventDefault();").unwrap_or_default();
        assert!(!before.contains("click()"), "{DIALOG_KEYS_JS}");
        assert!(after.contains("escape.click();"), "{DIALOG_KEYS_JS}");
    }

    #[test]
    fn a_click_on_another_question_mark_swaps_the_hint() {
        assert!(
            HINT_PLACE_JS.contains("e.target.matches('.hint-catcher')"),
            "{HINT_PLACE_JS}"
        );
        assert!(
            HINT_PLACE_JS.contains("if (!next || next === lit || !isQuestion(next)) return;"),
            "the hint's own ? only closes it: {HINT_PLACE_JS}"
        );
        assert!(
            HINT_PLACE_JS.contains("if (!open()) next.click();"),
            "the open hint closes first: {HINT_PLACE_JS}"
        );
    }

    /// The source of the press hold's component.
    fn press_hold_source() -> &'static str {
        include_str!("alert_dialog.rs")
            .split_once("fn PressHold(hold: u64)")
            .and_then(|(_, rest)| rest.split_once("\n}\n"))
            .map_or("", |(body, _)| body)
    }

    #[test]
    fn a_mouse_drag_begun_on_the_hold_selects_no_text() {
        let layer = press_hold_source();
        assert!(
            layer.contains("onmousedown: move |evt| evt.prevent_default(),"),
            "{layer}"
        );
    }

    #[test]
    fn the_hold_s_clock_starts_as_it_goes_in() {
        let layer = press_hold_source();
        assert!(layer.contains("document::eval(HOLD_CLOCK_JS);"), "{layer}");
        assert!(
            HOLD_CLOCK_JS.contains("if (clock.startTime === null) {"),
            "a clock already running is never set back: {HOLD_CLOCK_JS}"
        );
        assert!(
            HOLD_CLOCK_JS.contains("fill: 'backwards'"),
            "presses are held before the first frame: {HOLD_CLOCK_JS}"
        );
    }

    #[test]
    fn every_closing_box_animation_takes_the_dialog_out() {
        let css = include_str!("../assets/dialog.css");
        let mut seen = 0;
        for rule in css.split('}') {
            let Some((selector, body)) = rule.split_once('{') else {
                continue;
            };
            let closing_box = selector.contains(".alert-dialog[data-state=\"closed\"]")
                || selector.contains(".hint-popover[data-state=\"closed\"]");
            if !closing_box {
                continue;
            }
            for line in body.lines().map(str::trim) {
                let Some(value) = line
                    .strip_prefix("animation-name:")
                    .or_else(|| line.strip_prefix("animation:"))
                else {
                    continue;
                };
                let name = value.trim().split([' ', ';']).next().unwrap_or_default();
                seen += 1;
                assert!(
                    LEAVE_ANIMATIONS.contains(&name),
                    "a closed dialog runs {name}, which never unmounts it: {LEAVE_ANIMATIONS:?}"
                );
            }
        }
        assert_eq!(
            seen, 3,
            "the dialog's, its reduced-motion one and the hint's"
        );
    }

    #[test]
    fn a_closing_dialog_gives_focus_back_to_what_had_it() {
        assert!(
            DIALOG_KEYS_JS.contains("const from = e.relatedTarget;")
                && DIALOG_KEYS_JS.contains(
                    "&& from && !dialog.contains(from)) window.__oranguiDialogFrom = from;"
                ),
            "remembered as focus goes in, not as it moves around inside: {DIALOG_KEYS_JS}"
        );
        assert!(
            DIALOG_SHUT_JS
                .contains("(!a || a === document.body || inClosed)) window.__oranguiFocus(was);"),
            "never taken from somewhere else on the page: {DIALOG_SHUT_JS}"
        );
        assert!(
            DIALOG_SHUT_JS.contains("if (inClosed && document.activeElement === a) a.blur();"),
            "with nothing to give it to, focus still leaves the closed dialog: {DIALOG_SHUT_JS}"
        );
    }

    #[test]
    fn an_enter_held_past_the_close_presses_nothing() {
        let closed = DIALOG_KEYS_JS
            .split_once("if (!e.repeat) pressedInDialog = !!dialog;")
            .and_then(|(_, rest)| rest.split_once("const hint ="))
            .map_or("", |(body, _)| body);
        assert!(
            closed.contains("if (e.repeat && e.key === 'Enter' && pressedInDialog) {"),
            "{DIALOG_KEYS_JS}"
        );
        assert!(closed.contains("e.preventDefault();"), "{DIALOG_KEYS_JS}");
    }

    #[test]
    fn a_held_enter_presses_nothing_in_the_dialog_it_opened() {
        let (before, rest) = DIALOG_KEYS_JS
            .split_once("if (e.repeat) {")
            .expect("the repeats have their own branch");
        assert!(
            before.contains("else if (dialog) pressedInDialog = true;"),
            "a dialog that closes mid-hold leaves the repeats dead: {DIALOG_KEYS_JS}"
        );
        assert!(
            !before.contains("const onControl =") && !before.contains("primary.click()"),
            "caught before a focused button or the first action gets it: {DIALOG_KEYS_JS}"
        );
        let (held, _) = rest
            .split_once("const onControl =")
            .expect("the fresh press comes after");
        assert!(
            held.contains("focus.tagName === 'TEXTAREA' && dialog.contains(focus)) return;"),
            "a text area in the dialog still types lines: {DIALOG_KEYS_JS}"
        );
        assert!(
            held.contains("e.preventDefault();") && held.contains("e.stopPropagation();"),
            "{DIALOG_KEYS_JS}"
        );
    }

    /// The owner's state, reached from the test between renders.
    #[derive(Clone, Copy)]
    struct Probe {
        host: DialogHost,
        open: Signal<bool>,
        ready: Signal<bool>,
        seconds: Signal<u8>,
        flips: Signal<u32>,
        confirmed: Signal<u32>,
    }

    #[test]
    fn dialog_links_open_a_new_tab_but_mail_stays() {
        assert!(link_opens_tab("https://zwipe.net/guides/land-targets/"));
        assert!(link_opens_tab("https://discord.gg/example"));
        // Off the browser every link goes to the system's handler.
        assert_eq!(
            link_opens_tab("mailto:support@example.com"),
            cfg!(not(target_arch = "wasm32"))
        );
    }

    thread_local! {
        static PROBE: Cell<Option<Probe>> = const { Cell::new(None) };
        static OUTCOME: Cell<bool> = const { Cell::new(true) };
    }

    fn probe() -> Probe {
        PROBE.with(Cell::get).unwrap()
    }

    fn app() -> Element {
        let stack = use_overlay_back_stack();
        use_context_provider(|| stack);
        let host = use_dialog_host();
        use_context_provider(|| host);
        rsx! {
            Owner {}
            DialogHostView {}
        }
    }

    #[component]
    fn Owner() -> Element {
        let host = use_context::<DialogHost>();
        let open = use_signal(|| true);
        let ready = use_signal(|| false);
        let seconds = use_signal(|| 3u8);
        let mut flips = use_signal(|| 0u32);
        let mut confirmed = use_signal(|| 0u32);
        let label = use_memo(move || match seconds() {
            0 => "Delete".to_string(),
            n => format!("Delete ({n})"),
        });
        let blocked = use_memo(move || !ready());
        PROBE.with(|p| {
            p.set(Some(Probe {
                host,
                open,
                ready,
                seconds,
                flips,
                confirmed,
            }));
        });
        rsx! {
            AlertDialog {
                open,
                title: "Title",
                actions: vec![
                    DialogAction::Dismiss("Cancel".into()),
                    ActionButton::new("Delete")
                        .danger()
                        .live_label(label)
                        .disabled(blocked)
                        .on_click(move || confirmed += 1)
                        .into(),
                    ActionButton::new("Flip").stay_open(move || flips += 1).into(),
                    ActionButton::new("Save")
                        .busy("Saving...", || async { OUTCOME.with(Cell::get) })
                        .into(),
                    ActionButton::new("Keep mine").neutral().on_click(|| {}).into(),
                ],
                "Body"
            }
        }
    }

    fn mount() -> VirtualDom {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        settle(&mut dom);
        dom
    }

    fn settle(dom: &mut VirtualDom) {
        for _ in 0..8 {
            dom.process_events();
            dom.render_immediate(&mut NoOpMutations);
        }
    }

    /// The `<button>` tag whose text is `text`.
    #[expect(
        clippy::string_slice,
        reason = "a test helper over ASCII markup; a bad slice fails the test"
    )]
    fn button(html: &str, text: &str) -> String {
        let end = html.find(&format!(">{text}</button>")).unwrap();
        let start = html[..end].rfind("<button").unwrap();
        html[start..end].to_string()
    }

    /// Clicks action `index` as [`DialogHostView`] does.
    fn click(dom: &VirtualDom, index: usize) {
        let p = probe();
        dom.in_scope(ScopeId::APP, || {
            let shown = p.host.slot.peek().clone().unwrap();
            let run = match shown.spec.actions.get(index) {
                Some(DialogAction::Button(b)) => b.run.clone(),
                _ => None,
            };
            p.host
                .activate(shown.owner, shown.close, index, run.as_ref());
        });
    }

    fn leaving(dom: &VirtualDom) -> bool {
        let p = probe();
        dom.in_runtime(|| p.host.slot.peek().as_ref().is_some_and(|s| s.leaving))
    }

    #[test]
    fn label_and_disabled_follow_the_hosts_signals() {
        let mut dom = mount();
        let html = dioxus_ssr::render(&dom);
        assert!(button(&html, "Delete (3)").contains("disabled"));
        assert!(!button(&html, "Flip").contains("disabled"));

        let p = probe();
        dom.in_runtime(|| {
            let (mut seconds, mut ready) = (p.seconds, p.ready);
            seconds.set(0);
            ready.set(true);
        });
        settle(&mut dom);
        let html = dioxus_ssr::render(&dom);
        let delete = button(&html, "Delete");
        assert!(!delete.contains("disabled"));
        assert!(delete.contains("alert-dialog-action-danger"));
    }

    #[test]
    fn the_confirm_takes_the_accent_and_a_neutral_choice_stays_gray() {
        let dom = mount();
        let html = dioxus_ssr::render(&dom);
        assert!(button(&html, "Save").contains(r#"class="alert-dialog-action""#));
        assert!(button(&html, "Keep mine").contains(r#"class="alert-dialog-action-neutral""#));
        assert!(button(&html, "Cancel").contains(r#"class="alert-dialog-cancel""#));
    }

    #[test]
    #[expect(
        clippy::string_slice,
        reason = "a test over ASCII markup; a bad slice fails the test"
    )]
    fn escape_closes_a_confirm_through_its_hidden_button_and_a_host_dialog_through_its_dim() {
        let dom = mount();
        let html = dioxus_ssr::render(&dom);
        let escape = html.find(r#"class="alert-dialog-escape""#).unwrap();
        let tag_end = escape + html[escape..].find('>').unwrap();
        let tag = &html[escape..tag_end];
        assert!(
            tag.contains("hidden") && tag.contains(r#"tabindex="-1""#),
            "{tag}"
        );
        let keys = DIALOG_KEYS_JS
            .split_once("if (e.key === 'Escape') {")
            .and_then(|(_, rest)| rest.split_once("return;"))
            .map_or("", |(body, _)| body);
        assert!(
            keys.contains("const escape = dialog.querySelector('.alert-dialog-escape');"),
            "{keys}"
        );
        assert!(keys.contains("if (escape) escape.click();"), "{keys}");
        // A host's own dialog with no escape button closes the way a click on its dim does.
        assert!(
            keys.contains(r#"document.querySelector('.alert-dialog-overlay[data-state="open"]')"#),
            "{keys}"
        );
        assert!(
            keys.contains("else if (overlay) overlay.click();"),
            "{keys}"
        );
    }

    #[test]
    fn on_click_closes_then_runs() {
        let mut dom = mount();
        click(&dom, 1);
        settle(&mut dom);
        let p = probe();
        assert!(leaving(&dom));
        dom.in_runtime(|| {
            assert_eq!(*p.confirmed.peek(), 1);
            assert!(!*p.open.peek());
        });
    }

    #[test]
    fn stay_open_runs_and_keeps_the_dialog() {
        let mut dom = mount();
        click(&dom, 2);
        settle(&mut dom);
        let p = probe();
        assert!(!leaving(&dom));
        dom.in_runtime(|| {
            assert_eq!(*p.flips.peek(), 1);
            assert!(*p.open.peek());
        });
    }

    #[test]
    fn busy_shows_its_label_and_holds_every_action() {
        let mut dom = mount();
        let p = probe();
        dom.in_runtime(|| {
            let owner = p.host.slot.peek().as_ref().unwrap().owner;
            p.host.set_running(owner, Some(3));
        });
        dom.render_immediate(&mut NoOpMutations);
        let html = dioxus_ssr::render(&dom);
        let save = button(&html, "Saving...");
        assert!(save.contains("disabled"));
        assert!(save.contains("aria-busy"));
        assert!(button(&html, "Cancel").contains("disabled"));
        assert!(button(&html, "Flip").contains("disabled"));
    }

    #[test]
    fn busy_work_that_succeeds_closes() {
        OUTCOME.with(|o| o.set(true));
        let mut dom = mount();
        click(&dom, 3);
        settle(&mut dom);
        let p = probe();
        assert!(leaving(&dom));
        dom.in_runtime(|| assert!(!*p.open.peek()));
    }

    #[test]
    fn busy_work_that_succeeds_keeps_its_label_as_the_dialog_fades() {
        OUTCOME.with(|o| o.set(true));
        let mut dom = mount();
        click(&dom, 3);
        settle(&mut dom);
        assert!(leaving(&dom));
        let html = dioxus_ssr::render(&dom);
        assert!(
            html.contains(">Saving...</button>"),
            "the button never shows its own label again as it fades: {html}"
        );
    }

    #[test]
    fn busy_work_that_fails_stays_open() {
        OUTCOME.with(|o| o.set(false));
        let mut dom = mount();
        click(&dom, 3);
        settle(&mut dom);
        let p = probe();
        assert!(!leaving(&dom));
        dom.in_runtime(|| {
            assert!(*p.open.peek());
            assert!(p.host.slot.peek().as_ref().unwrap().running.is_none());
        });
        let html = dioxus_ssr::render(&dom);
        assert!(!button(&html, "Save").contains("disabled"));
        assert!(html.contains("Body"));
    }

    #[test]
    fn face_without_signals() {
        let plain = ActionButton::new("Go");
        assert_eq!(plain.face(Activity::Idle), ("Go".to_string(), true));
        assert_eq!(
            plain.face(Activity::OtherRunning),
            ("Go".to_string(), false)
        );
        let busy = ActionButton::new("Save").busy("Saving...", || async { true });
        assert_eq!(
            busy.face(Activity::ThisRunning),
            ("Saving...".to_string(), false)
        );
        assert_eq!(busy.face(Activity::Idle), ("Save".to_string(), true));
    }

    #[test]
    fn a_clone_is_equal_and_a_rebuild_is_not() {
        let a = ActionButton::new("Flip").stay_open(|| {});
        assert_eq!(a, a.clone());
        assert_ne!(a, ActionButton::new("Flip").stay_open(|| {}));
        assert_eq!(ActionButton::new("Ok"), ActionButton::new("Ok"));
    }

    mod icon {
        use super::*;

        /// The host, the dialog's `open` and the icon's click count, reached between renders.
        type IconProbe = (DialogHost, Signal<bool>, Signal<u32>);

        thread_local! {
            static WITH_ICON: Cell<bool> = const { Cell::new(true) };
            static ICON_PROBE: Cell<Option<IconProbe>> = const { Cell::new(None) };
        }

        /// A keyboard, as a host passes an icon's path.
        const KEYS: &str = "M3 7h18v10H3z";

        fn app() -> Element {
            let stack = use_overlay_back_stack();
            use_context_provider(|| stack);
            let host = use_dialog_host();
            use_context_provider(|| host);
            rsx! {
                IconOwner {}
                DialogHostView {}
            }
        }

        #[component]
        fn IconOwner() -> Element {
            let host = use_context::<DialogHost>();
            let open = use_signal(|| true);
            let mut clicks = use_signal(|| 0u32);
            ICON_PROBE.with(|p| p.set(Some((host, open, clicks))));
            let mut actions = vec![
                DialogAction::Dismiss("Got it".into()),
                DialogAction::Link {
                    label: "See guide".into(),
                    href: "https://example.com/guide".into(),
                },
            ];
            if WITH_ICON.with(Cell::get) {
                actions.push(DialogAction::Icon {
                    label: "Keyboard shortcuts".into(),
                    path: KEYS,
                    on_click: Callback::new(move |()| {
                        let next = clicks.peek().saturating_add(1);
                        clicks.set(next);
                    }),
                });
            }
            rsx! {
                AlertDialog { open, title: "Title", actions, "Body" }
            }
        }

        fn rendered(with_icon: bool) -> (VirtualDom, String) {
            WITH_ICON.with(|w| w.set(with_icon));
            let mut dom = VirtualDom::new(app);
            dom.rebuild_in_place();
            settle(&mut dom);
            let html = dioxus_ssr::render(&dom);
            (dom, html)
        }

        /// The markup of the action row up to the icon, or all of it without one.
        #[expect(
            clippy::string_slice,
            reason = "a test helper over ASCII markup; a bad slice fails the test"
        )]
        fn text_actions(html: &str) -> String {
            let start = html.find(r#"class="alert-dialog-actions""#).unwrap();
            let row = &html[start..];
            let end = row.find("<button class=\"btn-action").unwrap_or(row.len());
            row[..end].trim_end_matches("</div>").to_string()
        }

        #[test]
        fn an_icon_draws_as_the_kits_icon_button_named_by_its_label() {
            let (_, html) = rendered(true);
            let at = html.find("alert-dialog-icon").unwrap();
            let start = html.get(..at).unwrap().rfind("<button").unwrap();
            let icon = html.get(start..).unwrap();
            let icon = icon.get(..icon.find("</button>").unwrap()).unwrap();
            for part in [
                r#"class="btn-action btn-icon alert-dialog-icon""#,
                r#"type="button""#,
                r#"aria-label="Keyboard shortcuts""#,
                r#"title="Keyboard shortcuts""#,
                r#"class="action-dock-icon""#,
                KEYS,
            ] {
                assert!(icon.contains(part), "{part} in {icon}");
            }
        }

        #[test]
        fn the_text_actions_read_the_same_with_an_icon_beside_them() {
            let (_, with) = rendered(true);
            let (_, without) = rendered(false);
            let plain = text_actions(&without);
            assert_eq!(text_actions(&with), plain);
            assert!(
                plain.contains("Got it") && plain.contains("See guide"),
                "{plain}"
            );
        }

        #[test]
        fn an_icon_closes_the_dialog_then_runs() {
            let (mut dom, _) = rendered(true);
            let (host, open, clicks) = ICON_PROBE.with(Cell::get).unwrap();
            dom.in_scope(ScopeId::APP, || {
                let shown = host.slot.peek().clone().unwrap();
                let Some(DialogAction::Icon { on_click, .. }) = shown.spec.actions.get(2).cloned()
                else {
                    panic!("the icon is the third action");
                };
                host.close_then(shown.owner, shown.close, on_click);
            });
            settle(&mut dom);
            dom.in_runtime(|| {
                assert_eq!(*clicks.peek(), 1);
                assert!(!*open.peek());
                assert!(host.slot.peek().as_ref().is_some_and(|s| s.leaving));
            });
        }

        #[test]
        fn enter_counts_no_icon_among_the_actions() {
            assert!(
                DIALOG_KEYS_JS.contains(".alert-dialog-actions > :not(.alert-dialog-icon)"),
                "{DIALOG_KEYS_JS}"
            );
        }
    }

    /// The card is wider in a wide drawer than its own width, so a place worked out before the
    /// drawer's width is on it runs past the window's right edge.
    #[test]
    fn a_hint_takes_its_drawers_width_before_it_is_measured() {
        let put = HINT_PLACE_JS
            .split_once("const put = (pop, from) => {")
            .and_then(|(_, rest)| rest.split_once("// The card follows its ?"))
            .map_or("", |(body, _)| body);
        let (before, after) = put
            .split_once("pop.style.width = side ? `${side.width - 2 * pad}px` : '';")
            .unwrap_or_default();
        assert!(!before.is_empty(), "{put}");
        assert!(!before.contains("pop.offset"), "{before}");
        assert!(after.contains("pop.offsetWidth"), "{after}");
        assert!(after.contains("pop.offsetHeight"), "{after}");
        assert!(!after.contains("pop.style.width ="), "{after}");
    }

    /// A drawer that opens its own hint is still off the window's edge as the hint opens, and the
    /// hint's catcher covers its `?`.
    #[test]
    fn a_hint_a_sheet_opens_waits_for_the_sheet_and_finds_its_question_mark() {
        let place = HINT_PLACE_JS
            .split_once("place() {")
            .and_then(|(_, rest)| rest.split_once("unlight() {"))
            .map_or("", |(body, _)| body);
        let (before, after) = place.split_once("settled(pop, () => {").unwrap_or_default();
        assert!(!before.is_empty(), "{place}");
        assert!(!before.contains("topQuestion()"), "{before}");
        assert!(after.contains("from = topQuestion() || from;"), "{after}");
        assert!(after.contains("put(pop, from);"), "{after}");
        for part in [
            // On its way in: laid out by its host, or sliding.
            "sheet.matches('.drawer-priming')",
            "sheet.getAnimations().some((a) => a.playState === 'running')",
            // The sheet on top at the ?'s place, whatever the hint has over it.
            ".find((hit) => hit.closest('.bottom-sheet, .sheet-backdrop'))",
            // Hidden by what none of the card's animations set, so a close still plays.
            "pop.style.filter = 'opacity(0)';",
        ] {
            assert!(HINT_PLACE_JS.contains(part), "{part}");
        }
    }

    /// The link that opened the page is still there in the nav, and so may the page it left be.
    #[test]
    fn a_hint_a_page_opens_drops_from_the_question_mark_beside_its_title() {
        let (before, after) = HINT_PLACE_JS
            .split_once("if (!from || !isQuestion(from)) from = pageQuestion(pages) || from;")
            .unwrap_or_default();
        assert!(
            before.contains("from = topQuestion() || from;"),
            "a sheet's ? goes first: {before}"
        );
        assert!(after.contains("put(pop, from);"), "{after}");
        for part in [
            // On the title's line, never a setting's.
            "return box.height && middle > line.top && middle < line.bottom;",
            // No sheet over the page.
            "if (document.querySelector('.bottom-sheet.show')) return null;",
            // Not the page the click was on, nor one still coming or going.
            "before.some((old) => old.el === el && old.name === name) || moving(el.parentElement)",
            "pressed = { at: performance.now(), pages: pageQuestions(), titles:",
        ] {
            assert!(before.contains(part), "{part}");
        }
    }

    /// A page whose title is still easing in may not have drawn its `?` yet, and a list's rows run
    /// an animation that moves nothing.
    #[test]
    fn a_hint_a_page_opens_waits_for_a_title_that_is_still_easing_in() {
        for part in [
            // Only what moves or fades the page, and ends.
            "a.effect.getComputedTiming().endTime < Infinity",
            "Object.keys(frame).some((key) => MOVES.test(key))",
            "el.getAnimations().some(moves)",
            // A second for a sheet, half of one for a page.
            "(opening() ? 1000 : coming() ? 500 : 0)",
            // A pressed ? waits for nothing, a page whose title is still a moment for a late ?.
            "const coming = () => !(from && isQuestion(from))",
            "pageTitles().some((title) => (moving(title) || performance.now() < soon)",
            // A close, or another opening, ends the wait.
            "if (open() !== pop || mine !== turn) return;",
        ] {
            assert!(HINT_PLACE_JS.contains(part), "{part}");
        }
        assert_eq!(HINT_PLACE_JS.matches("turn += 1;").count(), 2);
    }

    /// A page may open its hint before it has drawn a title, and the title's `?` later still.
    #[test]
    fn a_hint_a_page_opens_waits_for_a_title_that_is_not_there_yet() {
        let (_, untitled) = HINT_PLACE_JS
            .split_once("const untitled = () => {")
            .unwrap_or_default();
        let (untitled, coming) = untitled
            .split_once("const coming = () =>")
            .unwrap_or_default();
        assert!(
            untitled.contains("if (pageTitles().length) return false;"),
            "a page with a title waits for no other: {untitled}"
        );
        assert!(
            untitled.contains("soon = performance.now() + 150;"),
            "the ? has its moment from when the title comes: {untitled}"
        );
        let (first, _) = coming.split_once("untitled()").unwrap_or_default();
        for part in [
            "!(from && isQuestion(from))",
            "!document.querySelector('.bottom-sheet.show')",
        ] {
            assert!(
                first.contains(part),
                "a pressed ? and a sheet wait for no title: {part}"
            );
        }
    }

    /// A sheet covers the page's header, so only the status bar holds its hint down.
    #[test]
    fn a_hint_in_a_sheet_keeps_off_the_status_bar_and_not_the_header() {
        let (before, after) = HINT_PLACE_JS
            .split_once("if (from.closest('.bottom-sheet')) floor = bar;")
            .unwrap_or_default();
        for part in [
            "const bar = pop.offsetTop - margin;",
            "floor = Math.max(bar, headerBottom() + margin);",
        ] {
            assert!(before.contains(part), "{part}");
        }
        assert!(after.trim_start().starts_with("put(pop, from);"), "{after}");
    }

    #[test]
    fn a_hint_drops_from_its_question_mark_and_stays_in_the_window() {
        for part in [
            // Under the ?, else over it, else as low as it fits whole.
            "let y = Math.max(floor, box.bottom + margin);",
            "const above = box.top - margin - h;",
            "Math.max(floor, innerHeight - h - margin)",
            // Across from the ?'s left edge, inside the window, or inside its drawer.
            "Math.max(least, Math.min(box.left, most))",
            "from.closest('.sheet-form-drawer > .bottom-sheet')",
            "side ? side.left + pad : margin",
            // Never under the header.
            "headerBottom() + margin",
            // Its step is the kit's --space-2, measured.
            "width:var(--space-2)",
            "margin = space(pop);",
            // It follows on scroll and resize, and closes once its ? leaves the window.
            "addEventListener('scroll', follow, { capture: true, passive: true });",
            "addEventListener('resize', follow);",
            "if (box.bottom <= 0 || box.top >= innerHeight) {",
            "pop.querySelector('.hint-close')",
            // A card reused for a second hint starts over.
            "pop.classList.remove('hint-anchored');",
        ] {
            assert!(HINT_PLACE_JS.contains(part), "{part}");
        }
    }
}

#[cfg(test)]
mod screen_leaves {
    //! A screen that goes away under its open dialog.

    use std::cell::Cell;
    use std::future;
    use std::task::{Poll, Waker};

    use dioxus::dioxus_core::NoOpMutations;

    use super::*;
    use crate::{HintDialog, use_overlay_back_stack};

    /// The host and the screen's own state, reached from the test between renders.
    #[derive(Clone, Copy)]
    struct Probe {
        host: DialogHost,
        shown: Signal<bool>,
        name: Signal<String>,
        ran: Signal<bool>,
    }

    thread_local! {
        static PROBE: Cell<Option<Probe>> = const { Cell::new(None) };
        static HINT: Cell<bool> = const { Cell::new(false) };
        static STARTED: Cell<bool> = const { Cell::new(false) };
        static FINISH: Cell<bool> = const { Cell::new(false) };
        static FINISHED: Cell<bool> = const { Cell::new(false) };
        static WAKER: RefCell<Option<Waker>> = const { RefCell::new(None) };
    }

    const STAY_OPEN: usize = 1;
    const BUSY: usize = 2;

    fn app() -> Element {
        let stack = use_overlay_back_stack();
        use_context_provider(|| stack);
        let host = use_dialog_host();
        use_context_provider(|| host);
        let shown = use_signal(|| true);
        rsx! {
            if shown() {
                Screen { shown }
            }
            DialogHostView {}
        }
    }

    #[component]
    fn Screen(shown: Signal<bool>) -> Element {
        let host = use_context::<DialogHost>();
        let open = use_signal(|| true);
        let mut name = use_signal(|| "Omnath".to_owned());
        let mut ran = use_signal(|| false);
        let label = use_memo(move || format!("Delete {name}"));
        let held = use_memo(move || !name.read().is_empty());
        PROBE.set(Some(Probe {
            host,
            shown,
            name,
            ran,
        }));
        let actions = vec![
            ActionButton::new("Delete")
                .live_label(label)
                .disabled(held)
                .on_click(move || ran.set(true))
                .into(),
            ActionButton::new("Flip")
                .stay_open(move || ran.set(true))
                .into(),
            ActionButton::new("Save")
                .busy("Saving...", move || async move {
                    STARTED.set(true);
                    future::poll_fn(|cx| {
                        WAKER.set(Some(cx.waker().clone()));
                        if FINISH.get() {
                            Poll::Ready(())
                        } else {
                            Poll::Pending
                        }
                    })
                    .await;
                    name.set("Saved".to_owned());
                    FINISHED.set(true);
                    false
                })
                .into(),
        ];
        if HINT.get() {
            return rsx! {
                HintDialog { open, title: "Title", actions, NameLine { name } }
            };
        }
        rsx! {
            AlertDialog { open, title: "Title", actions, NameLine { name } }
        }
    }

    /// A body part that reads the screen's state, as a field does.
    #[component]
    fn NameLine(name: Signal<String>) -> Element {
        rsx! {
            p { "Name: {name}" }
        }
    }

    fn mount() -> (VirtualDom, Probe) {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        settle(&mut dom);
        (dom, PROBE.get().unwrap())
    }

    fn settle(dom: &mut VirtualDom) {
        for _ in 0..8 {
            dom.process_events();
            dom.render_immediate(&mut NoOpMutations);
        }
    }

    fn leave_the_screen(dom: &mut VirtualDom, probe: Probe) {
        let mut shown = probe.shown;
        dom.in_runtime(|| shown.set(false));
        settle(dom);
    }

    /// Runs action `index` as a click on its button does.
    fn click(dom: &VirtualDom, probe: Probe, index: usize) {
        dom.in_scope(ScopeId::APP, || {
            let shown = probe.host.slot.peek().clone().unwrap();
            let run = match shown.spec.actions.get(index) {
                Some(DialogAction::Button(button)) => button.run.clone(),
                _ => None,
            };
            probe
                .host
                .activate(shown.owner, shown.close, index, run.as_ref());
        });
    }

    #[test]
    fn its_dialog_fades_out_as_it_was() {
        for hint in [false, true] {
            HINT.set(hint);
            let (mut dom, probe) = mount();
            let before = dioxus_ssr::render(&dom);
            assert!(before.contains(r#"data-state="open""#), "{before}");
            leave_the_screen(&mut dom, probe);
            let after = dioxus_ssr::render(&dom);
            // The layer that holds presses off the page as a dialog closes comes after it.
            let dialog = after.split(r#"<div class="press-hold""#).next().unwrap();
            assert_eq!(
                dialog,
                before.replace(r#"data-state="open""#, r#"data-state="closed""#),
                "only the state changes, hint: {hint}"
            );
        }
    }

    #[test]
    fn its_dialogs_buttons_run_nothing() {
        let (mut dom, probe) = mount();
        leave_the_screen(&mut dom, probe);
        STARTED.set(false);
        click(&dom, probe, STAY_OPEN);
        click(&dom, probe, BUSY);
        settle(&mut dom);
        dom.in_runtime(|| assert!(!*probe.ran.peek()));
        assert!(!STARTED.get());
    }

    #[test]
    fn its_dialogs_body_still_draws_until_it_is_gone() {
        let (mut dom, probe) = mount();
        leave_the_screen(&mut dom, probe);
        // A key that lands in a field during the fade writes the screen's signal.
        let mut name = probe.name;
        dom.in_runtime(|| {
            if let Ok(mut name) = name.try_write() {
                *name = "Atraxa".to_owned();
            }
        });
        settle(&mut dom);
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("Name: Atraxa"), "{html}");
    }

    #[test]
    fn its_running_work_finishes() {
        FINISH.set(false);
        FINISHED.set(false);
        let (mut dom, probe) = mount();
        click(&dom, probe, BUSY);
        settle(&mut dom);
        leave_the_screen(&mut dom, probe);
        // The fade ends long before a slow request does.
        let mut slot = probe.host.slot;
        dom.in_runtime(|| slot.set(None));
        settle(&mut dom);
        FINISH.set(true);
        WAKER.take().unwrap().wake();
        settle(&mut dom);
        assert!(FINISHED.get(), "the work ran to its end");
        dom.in_runtime(|| assert!(probe.name.try_peek().is_err(), "then its state is freed"));
    }

    #[test]
    fn its_state_is_freed_once_the_dialog_is_gone() {
        let (mut dom, probe) = mount();
        leave_the_screen(&mut dom, probe);
        dom.in_runtime(|| assert!(probe.name.try_peek().is_ok(), "held while it fades"));
        let mut slot = probe.host.slot;
        dom.in_runtime(|| slot.set(None));
        settle(&mut dom);
        dom.in_runtime(|| assert!(probe.name.try_peek().is_err()));
    }
}

#[cfg(test)]
mod reopened {
    //! A dialog closed by the back gesture while its work runs, then opened again.

    use std::cell::Cell;
    use std::future;
    use std::task::{Poll, Waker};

    use dioxus::dioxus_core::NoOpMutations;

    use super::*;
    use crate::use_overlay_back_stack;

    /// The host and the owner's signals, reached from the test between renders.
    #[derive(Clone, Copy)]
    struct Probe {
        host: DialogHost,
        open: Signal<bool>,
        /// The replies in, by press: whether the work closes its dialog.
        replies: Signal<[Option<bool>; 2]>,
    }

    thread_local! {
        static PROBE: Cell<Option<Probe>> = const { Cell::new(None) };
        static WAKERS: RefCell<Vec<Waker>> = const { RefCell::new(Vec::new()) };
    }

    fn app() -> Element {
        let stack = use_overlay_back_stack();
        use_context_provider(|| stack);
        let host = use_dialog_host();
        use_context_provider(|| host);
        rsx! {
            Owner {}
            DialogHostView {}
        }
    }

    #[component]
    fn Owner() -> Element {
        let host = use_context::<DialogHost>();
        let open = use_signal(|| true);
        // Numbers the presses of Save. Each one's work waits for its own reply.
        let mut presses = use_signal(|| 0usize..);
        let replies = use_signal(|| [None; 2]);
        PROBE.set(Some(Probe {
            host,
            open,
            replies,
        }));
        let save = ActionButton::new("Save").busy("Saving...", move || {
            let press = presses.write().next().unwrap();
            future::poll_fn(move |cx| {
                WAKERS.with_borrow_mut(|wakers| wakers.push(cx.waker().clone()));
                replies.peek()[press].map_or(Poll::Pending, Poll::Ready)
            })
        });
        rsx! {
            AlertDialog { open, title: "Title", actions: vec![save.into()], "Body" }
        }
    }

    fn settle(dom: &mut VirtualDom) {
        for _ in 0..8 {
            dom.process_events();
            dom.render_immediate(&mut NoOpMutations);
        }
    }

    fn mount() -> (VirtualDom, Probe) {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        settle(&mut dom);
        (dom, PROBE.get().unwrap())
    }

    /// Sets the owner's open signal, as the back gesture and the button that opens it do.
    fn set_open(dom: &mut VirtualDom, probe: Probe, to: bool) {
        let mut open = probe.open;
        dom.in_runtime(|| open.set(to));
        settle(dom);
    }

    /// Clicks Save as [`DialogHostView`] does.
    fn save(dom: &mut VirtualDom, probe: Probe) {
        dom.in_scope(ScopeId::APP, || {
            let shown = probe.host.slot.peek().clone().unwrap();
            let run = match shown.spec.actions.first() {
                Some(DialogAction::Button(button)) => button.run.clone(),
                _ => None,
            };
            probe
                .host
                .activate(shown.owner, shown.close, 0, run.as_ref());
        });
        settle(dom);
    }

    fn reply(dom: &mut VirtualDom, probe: Probe, press: usize, closes: bool) {
        let mut replies = probe.replies;
        dom.in_runtime(|| replies.write()[press] = Some(closes));
        WAKERS.take().into_iter().for_each(Waker::wake);
        settle(dom);
    }

    /// Whether the dialog is up and its owner's signal says so, and whether its button waits.
    fn state(dom: &VirtualDom, probe: Probe) -> (bool, bool) {
        dom.in_runtime(|| {
            let slot = probe.host.slot.peek();
            let shown = slot.as_ref().unwrap();
            assert_eq!(*probe.open.peek(), !shown.leaving);
            (!shown.leaving, shown.running.is_some())
        })
    }

    #[test]
    fn a_late_reply_leaves_the_dialog_opened_next_alone() {
        for closes in [true, false] {
            let (mut dom, probe) = mount();
            save(&mut dom, probe);
            assert_eq!(state(&dom, probe), (true, true), "the work runs");
            set_open(&mut dom, probe, false);
            assert!(!state(&dom, probe).0, "back closes a busy dialog");
            set_open(&mut dom, probe, true);
            assert_eq!(state(&dom, probe), (true, false), "its button is fresh");
            reply(&mut dom, probe, 0, closes);
            assert_eq!(state(&dom, probe), (true, false), "closes: {closes}");
        }
    }

    #[test]
    fn a_late_reply_leaves_the_next_dialog_s_own_work_running() {
        for closes in [true, false] {
            let (mut dom, probe) = mount();
            save(&mut dom, probe);
            set_open(&mut dom, probe, false);
            set_open(&mut dom, probe, true);
            save(&mut dom, probe);
            reply(&mut dom, probe, 0, closes);
            assert_eq!(state(&dom, probe), (true, true), "closes: {closes}");
            assert!(dioxus_ssr::render(&dom).contains(">Saving...</button>"));
            reply(&mut dom, probe, 1, true);
            assert!(!state(&dom, probe).0, "its own reply closes it");
        }
    }

    #[test]
    fn a_dialog_built_again_while_it_is_open_is_still_the_same_opening() {
        let (mut dom, probe) = mount();
        save(&mut dom, probe);
        set_open(&mut dom, probe, true);
        reply(&mut dom, probe, 0, true);
        assert!(!state(&dom, probe).0, "its work still closes it");
    }
}
