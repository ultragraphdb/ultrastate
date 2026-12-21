// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_reads::CoreSource;

const TYPES: &str = "struct Node { a: i8 } struct Out { node: Node, len: i8 }
    struct Event(EventCase); enum EventCase { Set { x: i8, y: i8 }, Idle }
    struct Note(NoteCase); enum NoteCase { Set { x: i8, y: i8 }, Idle }";

/// Why `TYPES` with `text` is refused; `None` when it is not.
fn refused(text: &str) -> Option<String> {
    let file = format!("{TYPES} {text}");
    CoreSource::parse(&[("src/a.rs", &file)])
        .err()
        .map(|error| error.to_string())
}

fn assert_unfaithful(text: &str, name: &str) {
    let why = refused(text).unwrap_or_default();
    assert!(
        why.contains(&format!("{name} gives another value than its name says")),
        "{text}: {why}"
    );
}

#[test]
fn the_fields_of_every_struct_and_variant_are_known() {
    let source = CoreSource::parse(&[("src/a.rs", TYPES)]).unwrap();
    let fields = |name: &str| source.fields_of(name).map(<[String]>::to_vec);
    let names = |names: &[&str]| Some(names.iter().map(ToString::to_string).collect::<Vec<_>>());
    assert_eq!(fields("Out"), names(&["node", "len"]));
    assert_eq!(fields("Event"), names(&["0"]));
    assert_eq!(fields("EventCase::Set"), names(&["x", "y"]));
    assert_eq!(fields("EventCase::Idle"), names(&[]));
    assert_eq!(fields("Other"), None);
}

#[test]
pub fn two_types_of_one_name_are_refused() {
    assert!(refused("struct Out;").unwrap().contains("two types Out"));
    assert!(refused("enum Out {}").unwrap().contains("two types Out"));
}

#[test]
pub fn a_method_with_the_name_of_a_field_gives_the_field() {
    let faithful = [
        "impl Out { fn node(&self) -> Node { self.node } }",
        "impl Out { fn node(&self) -> &Node { &self.node } }",
        "impl Out { fn len(&self) -> i32 { i32::from(self.len) } }",
        "impl Out { fn other(&self) -> Node { make(self) } }",
        "impl Event { fn case(self) -> EventCase { self.0 } }",
    ];
    for text in faithful {
        assert_eq!(refused(text), None, "{text}");
    }
    let unfaithful = [
        (
            "impl Out { fn node(&self) -> Node { make(self) } }",
            "Out::node",
        ),
        (
            "impl Out { fn node(&self) -> Node { let s = self.node; s } }",
            "Out::node",
        ),
        (
            "impl Out { fn node(&self) -> i8 { self.len } }",
            "Out::node",
        ),
        (
            "impl Out { fn node(&self, b: Node) -> Node { self.node } }",
            "Out::node",
        ),
        (
            "impl Out { fn node(&mut self) -> &mut Node { &mut self.node } }",
            "Out::node",
        ),
        (
            "impl Out { fn len(&self) -> i32 { i64::from(self.len) } }",
            "Out::len",
        ),
        (
            "impl Out { fn len(&self) -> i32 { -i32::from(self.len) } }",
            "Out::len",
        ),
    ];
    for (text, name) in unfaithful {
        assert_unfaithful(text, name);
    }
}

#[test]
pub fn the_case_of_an_event_is_the_one_it_holds() {
    assert_unfaithful(
        "impl Event { fn case(self) -> EventCase { EventCase::Idle } }",
        "Event::case",
    );
}

/// The core's `widen` with the body `body`.
fn widen(body: &str) -> String {
    format!("/// Widens.\npub(crate) fn widen(x: Int) -> i64 {{ {body} }}")
}

const WIDEN: &str = "i64::try_from(u128::from(x)).unwrap_or(i64::MAX)";
const WIDE_LEN: &str = "impl Out { fn len(&self) -> i64 { widen(self.len) } }";

#[test]
pub fn a_getter_that_computes_in_i64_gives_the_field() {
    let wide = "impl Out { fn len(&self) -> i64 { i64::from(self.len) } }";
    assert_eq!(refused(wide), None);
    assert_eq!(refused(&format!("{WIDE_LEN} {}", widen(WIDEN))), None);
}

#[test]
pub fn only_the_one_function_known_widens_a_field() {
    let known = widen(WIDEN);
    let other = widen("i64::try_from(u128::from(x)).unwrap_or(0) + 1");
    for text in [
        WIDE_LEN.to_owned(),
        format!("{WIDE_LEN} {other}"),
        format!(
            "{} {known}",
            WIDE_LEN.replace("widen(self.len)", "widen(self.node)")
        ),
        format!("{} {known}", WIDE_LEN.replace("i64 {", "i32 {")),
    ] {
        assert_unfaithful(&text, "Out::len");
    }
    let types = format!("{TYPES} {WIDE_LEN}");
    for (a, b) in [(&known, &other), (&other, &known)] {
        let files = [("a.rs", types.as_str()), ("b.rs", a), ("c.rs", b)];
        assert!(CoreSource::parse(&files).is_err(), "{a} {b}");
    }
}

/// The conversion of a `Note` into an `Event` by `body`.
fn conversion(body: &str) -> String {
    format!("impl From<Note> for Event {{ fn from(n: Note) -> Self {{ {body} }} }}")
}

#[test]
pub fn a_conversion_keeps_the_variant_and_every_field() {
    let set = "Note(NoteCase::Set { x, y })";
    let idle = "Note(NoteCase::Idle) => Event(EventCase::Idle)";
    let kept = format!("match n {{ {set} => {{ Event(EventCase::Set {{ x, y }}) }} {idle} }}");
    assert_eq!(refused(&conversion(&kept)), None);
    let changed = [
        format!("match n {{ {set} => Event(EventCase::Set {{ x: y, y: x }}), {idle} }}"),
        format!("match n {{ {set} => Event(EventCase::Set {{ x, y: 0 }}), {idle} }}"),
        format!("match n {{ {set} => Event(EventCase::Idle), {idle} }}"),
        format!("match n {{ {set} if x > 0 => Event(EventCase::Set {{ x, y }}), {idle} }}"),
        format!("match n {{ {set} => Event(EventCase::Set {{ x, ..z }}), {idle} }}"),
        format!("match n {{ {set} => make(n), {idle} }}"),
        format!("match n {{ {set} => Event(EventCase::Set {{ x, y }}), _ => z }}"),
        "match n { Note(NoteCase::Set { x, .. }) => Event(EventCase::Set { x }) }".to_owned(),
        "match n { Note(NoteCase::Set { x: y, y: x }) => Event(EventCase::Set { x, y }) }"
            .to_owned(),
        "match n { Note(z) => Event(z) }".to_owned(),
        format!("match n {{ {set} => twist(EventCase::Set {{ x, y }}), {idle} }}"),
        "match n { Note(Idle) => Event(Idle) }".to_owned(),
        "match n { Note(a, b) => Event(a, b) }".to_owned(),
        "match n { Note(A::B) => Event(1) }".to_owned(),
        "make(n)".to_owned(),
    ];
    for body in changed {
        assert_unfaithful(&conversion(&body), "Event::from");
    }
}
