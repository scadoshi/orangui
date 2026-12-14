//! The app's toast stack, behind the `toast` feature. Styled by
//! `assets/toast.css` ([`TOAST_CSS`](crate::TOAST_CSS)).
//!
//! Toasts stack in a column in the bottom-left corner, the newest at the bottom, each one whole
//! and none over another. A toast stamps as it lands, stays its life with its clock held while
//! the pointer rests on it or the keyboard is in it, and one pushed under a key already showing ([`LiveToasts`]) changes in
//! place. A toast pushed again while the same one shows, the same title, description and type,
//! never stacks a twin: the one showing starts its life over with a small nudge.
//!
//! A host that tells the stack which screen is up (`ToastStack`'s `screen`) has each toast leave,
//! by its usual exit, once the screen it landed on is left, unless its title carries
//! [`CARRY_MARK`](orangui_core::toast::CARRY_MARK) ([`carry_title`](orangui_core::toast::carry_title)).

use std::cell::RefCell;
use std::collections::HashMap;
use std::iter;
use std::rc::Rc;
use std::time::Duration;

use dioxus::dioxus_core::DynamicNode;
use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::point_interaction::{
    InteractionElementOffset, InteractionLocation, ModifiersInteraction, PointerInteraction,
};
use dioxus::html::{HasMouseData, Modifiers};
use dioxus::prelude::*;
use dioxus_primitives::toast::{
    Toast, ToastCloseButton, ToastContent, ToastOptions, ToastProps, ToastPropsWithOwner,
    ToastProvider, ToastTitle, ToastType, Toasts,
};
use orangui_core::live_toast::{LiveText, live_key, live_title};
use orangui_core::toast::carried;

use crate::{AppLifecycle, TOAST_LIFE, entrance};

/// The toast provider with the column stack. Wrap the router in it; every `use_toast` below
/// reaches it.
#[component]
pub fn ToastStack(
    /// How many toasts show at once.
    #[props(default = 3)]
    max_toasts: usize,
    /// How long a toast stays when its call passes no duration.
    #[props(default = TOAST_LIFE)]
    default_duration: Duration,
    /// The screen the app is on, as any text that changes when the user leaves it, such as the
    /// route's path. Each toast notes it as it lands and leaves once it changes, unless its title
    /// carries the carry mark. Without it every toast lives out its own life.
    #[props(default)]
    screen: Option<ReadSignal<String>>,
    children: Element,
) -> Element {
    // A leaving toast fades from where it sat, a width change eases, and the stack clears a
    // dock under it.
    use_hook(|| {
        document::eval(crate::TOAST_LEAVE_JS);
        document::eval(crate::TOAST_WIDTH_JS);
        document::eval(crate::TOAST_CLEAR_JS);
    });
    use_context_provider(|| LiveToasts(Signal::new(HashMap::new())));
    use_context_provider(|| ToastScreen(screen));
    use_context_provider(ShownToasts::default);

    rsx! {
        ToastProvider {
            max_toasts,
            default_duration: Some(default_duration),
            class: "toast-container",
            render_toast: move |props: ToastPropsWithOwner| {
                let toast = DynamicNode::Component(props.into_vcomponent(StackToast));
                rsx! { {toast} }
            },
            {children}
        }
    }
}

/// One toast in the stack: a keyed one ([`LiveToast`]) or a plain one as the library draws it.
#[expect(non_snake_case, reason = "a component, named as one")]
fn StackToast(props: ToastProps) -> Element {
    let mut props = props;
    let carry = carried(&props.title).map(str::to_owned);
    let carries = carry.is_some();
    if let Some(title) = carry {
        props.title = title;
    }
    use_leave_with_screen(props.on_close, carries);
    if let Some(name) = live_key(&props.title).map(str::to_owned) {
        return rsx! { LiveToast { name, toast: props } };
    }
    rsx! { PlainToast { toast: props } }
}

/// What a plain toast says: two toasts that say the same are one toast shown twice.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Says {
    title: String,
    description: Option<String>,
    toast_type: ToastType,
}

impl Says {
    fn of(toast: &ToastProps) -> Self {
        Self {
            title: toast.title.clone(),
            description: toast.description.clone(),
            toast_type: toast.toast_type,
        }
    }
}

/// A plain toast showing: the library's id for it, what it says, and how many times it has been
/// pushed again since it landed.
#[derive(Clone, Debug)]
struct Shown {
    id: usize,
    says: Says,
    repeats: Signal<u32>,
}

/// The plain toasts showing, so a toast pushed again finds the one already up.
#[derive(Clone, Debug, Default)]
struct ShownToasts(Rc<RefCell<Vec<Shown>>>);

impl ShownToasts {
    /// The repeat count of the toast showing that says the same as toast `id`, if one does;
    /// otherwise notes toast `id` as showing, counting its repeats in `repeats`.
    fn claim(&self, id: usize, says: Says, repeats: Signal<u32>) -> Option<Signal<u32>> {
        let Ok(mut shown) = self.0.try_borrow_mut() else {
            return None;
        };
        if let Some(original) = shown.iter().find(|s| s.id != id && s.says == says) {
            return Some(original.repeats);
        }
        shown.push(Shown { id, says, repeats });
        None
    }

    /// Forgets toast `id` as it leaves.
    fn release(&self, id: usize) {
        if let Ok(mut shown) = self.0.try_borrow_mut() {
            shown.retain(|s| s.id != id);
        }
    }
}

/// A plain toast. One that says the same as a toast already showing counts as a repeat of it: it
/// adds one to that toast's repeats and closes at once, drawing nothing, and the toast showing is
/// drawn afresh, so its clock starts over and it nudges where it sits (toast.css).
#[component]
fn PlainToast(toast: ToastProps) -> Element {
    let shown = use_context::<ShownToasts>();
    let id = toast.id;
    let on_close = toast.on_close;
    let repeats = use_signal(|| 0_u32);
    let repeat_of = use_hook(|| shown.claim(id, Says::of(&toast), repeats));
    use_drop(move || shown.release(id));
    use_effect(move || {
        if let Some(mut original) = repeat_of {
            original.with_mut(|count| *count = count.wrapping_add(1));
            close(on_close);
        }
    });
    if repeat_of.is_some() {
        return rsx! {};
    }
    let count = repeats();
    rsx! {
        for repeat in iter::once(count) {
            StackItem { key: "{repeat}", toast: toast.clone(), updated: false, repeated: repeat > 0 }
        }
    }
}

/// How often a toast's clock counts down, in milliseconds.
const TICK_MS: u32 = 100;

/// A toast's remaining life, counted down only while nothing holds it and the app is on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Clock {
    left: Duration,
    /// Whether the app was in the background at the last tick.
    away: bool,
}

impl Clock {
    /// A clock with `left` to run, the app on screen.
    const fn new(left: Duration) -> Self {
        Self { left, away: false }
    }

    /// Counts `step` off the life unless `held`, or the app is `away` now or was at the last
    /// tick, since a step that spans the background is time no one saw; true once the life has
    /// run out.
    fn tick(&mut self, step: Duration, held: bool, away: bool) -> bool {
        if !held && !away && !self.away {
            self.left = self.left.saturating_sub(step);
        }
        self.away = away;
        self.left.is_zero()
    }
}

/// The time from `from` to `to`, in milliseconds on [`entrance::now_ms`]'s clock; nothing if the
/// clock went back.
fn elapsed(from: f64, to: f64) -> Duration {
    Duration::try_from_secs_f64((to - from) / 1000.0).unwrap_or_default()
}

/// Whether releasing `key` inside a toast means the keyboard moved focus there.
fn focuses(key: &Key) -> bool {
    *key == Key::Tab
}

/// What holds a toast's clock: a mouse resting on the toast, or keyboard focus inside it. A tap
/// or a click holds nothing, so a toast clicked once still leaves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Hold {
    pointer: bool,
    keys: bool,
}

impl Hold {
    const fn any(self) -> bool {
        self.pointer || self.keys
    }
}

/// A toast as the stack draws it, timed by its own [`Clock`] in place of the library's timer, so
/// its life holds while the pointer rests on it, the keyboard is in it or the app is in the
/// background (under a [`use_app_lifecycle_root`](crate::use_app_lifecycle_root)), with no
/// stylesheet needed. `updated` marks a keyed toast's update, which holds its place rather than landing
/// again, and `repeated` a plain toast pushed again, which nudges where it sits (toast.css).
#[component]
fn StackItem(toast: ToastProps, updated: bool, #[props(default)] repeated: bool) -> Element {
    let mut toast = toast;
    let life = toast.duration.take();
    let on_close = toast.on_close;
    let mut hold = use_signal(Hold::default);
    let app = use_hook(try_consume_context::<AppLifecycle>);
    use_hook(move || {
        let Some(life) = life else {
            return;
        };
        spawn(async move {
            let mut clock = Clock::new(life);
            let mut last = entrance::now_ms();
            loop {
                entrance::sleep_ms(TICK_MS).await;
                // The time that passed, not the tick asked for: a page wakes late under load,
                // and its toast's life still ends on time.
                let now = entrance::now_ms();
                let step = elapsed(last, now);
                last = now;
                let away = app.is_some_and(|a| a.in_background());
                if clock.tick(step, hold.peek().any(), away) {
                    close(on_close);
                    break;
                }
            }
        });
    });
    rsx! {
        div {
            class: "toast-item",
            "data-live-update": updated.then_some("true"),
            "data-repeat": repeated.then_some("true"),
            onpointerenter: move |e| {
                if e.pointer_type() == "mouse" {
                    hold.write().pointer = true;
                }
            },
            onpointerleave: move |_| hold.write().pointer = false,
            // Tab lands focus in the toast before its key comes up, so a Tab
            // released inside is keyboard focus. A click raises none, and any
            // other key released after a click is not one.
            onkeyup: move |e| {
                if focuses(&e.key()) {
                    hold.write().keys = true;
                }
            },
            onfocusout: move |_| hold.write().keys = false,
            {Toast(toast)}
            ToastIcons {}
        }
    }
}

/// Closes a toast through its `on_close`, by the same exit as its ×, when no one clicked it.
fn close(on_close: Callback<MouseEvent>) {
    on_close.call(Event::new(Rc::new(MouseData::new(NoClick)), false));
}

/// The screen [`ToastStack`] was told about, if any, for each toast to leave with.
#[derive(Clone, Copy)]
struct ToastScreen(Option<ReadSignal<String>>);

/// Closes the toast through `on_close`, by the same exit as its ×, once the screen it landed on is
/// left, unless it `carries` over. A toast notes the screen as it mounts, on the render after it is
/// shown, so one shown in the same update as a screen change lands on the new screen.
fn use_leave_with_screen(on_close: Callback<MouseEvent>, carries: bool) {
    let ToastScreen(screen) = use_context::<ToastScreen>();
    let landed_on = use_hook(|| screen.map(|screen| screen.peek().clone()));
    let mut left = use_signal(|| false);
    use_effect(move || {
        let (Some(screen), Some(landed_on)) = (screen, landed_on.as_ref()) else {
            return;
        };
        if carries || *screen.read() == *landed_on || *left.peek() {
            return;
        }
        left.set(true);
        close(on_close);
    });
}

/// The click a toast's `on_close` takes when no one clicked: closing it because its life ran out
/// or its screen was left. Nothing reads it; the library's `on_close` only removes the toast.
struct NoClick;

impl InteractionLocation for NoClick {
    fn client_coordinates(&self) -> ClientPoint {
        ClientPoint::origin()
    }

    fn screen_coordinates(&self) -> ScreenPoint {
        ScreenPoint::origin()
    }

    fn page_coordinates(&self) -> PagePoint {
        PagePoint::origin()
    }
}

impl InteractionElementOffset for NoClick {
    fn element_coordinates(&self) -> ElementPoint {
        ElementPoint::origin()
    }
}

impl ModifiersInteraction for NoClick {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl PointerInteraction for NoClick {
    fn trigger_button(&self) -> Option<MouseButton> {
        None
    }

    fn held_buttons(&self) -> MouseButtonSet {
        MouseButtonSet::empty()
    }
}

impl HasMouseData for NoClick {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The keyed toasts showing, each its live text by key. [`ToastStack`] provides it; reach it with
/// [`use_live_toasts`].
///
/// A toast pushed with [`LiveToasts::show`] under a key that is already showing changes that toast
/// in place: its text crossfades where it changed, it doesn't rise or stamp again, and its timer
/// starts over. Under a new key it lands as any toast does.
#[derive(Clone, Copy, Debug)]
pub struct LiveToasts(Signal<HashMap<String, LiveText>>);

impl LiveToasts {
    /// Shows `text` under `key`: updates the toast showing under it, or pushes a new one through
    /// `toasts` as `toast_type` with `options`.
    pub fn show(
        mut self,
        toasts: Toasts,
        key: &str,
        text: String,
        toast_type: ToastType,
        options: ToastOptions,
    ) {
        {
            let mut live = self.0.write();
            if let Some(showing) = live.get_mut(key) {
                showing.update(text);
                return;
            }
            live.insert(key.to_owned(), LiveText::new(text));
        }
        toasts.show(live_title(key), toast_type, options);
    }

    /// Whether a toast under `key` is showing.
    #[must_use]
    pub fn is_showing(&self, key: &str) -> bool {
        self.0.peek().contains_key(key)
    }
}

/// The keyed toasts below [`ToastStack`].
#[must_use]
pub fn use_live_toasts() -> LiveToasts {
    use_context::<LiveToasts>()
}

/// A keyed toast: its live text in the library's toast. Its key leaves [`LiveToasts`] as the
/// toast leaves the list.
#[component]
fn LiveToast(name: String, toast: ToastProps) -> Element {
    let LiveToasts(mut live) = use_live_toasts();
    let gone = name.clone();
    use_drop(move || {
        live.write().remove(&gone);
    });
    let Some(text) = live.read().get(&name).cloned() else {
        return rsx! {};
    };
    let updates = text.updates();
    rsx! {
        for update in iter::once(updates) {
            LiveToastBody { key: "{update}", text: text.clone(), toast: toast.clone() }
        }
    }
}

/// A keyed toast's body, mounted afresh on each update so its clock starts over; an update holds
/// its place rather than rising again (toast.css).
#[component]
fn LiveToastBody(text: LiveText, toast: ToastProps) -> Element {
    let updated = text.updates() > 0;
    let mut toast = toast;
    toast.children = Some(rsx! {
        ToastContent {
            ToastTitle {
                LiveTitle { text }
            }
        }
        ToastCloseButton {}
    });
    rsx! { StackItem { toast, updated } }
}

/// Draws any icon token in the shown toasts' titles as its key, once its toast is on the page: an
/// effect, since a toast renders through a portal, where an element's `onmounted` never fires.
#[component]
fn ToastIcons() -> Element {
    use_effect(|| {
        document::eval(&crate::icon_text::toast_icons_js());
    });
    rsx! {}
}

/// A keyed toast's title: its text whole as it lands; after an update the part the old and new
/// text share, then the new rest with the old rest laid over it, fading out (toast.css).
#[component]
fn LiveTitle(text: LiveText) -> Element {
    let change = text.change();
    let updated = text.updates() > 0;
    rsx! {
        span { class: "toast-live",
            "{change.kept}"
            if updated {
                span { class: "toast-live-change",
                    span { class: "toast-live-new", "{change.new}" }
                    span { class: "toast-live-old", "aria-hidden": "true", "{change.old}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn a_keyed_toast_lands_whole_then_crossfades_what_changed() {
        fn landed() -> Element {
            rsx! { LiveTitle { text: LiveText::new("Pull-ups +1".to_owned()) } }
        }
        fn updated() -> Element {
            let mut text = LiveText::new("Pull-ups +1".to_owned());
            text.update("Pull-ups +2".to_owned());
            rsx! { LiveTitle { text } }
        }
        assert_eq!(
            render(landed),
            "<span class=\"toast-live\">Pull-ups +1</span>"
        );
        assert_eq!(
            render(updated),
            "<span class=\"toast-live\">Pull-ups +<span class=\"toast-live-change\"><span class=\"toast-live-new\">2</span><span class=\"toast-live-old\" aria-hidden=\"true\">1</span></span></span>"
        );
    }

    mod clock {
        use std::time::Duration;

        use dioxus::dioxus_core::NoOpMutations;
        use dioxus_primitives::toast::use_toast;

        use super::super::*;

        #[test]
        fn a_clock_runs_out_after_its_life_and_holds_while_held() {
            let step = Duration::from_millis(100);
            let mut clock = Clock::new(Duration::from_millis(250));
            assert!(!clock.tick(step, false, false), "150ms left");
            assert!(!clock.tick(step, true, false), "held");
            assert!(!clock.tick(step, true, false), "still held");
            assert_eq!(
                clock.left,
                Duration::from_millis(150),
                "nothing counted while held"
            );
            assert!(!clock.tick(step, false, false), "50ms left");
            assert!(clock.tick(step, false, false), "run out, never below zero");
        }

        #[test]
        fn a_toast_raised_in_the_background_waits_to_be_seen() {
            let mut clock = Clock::new(Duration::from_millis(250));
            assert!(!clock.tick(Duration::from_secs(1), false, true), "hidden");
            assert!(
                !clock.tick(Duration::from_secs(60), false, false),
                "the step that spans the background counts nothing"
            );
            assert_eq!(clock.left, Duration::from_millis(250));
            assert!(!clock.tick(Duration::from_millis(100), false, false));
            assert!(
                clock.tick(Duration::from_millis(200), false, false),
                "then it runs out on screen"
            );
        }

        #[test]
        fn a_late_wake_counts_the_time_that_passed() {
            assert_eq!(elapsed(1_000.0, 2_500.0), Duration::from_millis(1_500));
            assert_eq!(elapsed(2_000.0, 1_000.0), Duration::ZERO);
        }

        #[test]
        fn only_tab_marks_keyboard_focus_in_a_toast() {
            assert!(focuses(&Key::Tab));
            assert!(!focuses(&Key::Enter));
            assert!(!focuses(&Key::Character("a".to_owned())));
        }

        #[test]
        fn a_click_holds_nothing_and_a_mouse_or_the_keyboard_does() {
            assert!(!Hold::default().any());
            assert!(
                Hold {
                    pointer: true,
                    keys: false
                }
                .any()
            );
            assert!(
                Hold {
                    pointer: false,
                    keys: true
                }
                .any()
            );
        }

        /// Pushes one short toast and one permanent one.
        #[component]
        fn Pusher() -> Element {
            let toasts = use_toast();
            use_hook(move || {
                toasts.info(
                    "Saved".to_owned(),
                    ToastOptions::default().duration(Duration::from_millis(300)),
                );
                toasts.info("Kept".to_owned(), ToastOptions::default().permanent(true));
            });
            rsx! {}
        }

        fn app() -> Element {
            rsx! {
                ToastStack { Pusher {} }
            }
        }

        #[test]
        fn a_timed_toast_leaves_on_its_own_with_no_stylesheet_and_a_permanent_one_stays() {
            let tokio = tokio::runtime::Builder::new_current_thread()
                .enable_time()
                .build()
                .unwrap();
            let _inside = tokio.enter();
            let mut dom = VirtualDom::new(app);
            dom.rebuild_in_place();
            for _ in 0..8 {
                dom.process_events();
                dom.render_immediate(&mut NoOpMutations);
            }
            let html = dioxus_ssr::render(&dom);
            assert!(html.contains("Saved") && html.contains("Kept"), "{html}");
            for _ in 0..40 {
                tokio.block_on(async {
                    let _ =
                        tokio::time::timeout(Duration::from_millis(50), dom.wait_for_work()).await;
                });
                dom.render_immediate(&mut NoOpMutations);
                if !dioxus_ssr::render(&dom).contains("Saved") {
                    break;
                }
            }
            let html = dioxus_ssr::render(&dom);
            assert!(!html.contains("Saved"), "the timed toast left: {html}");
            assert!(html.contains("Kept"), "the permanent toast stayed: {html}");
        }
    }

    mod screen_life {
        use std::cell::Cell;
        use std::time::Duration;

        use dioxus::dioxus_core::NoOpMutations;
        use dioxus_primitives::toast::use_toast;
        use orangui_core::toast::carry_title;

        use super::super::*;

        thread_local! {
            static PROBE: Cell<Option<(Toasts, Signal<String>)>> = const { Cell::new(None) };
            static WATCHES: Cell<bool> = const { Cell::new(true) };
        }

        /// The toaster and the screen the stack is told about.
        fn probe() -> (Toasts, Signal<String>) {
            PROBE.with(Cell::get).unwrap()
        }

        /// Hands the probe the toaster from under the stack.
        #[component]
        fn Grab(screen: Signal<String>) -> Element {
            let toasts = use_toast();
            PROBE.with(|p| p.set(Some((toasts, screen))));
            rsx! {}
        }

        fn app() -> Element {
            let screen = use_signal(|| "/decks".to_owned());
            let watched = WATCHES.with(Cell::get).then(|| ReadSignal::from(screen));
            rsx! {
                ToastStack { screen: watched, Grab { screen } }
            }
        }

        fn settle(dom: &mut VirtualDom) {
            for _ in 0..8 {
                dom.process_events();
                dom.render_immediate(&mut NoOpMutations);
            }
        }

        /// The titles of the toasts on the page.
        fn shown(dom: &VirtualDom) -> String {
            dioxus_ssr::render(dom)
        }

        fn long() -> ToastOptions {
            ToastOptions::default().duration(Duration::from_secs(600))
        }

        /// Mounts the stack on tokio, which times each toast, and runs `steps` against it.
        fn run(watches: bool, steps: impl FnOnce(&mut VirtualDom)) {
            let tokio = tokio::runtime::Builder::new_current_thread()
                .enable_time()
                .build()
                .unwrap();
            let _inside = tokio.enter();
            WATCHES.with(|w| w.set(watches));
            let mut dom = VirtualDom::new(app);
            dom.rebuild_in_place();
            settle(&mut dom);
            steps(&mut dom);
        }

        fn toast(dom: &mut VirtualDom, title: String) {
            let (toasts, _) = probe();
            dom.in_runtime(|| toasts.info(title, long()));
            settle(dom);
        }

        fn go(dom: &mut VirtualDom, to: &str) {
            let (_, mut screen) = probe();
            dom.in_runtime(|| screen.set(to.to_owned()));
            settle(dom);
        }

        #[test]
        fn a_toast_leaves_when_the_screen_changes() {
            run(true, |dom| {
                toast(dom, "Filter applied".to_owned());
                assert!(shown(dom).contains("Filter applied"), "{}", shown(dom));
                go(dom, "/decks/1");
                assert!(!shown(dom).contains("Filter applied"), "{}", shown(dom));
            });
        }

        #[test]
        fn a_carried_toast_stays_on_the_next_screen_without_its_mark() {
            run(true, |dom| {
                toast(dom, carry_title("Copied to clipboard"));
                go(dom, "/decks/1");
                let html = shown(dom);
                assert!(html.contains("Copied to clipboard"), "{html}");
                assert!(!html.contains("carry:"), "the mark is never drawn: {html}");
            });
        }

        #[test]
        fn a_toast_shown_as_the_screen_changes_lives_on_the_new_screen() {
            run(true, |dom| {
                let (toasts, mut screen) = probe();
                dom.in_runtime(|| {
                    toasts.info("Deck opened".to_owned(), long());
                    screen.set("/decks/2".to_owned());
                });
                settle(dom);
                assert!(shown(dom).contains("Deck opened"), "{}", shown(dom));
            });
        }

        #[test]
        fn a_stack_told_no_screen_keeps_every_toast() {
            run(false, |dom| {
                toast(dom, "Filter applied".to_owned());
                go(dom, "/decks/1");
                assert!(shown(dom).contains("Filter applied"), "{}", shown(dom));
            });
        }
    }
}
