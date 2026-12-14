// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The unions of the Synod: a struct over the enum of its variants, built only by the checked
//! constructor of each tag, as generated and as the committed crate `paxos_single` holds them.

use std::sync::OnceLock;

use paxos_single::{
    Event, EventCase, LocalEvent, Message, MessageCase, Node, NodeOut, init_node, step,
};
use ultrastate_codegen::{GenError, GeneratedCrate, Generator, PanicCheck, TypeItem};

use crate::utils_tests::{committed_crate, scratch, synod_model};

fn generated() -> &'static GeneratedCrate {
    static CRATE: OnceLock<GeneratedCrate> = OnceLock::new();
    CRATE.get_or_init(|| Generator::new(synod_model(), true).generate().unwrap())
}

/// The generated item of the type `name`.
fn item(name: &str) -> &'static TypeItem {
    generated()
        .types()
        .iter()
        .find(|t| t.name() == name)
        .unwrap_or_else(|| panic!("no type {name}"))
}

#[test]
fn a_union_is_a_struct_over_its_variants_with_a_checked_constructor_per_tag() {
    let message = item("Message");
    let def = message.def();
    for part in [
        "#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub struct Message(pub(crate) \
         MessageCase);",
        "    pub fn next_ballot(to: i32, b: i32) -> Option<Self> {\n        let valid = \
         (0..=2).contains(&to) && (0..=1).contains(&b);\n        if !valid {\n            return \
         None;\n        }\n        Some(Self(MessageCase::NextBallot { to: narrow(to), b: \
         narrow(b) }))\n    }",
        "    /// The variant `Success` of these field values; `None` when one lies outside its set.",
        "    pub fn case(self) -> MessageCase {\n        self.0\n    }",
    ] {
        assert!(def.contains(part), "{part} in\n{def}");
    }
    assert_eq!(message.defined("case"), Some("MessageCase"));
    let (_, case) = message.impls().iter().find(|(s, _)| s == "case").unwrap();
    assert!(case.contains("pub enum MessageCase {"), "{case}");
    let (_, debug) = message.impls().iter().find(|(s, _)| s == "debug").unwrap();
    assert!(
        debug.contains("impl core::fmt::Debug for Message {"),
        "{debug}"
    );
    let event = item("Event").def();
    assert!(
        event.contains(
            "    pub fn start_polling(q: Set, d: i32) -> Option<Self> {\n        let valid = (q & \
             !7) == 0 && (0..=1).contains(&d);"
        ),
        "{event}"
    );
    assert!(
        event.contains(
            "    pub fn send_last_vote() -> Self {\n        Self(EventCase::SendLastVote)\n    }"
        ),
        "{event}"
    );
}

#[test]
fn a_constructor_refuses_a_variant_outside_the_type() {
    assert_eq!(Message::next_ballot(7, -1), None);
    assert_eq!(Message::success(100, 100), None);
    // Each field on its own: one inside its set does not admit the other outside.
    assert_eq!(Message::success(0, 2), None);
    assert_eq!(Message::success(3, 0), None);
    assert_eq!(Message::next_ballot(0, -1), None);
    assert_eq!(Message::last_vote(0, 0, 0, -2, 0), None);
    assert_eq!(Event::start_polling(0b1000_0000, 0), None);
    assert_eq!(Event::start_polling(0b110, 9), None);
    assert_eq!(LocalEvent::try_new_ballot(2), None);
    let sent = Message::begin_ballot(2, 1, 0).unwrap();
    assert_eq!(sent.case(), MessageCase::BeginBallot { to: 2, b: 1, d: 0 });
    assert_eq!(
        Event::from(sent).case(),
        EventCase::BeginBallot { to: 2, b: 1, d: 0 }
    );
    assert_eq!(format!("{sent:?}"), "BeginBallot { to: 2, b: 1, d: 0 }");
    assert_eq!(Event::forget().case(), EventCase::Forget);
}

#[test]
fn node_out_is_never_handed_a_message_outside_the_type() {
    let node = init_node(0);
    let outside = Message::success(100, 100).and_then(|m| NodeOut::try_new(node, Some(m)));
    assert_eq!(outside, None);
    let inside = Message::success(1, 1).and_then(|m| NodeOut::try_new(node, Some(m)));
    assert_eq!(inside.map(|r| r.out()), Some(Message::success(1, 1)));
}

/// Every event the constructors build from fields in -2..=3, a range wider than every domain.
fn built_events() -> Vec<Event> {
    let mut all = Vec::new();
    for x in -2..=3 {
        all.extend(Event::try_new_ballot(x));
        all.extend(Event::send_next_ballot(x));
        all.extend(Event::start_polling(u8::try_from(x + 2).unwrap(), x));
        for y in -2..=3 {
            all.extend(Event::next_ballot(x, y));
            all.extend(Event::success(x, y));
            all.extend(Event::last_vote(x, y, 0, y, x));
        }
    }
    all
}

#[test]
fn step_is_handed_only_events_inside_the_type_and_keeps_the_node_inside_it() {
    assert_eq!(Event::next_ballot(0, 100), None);
    let events = built_events();
    assert!(events.len() > 20, "{}", events.len());
    for event in events {
        let n = step(init_node(0), event).node();
        let again = Node::try_new(
            n.me(),
            n.outcome(),
            n.last_tried(),
            n.prev_bal(),
            n.prev_dec(),
            n.next_bal(),
            n.status(),
            n.prev_votes(),
            n.quorum(),
            n.voters(),
            n.decree(),
        );
        assert_eq!(again, Some(n), "{event:?}");
    }
}

#[test]
fn a_union_cannot_be_built_outside_its_crate() {
    let check = PanicCheck::new(&scratch("union_outside"));
    let lib = committed_crate().join("src/lib.rs");
    let probe = "#![no_std]\nuse paxos_single::{Message, MessageCase};\npub fn probe() -> Message \
                 {\n    Message(MessageCase::Success { to: 100, d: 100 })\n}\n";
    let error = check.check(&lib, "paxos_single", probe).unwrap_err();
    assert!(
        matches!(&error, GenError::Io { message, .. }
            if message.starts_with("rustc does not compile it") && message.contains("private")),
        "{error}"
    );
    let built = "#![no_std]\nuse paxos_single::Message;\npub fn probe() -> Option<Message> {\n    \
                 Message::success(1, 1)\n}\n";
    PanicCheck::new(&scratch("union_inside"))
        .check(&lib, "paxos_single", built)
        .unwrap();
}
