//! A mouse selects text in a drawer: only a touch pulls the drawer from its body. The title bar
//! and the handle pull with either.

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::point_interaction::{
    InteractionElementOffset, InteractionLocation, ModifiersInteraction, PointerInteraction,
};
use dioxus::html::{HasPointerData, Modifiers, PointerData};
use dioxus::prelude::*;
use orangui::{Pull, SheetDrag, use_sheet_drag, use_sheet_drag_toward};

/// One pointer of `kind` at `x`, on a level line across the page.
struct Pointer {
    kind: &'static str,
    x: f64,
}

impl InteractionLocation for Pointer {
    fn client_coordinates(&self) -> ClientPoint {
        ClientPoint::new(self.x, 200.0)
    }

    fn screen_coordinates(&self) -> ScreenPoint {
        ScreenPoint::new(self.x, 200.0)
    }

    fn page_coordinates(&self) -> PagePoint {
        PagePoint::new(self.x, 200.0)
    }
}

impl InteractionElementOffset for Pointer {
    fn element_coordinates(&self) -> ElementPoint {
        ElementPoint::new(self.x, 200.0)
    }
}

impl ModifiersInteraction for Pointer {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl PointerInteraction for Pointer {
    fn trigger_button(&self) -> Option<MouseButton> {
        Some(MouseButton::Primary)
    }

    fn held_buttons(&self) -> MouseButtonSet {
        MouseButton::Primary.into()
    }
}

impl HasPointerData for Pointer {
    fn pointer_id(&self) -> i32 {
        1
    }

    fn width(&self) -> f64 {
        1.0
    }

    fn height(&self) -> f64 {
        1.0
    }

    fn pressure(&self) -> f32 {
        0.5
    }

    fn tangential_pressure(&self) -> f32 {
        0.0
    }

    fn tilt_x(&self) -> i32 {
        0
    }

    fn tilt_y(&self) -> i32 {
        0
    }

    fn twist(&self) -> i32 {
        0
    }

    fn pointer_type(&self) -> String {
        self.kind.to_owned()
    }

    fn is_primary(&self) -> bool {
        true
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn at(kind: &'static str, x: f64) -> PointerEvent {
    Event::new(Rc::new(PointerData::new(Pointer { kind, x })), true)
}

thread_local! {
    static DRAGS: Cell<Option<(SheetDrag, SheetDrag)>> = const { Cell::new(None) };
}

fn app() -> Element {
    let open = use_signal(|| true);
    let dismiss = use_callback(|()| {});
    let right = use_sheet_drag(open.into(), dismiss);
    let left = use_sheet_drag_toward(open.into(), dismiss, Pull::Left);
    DRAGS.set(Some((right, left)));
    rsx! {}
}

/// The class of a drawer on the right, then of one on the left, once `press` puts a `kind` of
/// pointer down on each and it moves 40px the way that drawer closes.
fn pulled(kind: &'static str, press: fn(SheetDrag, &PointerEvent)) -> [&'static str; 2] {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let (right, left) = DRAGS.get().unwrap();
    dom.in_scope(ScopeId::APP, || {
        [(right, 540.0), (left, 460.0)].map(|(drag, to)| {
            press(drag, &at(kind, 500.0));
            drag.follow(&at(kind, to));
            drag.class()
        })
    })
}

const PULLED: [&str; 2] = [" sheet-dragging-right", " sheet-dragging-left"];

#[test]
fn a_mouse_or_a_pen_on_a_drawer_s_body_never_pulls_it() {
    for kind in ["mouse", "pen"] {
        assert_eq!(pulled(kind, SheetDrag::arm), ["", ""], "{kind}");
    }
}

#[test]
fn a_finger_on_a_drawer_s_body_pulls_it() {
    assert_eq!(pulled("touch", SheetDrag::arm), PULLED);
}

#[test]
fn the_title_bar_and_the_handle_pull_with_a_mouse_and_a_finger() {
    for kind in ["mouse", "touch"] {
        assert_eq!(pulled(kind, SheetDrag::start), PULLED, "{kind}");
    }
}
