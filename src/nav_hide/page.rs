//! The listeners that move the bar. They write its style straight to the page, in an animation
//! frame, so a scroll renders nothing.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gloo_timers::callback::Timeout;
use web_sys::wasm_bindgen::JsCast;
use web_sys::wasm_bindgen::closure::Closure;
use web_sys::{
    AddEventListenerOptions, Document, DomMatrixReadOnly, Event, EventTarget, HtmlElement,
    KeyboardEvent, TouchEvent, Window,
};

use super::{PHONE, slide};

/// An open menu, drawer or dialog.
const OPEN_LAYER: &str = ".bottom-sheet.show, .alert-dialog[data-state='open']";
/// How long a scroll rests before a bar left partway eases to an end.
const REST_MS: u32 = 140;
/// How long after the window's width changes the page is still finding its place.
const TURN_MS: f64 = 300.0;

/// Easing to an end.
const SETTLING: &str = "nav-settling";
/// More than half gone, so presses go to the page.
const AWAY: &str = "nav-away";

/// How the bar gets to where it is pushed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pace {
    AtOnce,
    Eased,
}

/// A bar that follows the page's scroll until this is dropped.
pub(super) struct Following {
    bar: Rc<Bar>,
    _listeners: Vec<Listener>,
}

impl Following {
    /// Follows with the bar whose toggle is marked `mark`, or `None` when the page has no such bar.
    pub(super) fn start(mark: u64) -> Option<Self> {
        let window = web_sys::window()?;
        let document = window.document()?;
        let toggle = document.query_selector(&format!("[data-nav-fold='{mark}']"));
        let element = toggle.ok()??.closest(".nav-wrapper").ok()??;
        let element = element.dyn_into::<HtmlElement>().ok()?;
        let bar = Bar::new(window.clone(), document, element.clone());
        let listeners = vec![
            Listener::new(&window, "scroll", &bar, |bar, _| bar.request_frame()),
            Listener::new(&window, "resize", &bar, |bar, _| {
                bar.notice_turn();
            }),
            Listener::new(&window, "touchstart", &bar, |bar, _| {
                bar.is_touched.set(true);
            }),
            Listener::new(&window, "touchend", &bar, Bar::lift),
            Listener::new(&window, "touchcancel", &bar, Bar::lift),
            Listener::new(&window, "keydown", &bar, |bar, event| {
                let key = event.dyn_ref::<KeyboardEvent>().map(KeyboardEvent::key);
                if key.as_deref() == Some("Tab") {
                    bar.settle(Pace::AtOnce);
                }
            }),
            Listener::new(&element, "focusin", &bar, |bar, _| {
                if bar.has_keyboard_focus() {
                    bar.push(0.0, Pace::AtOnce);
                }
            }),
            Listener::new(&element, "transitionend", &bar, |bar, event| {
                if event.target().as_ref() == Some(bar.element.as_ref()) {
                    bar.push(bar.pushed.get(), Pace::AtOnce);
                }
            }),
        ];
        Some(Self {
            bar,
            _listeners: listeners,
        })
    }
}

impl Drop for Following {
    fn drop(&mut self) {
        self.bar.push(0.0, Pace::AtOnce);
    }
}

/// The bar in the page and what is known of the scroll.
struct Bar {
    window: Window,
    document: Document,
    element: HtmlElement,
    /// How far up it is, or is easing to.
    pushed: Cell<f64>,
    /// The page's scroll position at the last frame.
    last_top: Cell<f64>,
    /// The window's width, and when it last changed.
    width: Cell<f64>,
    turned_at: Cell<f64>,
    is_touched: Cell<bool>,
    /// Runs [`Bar::follow`] in an animation frame.
    on_frame: Closure<dyn FnMut()>,
    /// The frame asked for and not run yet.
    frame: Cell<Option<i32>>,
    /// Ends in a settle, unless a scroll replaces it first.
    rest: RefCell<Option<Timeout>>,
}

impl Bar {
    fn new(window: Window, document: Document, element: HtmlElement) -> Rc<Self> {
        let bar = Rc::new_cyclic(|bar| {
            let bar = std::rc::Weak::<Self>::clone(bar);
            let on_frame = Closure::new(move || {
                if let Some(bar) = bar.upgrade() {
                    bar.follow();
                }
            });
            Self {
                window,
                document,
                element,
                pushed: Cell::new(0.0),
                last_top: Cell::new(0.0),
                width: Cell::new(0.0),
                turned_at: Cell::new(f64::NEG_INFINITY),
                is_touched: Cell::new(false),
                on_frame,
                frame: Cell::new(None),
                rest: RefCell::new(None),
            }
        });
        bar.width.set(bar.window_width());
        bar.last_top.set(bar.top());
        bar
    }

    /// Asks for one frame, however many scrolls come before it.
    fn request_frame(&self) {
        if self.frame.get().is_none() {
            let callback = self.on_frame.as_ref().unchecked_ref();
            self.frame
                .set(self.window.request_animation_frame(callback).ok());
        }
    }

    /// Moves the bar by what the page scrolled since the last frame.
    fn follow(self: &Rc<Self>) {
        self.frame.set(None);
        self.notice_turn();
        let end = self.page_end();
        let top = self.top();
        let travel = slide::travel(self.last_top.replace(top), top, end);
        if self.now() - self.turned_at.get() < TURN_MS || !self.is_phone() {
            return;
        }
        self.settle_soon();
        if self.is_under_a_layer() {
            return;
        }
        let height = self.height();
        let pushed = if end < height || self.has_keyboard_focus() {
            0.0
        } else {
            slide::pushed(self.drawn(), travel, top, height)
        };
        self.push(pushed, Pace::AtOnce);
    }

    /// Shows the bar whole when the window's width changed. A phone's toolbars change only its
    /// height.
    fn notice_turn(&self) {
        let width = self.window_width();
        if self.width.replace(width).total_cmp(&width).is_ne() {
            self.turned_at.set(self.now());
            self.last_top.set(self.top());
            self.push(0.0, Pace::AtOnce);
        }
    }

    /// A finger left the page.
    fn lift(self: &Rc<Self>, event: &Event) {
        // Only touch events come here. An `instanceof` check would fail in a browser without
        // the class.
        let touches = event.unchecked_ref::<TouchEvent>().touches();
        self.is_touched.set(touches.length() > 0);
        self.settle_soon();
    }

    fn settle_soon(self: &Rc<Self>) {
        let bar = Rc::downgrade(self);
        let rest = Timeout::new(REST_MS, move || {
            if let Some(bar) = bar.upgrade()
                && !bar.is_touched.get()
            {
                bar.settle(Pace::Eased);
            }
        });
        self.rest.replace(Some(rest));
    }

    /// Takes a bar left partway, or still easing, to its end.
    fn settle(&self, pace: Pace) {
        let pushed = self.pushed.get();
        let height = self.height();
        if slide::is_partway(pushed, height) {
            let rest = if self.is_under_a_layer() {
                0.0
            } else {
                slide::rest(pushed, self.last_top.get(), height)
            };
            self.push(rest, pace);
        } else if pace == Pace::AtOnce && self.is_settling() {
            self.push(pushed, pace);
        }
    }

    /// Draws the bar `pushed` up. Once gone and at rest it is back in its place, unseen: moved
    /// out of the window, a browser would scroll the page to reach what the keyboard focuses
    /// in it.
    fn push(&self, pushed: f64, pace: Pace) {
        self.pushed.set(pushed);
        let height = self.height();
        let style = self.element.style();
        let classes = self.element.class_list();
        // The page can refuse none of these writes: every name and value is well formed.
        let _ = classes.toggle_with_force(SETTLING, pace == Pace::Eased);
        let _ = classes.toggle_with_force(AWAY, slide::is_mostly_gone(pushed, height));
        let _ = if slide::is_partway(pushed, height) || pace == Pace::Eased {
            style.set_property("transform", &format!("translateY({}px)", -pushed))
        } else {
            style.remove_property("transform").map(drop)
        };
        let _ = if pushed > 0.0 {
            let fade = slide::fade(pushed, height).to_string();
            style.set_property("--header-fade", &fade)
        } else {
            style.remove_property("--header-fade").map(drop)
        };
    }

    /// How far up the bar is on screen: partway through an ease, not at its end. Under reduced
    /// motion it has no transform, so its fade tells.
    fn drawn(&self) -> f64 {
        let pushed = self.pushed.get();
        if !self.is_settling() {
            return pushed;
        }
        let Ok(Some(style)) = self.window.get_computed_style(&self.element) else {
            return pushed;
        };
        let transform = style.get_property_value("transform").unwrap_or_default();
        let up = DomMatrixReadOnly::new_with_str(&transform).map_or(0.0, |matrix| -matrix.m42());
        if up > 0.0 {
            return up;
        }
        let fade = style.get_property_value("opacity").unwrap_or_default();
        let fade: Result<f64, _> = fade.parse();
        fade.map_or(pushed, |fade| slide::pushed_at(fade, self.height()))
    }

    fn is_settling(&self) -> bool {
        self.element.class_list().contains(SETTLING)
    }

    fn is_phone(&self) -> bool {
        let phone = self.window.match_media(PHONE);
        phone.is_ok_and(|phone| phone.is_some_and(|phone| phone.matches()))
    }

    fn is_under_a_layer(&self) -> bool {
        let layer = self.document.query_selector(OPEN_LAYER);
        layer.is_ok_and(|layer| layer.is_some())
    }

    fn has_keyboard_focus(&self) -> bool {
        let focused = self.element.query_selector(":focus-visible");
        focused.is_ok_and(|focused| focused.is_some())
    }

    fn height(&self) -> f64 {
        f64::from(self.element.offset_height())
    }

    fn page_end(&self) -> f64 {
        let root = self.document.document_element();
        let content = root.map_or(0, |root| root.scroll_height());
        let window = self.window.inner_height().ok();
        let window = window.and_then(|height| height.as_f64()).unwrap_or(0.0);
        slide::page_end(f64::from(content), window)
    }

    fn top(&self) -> f64 {
        slide::position(self.window.scroll_y().unwrap_or(0.0), self.page_end())
    }

    fn window_width(&self) -> f64 {
        let width = self.window.inner_width().ok();
        width.and_then(|width| width.as_f64()).unwrap_or(0.0)
    }

    fn now(&self) -> f64 {
        self.window.performance().map_or(0.0, |clock| clock.now())
    }
}

impl Drop for Bar {
    fn drop(&mut self) {
        if let Some(frame) = self.frame.get() {
            // Refused only when the page is already gone.
            let _ = self.window.cancel_animation_frame(frame);
        }
    }
}

/// A passive listener that leaves the page when dropped.
struct Listener {
    target: EventTarget,
    event: &'static str,
    callback: Closure<dyn FnMut(Event)>,
}

impl Listener {
    fn new(
        target: &EventTarget,
        event: &'static str,
        bar: &Rc<Bar>,
        answer: impl Fn(&Rc<Bar>, &Event) + 'static,
    ) -> Self {
        let bar = Rc::clone(bar);
        let callback = Closure::<dyn FnMut(Event)>::new(move |event: Event| answer(&bar, &event));
        let options = AddEventListenerOptions::new();
        options.set_passive(true);
        // Refused only for a callback that is not a function.
        let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
            event,
            callback.as_ref().unchecked_ref(),
            &options,
        );
        Self {
            target: target.clone(),
            event,
            callback,
        }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let callback = self.callback.as_ref().unchecked_ref();
        let _ = self
            .target
            .remove_event_listener_with_callback(self.event, callback);
    }
}
