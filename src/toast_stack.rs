//! The app's toast stack, behind the `toast` feature. Styled by
//! `assets/toast.css` ([`TOAST_CSS`](crate::TOAST_CSS)).
//!
//! Toasts stack in a column in the bottom-left corner, the newest at the bottom, each one whole
//! and none over another. A toast stamps as it lands, stays its life with the clock paused while
//! the pointer rests on it, and one pushed under a key already showing ([`LiveToasts`]) changes in
//! place.
//!
//! A host that tells the stack which screen is up (`ToastStack`'s `screen`) has each toast leave,
//! by its usual exit, once the screen it landed on is left, unless its title carries
//! [`CARRY_MARK`](orangui_core::toast::CARRY_MARK) ([`carry_title`](orangui_core::toast::carry_title)).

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

use crate::TOAST_LIFE;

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
    // A leaving toast fades from where it sat, and a width change eases.
    use_hook(|| {
        document::eval(crate::TOAST_LEAVE_JS);
        document::eval(crate::TOAST_WIDTH_JS);
    });
    use_context_provider(|| LiveToasts(Signal::new(HashMap::new())));
    use_context_provider(|| ToastScreen(screen));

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
    rsx! { StackItem { toast: props, updated: false } }
}

/// A toast as the stack draws it, with its clock beside it in place of the library's timer, so
/// the life pauses while the pointer rests on it. `updated` marks a keyed toast's update, which
/// holds its place rather than landing again (toast.css).
#[component]
fn StackItem(toast: ToastProps, updated: bool) -> Element {
    let mut toast = toast;
    let life = toast.duration.take();
    let on_close = toast.on_close;
    rsx! {
        div {
            class: "toast-item",
            "data-live-update": updated.then_some("true"),
            {Toast(toast)}
            if let Some(life) = life {
                span {
                    class: "toast-clock",
                    style: "--toast-life: {life.as_millis()}ms",
                    onanimationend: move |_| close(on_close),
                }
            }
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
        use dioxus::dioxus_core::NoOpMutations;
        use dioxus_primitives::toast::use_toast;

        use super::super::*;

        /// Pushes one timed toast and one permanent one.
        #[component]
        fn Pusher() -> Element {
            let toasts = use_toast();
            use_hook(move || {
                toasts.info("Saved".to_owned(), ToastOptions::default());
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
        fn a_timed_toast_runs_the_stack_s_clock_and_a_permanent_one_none() {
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
            assert_eq!(
                html.matches("toast-clock").count(),
                1,
                "only the timed toast has a clock: {html}"
            );
            assert!(
                html.contains(&format!("--toast-life: {}ms", TOAST_LIFE.as_millis())),
                "the default life: {html}"
            );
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
