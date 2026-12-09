//! Fires events at a built [`VirtualDom`] in the unit tests, as a renderer would.

use std::any::Any;
use std::rc::Rc;

use dioxus::dioxus_core::{AttributeValue, ElementId, Event, Mutation, Mutations, NoOpMutations};
use dioxus::html::{PlatformEventData, SerializedHtmlEventConverter, SerializedMouseData};
use dioxus::prelude::*;

/// Builds `app` and returns it with the edits a renderer would apply.
pub(crate) fn build(app: fn() -> Element) -> (VirtualDom, Vec<Mutation>) {
    dioxus::html::set_event_converter(Box::new(SerializedHtmlEventConverter));
    let mut dom = VirtualDom::new(app);
    let mut edits = Mutations::default();
    dom.rebuild(&mut edits);
    (dom, edits.edits)
}

/// The elements listening for `name`, in the order they were built.
pub(crate) fn listening(edits: &[Mutation], name: &str) -> Vec<ElementId> {
    edits
        .iter()
        .filter_map(|edit| {
            let Mutation::NewEventListener { name: n, id } = edit else {
                return None;
            };
            (n == name).then_some(*id)
        })
        .collect()
}

/// The first element whose dynamic `class` is exactly `class`.
pub(crate) fn with_class(edits: &[Mutation], class: &str) -> Option<ElementId> {
    edits.iter().find_map(|edit| {
        let Mutation::SetAttribute {
            name: "class",
            value: AttributeValue::Text(v),
            id,
            ..
        } = edit
        else {
            return None;
        };
        (v == class).then_some(*id)
    })
}

/// Fires the mouse event `name` at `id` and renders; true while its default action stands.
pub(crate) fn mouse(dom: &mut VirtualDom, name: &str, id: ElementId) -> bool {
    let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(
        SerializedMouseData::default(),
    )));
    let event = Event::new(data, true);
    dom.runtime().handle_event(name, event.clone(), id);
    dom.render_immediate(&mut NoOpMutations);
    event.default_action_enabled()
}
