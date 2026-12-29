//! What is typed into a text box stays the box's own: no draw writes it back, so a slow draw of
//! older text never takes newer keys out. The box is written only when its text moves another way.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::dioxus_core::{AttributeValue, ElementId, Mutation, Mutations, Runtime};
use dioxus::document::{Document, Eval, NoOpDocument};
use dioxus::html::{
    FileData, FormValue, HasFileData, HasFormData, HtmlEventConverter, PlatformEventData,
};
use dioxus::prelude::*;
use orangui::{TextInput, use_typed_text};

/// Text typed into a box: all it holds after the key.
#[derive(Clone)]
struct Typed(String);

impl HasFileData for Typed {
    fn files(&self) -> Vec<FileData> {
        Vec::new()
    }
}

impl HasFormData for Typed {
    fn value(&self) -> String {
        self.0.clone()
    }
    fn valid(&self) -> bool {
        true
    }
    fn values(&self) -> Vec<(String, FormValue)> {
        Vec::new()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

struct Events;

/// The conversions of the event kinds no test sends.
macro_rules! never_sent {
    ($($convert:ident -> $data:ident),* $(,)?) => {
        $(fn $convert(&self, _: &PlatformEventData) -> dioxus::html::$data {
            unimplemented!("only typing is sent")
        })*
    };
}

impl HtmlEventConverter for Events {
    fn convert_form_data(&self, event: &PlatformEventData) -> FormData {
        FormData::new(event.downcast::<Typed>().unwrap().clone())
    }

    never_sent! {
        convert_animation_data -> AnimationData,
        convert_cancel_data -> CancelData,
        convert_clipboard_data -> ClipboardData,
        convert_composition_data -> CompositionData,
        convert_drag_data -> DragData,
        convert_focus_data -> FocusData,
        convert_image_data -> ImageData,
        convert_keyboard_data -> KeyboardData,
        convert_media_data -> MediaData,
        convert_mounted_data -> MountedData,
        convert_mouse_data -> MouseData,
        convert_pointer_data -> PointerData,
        convert_resize_data -> ResizeData,
        convert_scroll_data -> ScrollData,
        convert_selection_data -> SelectionData,
        convert_toggle_data -> ToggleData,
        convert_touch_data -> TouchData,
        convert_transition_data -> TransitionData,
        convert_visible_data -> VisibleData,
        convert_wheel_data -> WheelData,
    }
}

thread_local! {
    /// Every script the box ran.
    static SCRIPTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// A document that notes each script and answers none.
struct Noted;

impl Document for Noted {
    fn eval(&self, js: String) -> Eval {
        SCRIPTS.with_borrow_mut(|scripts| scripts.push(js));
        NoOpDocument.eval(String::new())
    }
}

/// A document that runs a box's delete as a browser does: at once, inside the event that asked for
/// it, unless the script waits. Deleting sends the box an input event before it returns.
struct Browser;

impl Document for Browser {
    fn eval(&self, js: String) -> Eval {
        if js.contains("document.execCommand('delete')") {
            if js.starts_with("setTimeout(") {
                WAITING.set(true);
            } else {
                send(&Runtime::current(), "");
            }
        }
        NoOpDocument.eval(String::new())
    }
}

thread_local! {
    /// The box [`send`] types in.
    static FIELD: Cell<Option<ElementId>> = const { Cell::new(None) };
    /// Whether a delete waits for its event to end.
    static WAITING: Cell<bool> = const { Cell::new(false) };
}

/// Sends the box an input event that leaves it holding `text`.
fn send(runtime: &Rc<Runtime>, text: &str) {
    let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(Typed(text.to_owned()))));
    runtime.handle_event("input", Event::new(data, true), FIELD.get().unwrap());
}

/// The text the page holds for the box.
static TEXT: GlobalSignal<String> = Signal::global(String::new);

/// Which box a test draws.
#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Plain,
    Password,
    /// Keeps the digits.
    Digits,
}

fn page(shape: Shape) -> Element {
    use_context_provider(|| {
        let document: Rc<dyn Document> = Rc::new(Noted);
        document
    });
    let digits = use_callback(|typed: String| -> String {
        typed.chars().filter(char::is_ascii_digit).collect()
    });
    rsx! {
        TextInput {
            value: TEXT.signal(),
            input_type: (shape == Shape::Password).then(|| "password".to_owned()),
            filter: (shape == Shape::Digits).then_some(digits),
        }
        // Drawn from the text, so a key redraws the page around the box too.
        p { "{TEXT}" }
    }
}

struct Screen {
    dom: VirtualDom,
    field: Option<ElementId>,
    /// Each text a draw put in the box.
    drawn: Vec<String>,
}

impl Screen {
    /// The page holding `opening`, with the box's opening draw forgotten.
    fn open(shape: Shape, opening: &'static str) -> Self {
        Self::draw(VirtualDom::new_with_props(page, shape), opening)
    }

    /// [`Self::open`] for any page.
    fn draw(dom: VirtualDom, opening: &'static str) -> Self {
        dioxus::html::set_event_converter(Box::new(Events));
        let mut screen = Self {
            dom,
            field: None,
            drawn: Vec::new(),
        };
        screen.dom.in_runtime(|| *TEXT.write() = opening.to_owned());
        let mut edits = Mutations::default();
        screen.dom.rebuild(&mut edits);
        screen.note(edits);
        assert_eq!(screen.drawn, [opening], "it opens on the page's text");
        screen.settle();
        screen.drawn.clear();
        SCRIPTS.take();
        screen
    }

    fn note(&mut self, edits: Mutations) {
        for edit in edits.edits {
            if let Mutation::NewEventListener { name, id } = edit {
                if name == "input" {
                    self.field = Some(id);
                }
            } else if let Mutation::SetAttribute {
                name: "value",
                value: AttributeValue::Text(text),
                ..
            } = edit
            {
                self.drawn.push(text);
            }
        }
    }

    fn settle(&mut self) {
        for _ in 0..8 {
            let mut edits = Mutations::default();
            self.dom.process_events();
            self.dom.render_immediate(&mut edits);
            self.note(edits);
        }
    }

    fn type_text(&mut self, text: &str) {
        let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(Typed(text.to_owned()))));
        self.dom
            .runtime()
            .handle_event("input", Event::new(data, true), self.field.unwrap());
        self.settle();
    }

    /// The page sets its text to `text` itself.
    fn set(&mut self, text: &str) {
        self.dom.in_runtime(|| *TEXT.write() = text.to_owned());
        self.settle();
    }

    fn text(&self) -> String {
        self.dom.in_runtime(|| TEXT.peek().clone())
    }
}

#[test]
fn no_draw_writes_what_is_typed() {
    for shape in [Shape::Plain, Shape::Password, Shape::Digits] {
        let mut screen = Screen::open(shape, "");
        for typed in ["8", "86", "869"] {
            screen.type_text(typed);
            assert_eq!(screen.text(), typed, "the page holds what was typed");
        }
        assert!(screen.drawn.is_empty(), "a draw wrote: {:?}", screen.drawn);
        let scripts = SCRIPTS.take();
        assert!(scripts.is_empty(), "a script wrote: {scripts:?}");
    }
}

#[test]
fn a_filter_writes_only_over_what_it_was_given() {
    let mut screen = Screen::open(Shape::Digits, "");
    screen.type_text("12a");
    assert_eq!(screen.text(), "12");
    // The same text comes out of the filter again, and the letter still goes.
    screen.type_text("12b");
    assert_eq!(screen.text(), "12");
    let scripts = SCRIPTS.take();
    assert_eq!(scripts.len(), 2, "one for each letter: {scripts:?}");
    for (script, typed) in scripts.iter().zip(["12a", "12b"]) {
        assert!(
            script.contains(&format!(r#"box.value === "{typed}") box.value = "12";"#)),
            "{script}"
        );
    }
    assert!(screen.drawn.is_empty(), "a draw wrote: {:?}", screen.drawn);
}

#[test]
fn a_filters_write_keeps_the_caret() {
    let mut screen = Screen::open(Shape::Digits, "");
    screen.type_text("1a2");
    let scripts = SCRIPTS.take();
    let [script] = scripts.as_slice() else {
        panic!("one write: {scripts:?}")
    };
    // Read before the write, which moves it, and only while the box holds what was typed.
    let read = script
        .find(r#"box.value === "1a2" ? box.selectionStart"#)
        .unwrap();
    let write = script.find(r#"box.value = "12";"#).unwrap();
    // Before and after the "a" is one place in "12".
    let put = script.find("[0,1,1,2][caret]").unwrap();
    assert!(read < write && write < put, "{script}");
    assert!(
        script.ends_with("box.setSelectionRange(place, place);"),
        "{script}"
    );
    // A text the page sets leaves the caret to the browser.
    screen.set("7");
    let scripts = SCRIPTS.take();
    assert!(
        scripts.len() == 1 && !scripts[0].contains("setSelectionRange"),
        "{scripts:?}"
    );
}

#[test]
fn text_refused_whole_is_deleted_as_a_key_would() {
    let mut screen = Screen::open(Shape::Digits, "");
    screen.type_text("x");
    let scripts = SCRIPTS.take();
    let [script] = scripts.as_slice() else {
        panic!("one write: {scripts:?}")
    };
    // iOS drops the next keys of a burst after an empty text is written over the box, so the
    // write stands only for a box the user has left.
    let delete = script
        .find(r#"typed.value === "x") { typed.select(); document.execCommand('delete'); }"#)
        .unwrap();
    let write = script
        .find(r#"box.value === "x") box.value = "";"#)
        .unwrap();
    assert!(delete < write, "{script}");
    // The delete is heard as typing, and writes nothing more.
    screen.type_text("");
    screen.type_text("9");
    assert_eq!(screen.text(), "9");
    assert!(SCRIPTS.take().is_empty(), "nothing writes what is typed");
}

/// The page of [`Shape::Digits`] in a [`Browser`].
fn browser_page() -> Element {
    use_context_provider(|| {
        let document: Rc<dyn Document> = Rc::new(Browser);
        document
    });
    let digits = use_callback(|typed: String| -> String {
        typed.chars().filter(char::is_ascii_digit).collect()
    });
    rsx! {
        TextInput { value: TEXT.signal(), filter: digits }
    }
}

/// A delete run inside the box's own event borrows its listener twice, and Dioxus panics.
#[test]
fn a_letter_refused_in_an_empty_box_is_deleted_once_its_event_is_over() {
    let mut screen = Screen::draw(VirtualDom::new(browser_page), "");
    FIELD.set(screen.field);
    screen.type_text("x");
    assert!(WAITING.take(), "the delete waits");
    send(&screen.dom.runtime(), "");
    screen.settle();
    screen.type_text("9");
    assert_eq!(screen.text(), "9");
}

#[test]
fn text_the_page_sets_is_written() {
    for shape in [Shape::Plain, Shape::Password] {
        let mut screen = Screen::open(shape, "Elves");
        screen.type_text("Elves 2");
        // Back to the text it opened on, then emptied as a `×` does.
        for text in ["Elves", ""] {
            screen.set(text);
            let scripts = SCRIPTS.take();
            assert_eq!(scripts.len(), 1, "{scripts:?}");
            assert!(
                scripts
                    .iter()
                    .all(|js| js.ends_with(&format!(r#"box.value = "{text}";"#))),
                "{scripts:?}"
            );
        }
        screen.set("");
        assert!(SCRIPTS.take().is_empty(), "the box holds it already");
    }
}

/// A box a host draws itself, whose page keeps the digits of what is typed.
fn own_page() -> Element {
    use_context_provider(|| {
        let document: Rc<dyn Document> = Rc::new(Noted);
        document
    });
    let text = use_typed_text(|| TEXT.read().clone());
    rsx! {
        input {
            "value": "{text.opening}",
            "data-typed": "{text.mark}",
            oninput: move |event| {
                text.typed(&event.value(), |typed| {
                    *TEXT.write() = typed.chars().filter(char::is_ascii_digit).collect();
                });
            },
        }
        p { "{TEXT}" }
    }
}

#[test]
fn a_hosts_own_box_holds_its_text_the_same_way() {
    let mut screen = Screen::draw(VirtualDom::new(own_page), "7");
    for typed in ["78", "786"] {
        screen.type_text(typed);
        assert_eq!(screen.text(), typed, "the page holds what was typed");
    }
    assert!(SCRIPTS.take().is_empty(), "nothing writes what is typed");
    // The page keeps the same text again, and the letter still goes, its caret with the digits.
    screen.type_text("7a86");
    let scripts = SCRIPTS.take();
    let [script] = scripts.as_slice() else {
        panic!("one write: {scripts:?}")
    };
    assert!(
        script.contains(r#"box.value === "7a86") box.value = "786";"#)
            && script.contains("[0,1,1,2,3][caret]"),
        "{script}"
    );
    for (text, writes) in [("", 1), ("", 0), ("9", 1)] {
        screen.set(text);
        assert_eq!(SCRIPTS.take().len(), writes, "the page set {text:?}");
    }
    assert!(screen.drawn.is_empty(), "a draw wrote: {:?}", screen.drawn);
}

/// Two texts, and which of them the box is bound to.
fn swapped_page() -> Element {
    use_context_provider(|| {
        let document: Rc<dyn Document> = Rc::new(Noted);
        document
    });
    let other = use_signal(|| "other".to_owned());
    let value = if TEXT.read().is_empty() {
        other
    } else {
        TEXT.signal()
    };
    rsx! {
        TextInput { value }
    }
}

#[test]
fn a_box_bound_to_another_signal_takes_its_text() {
    let mut screen = Screen::draw(VirtualDom::new(swapped_page), "first");
    screen.set("");
    let scripts = SCRIPTS.take();
    assert!(
        scripts
            .last()
            .is_some_and(|js| js.ends_with(r#"box.value = "other";"#)),
        "{scripts:?}"
    );
}
