// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The index of `Message` generated from the fixture `RichCluster.tla`, whose messages carry
//! Booleans, a set, functions, sets of strings, integers of one value and of a domain with gaps,
//! a record with a sentinel, and sequences of integers and of records: a driver compiled
//! against the generated crate, with debug assertions, decodes every position, and each value
//! indexes to its position and is one its checked constructor builds. The same for
//! `DenseNode.tla`, whose values nest and whose sequences share structs, and for
//! `DenseEdge.tla`, whose names are the index's own.
#![cfg(test)]

#[expect(
    dead_code,
    reason = "the round trip drives a crate and compares no successors"
)]
#[path = "../../utils_tests/cluster_driver.rs"]
mod cluster_driver;

#[expect(
    dead_code,
    reason = "the index is checked for the parts it holds, not for parts it lacks"
)]
#[path = "../../utils_tests/code_text.rs"]
mod code_text;

use cluster_driver::{drive, drive_planted};
use code_text::assert_code_contains;

/// The driver: every position below `COUNT` decodes to a distinct value of `Message`, which
/// indexes back to it and which the checked constructor of its tag builds from its fields;
/// `COUNT` decodes to nothing. It prints the number of values.
const DRIVER: &str = r#"
use std::collections::HashSet;
use rich::{Message, MessageCase};

fn main() {
    let mut seen = HashSet::new();
    for i in 0..Message::COUNT {
        let m = Message::from_index(i).expect("a value at each position below COUNT");
        assert_eq!(m.index(), Some(i), "{m:?}");
        let rebuilt = match m.case() {
            MessageCase::Ask { to, ok, q, s, one, yes, k } => {
                Message::ask(i32::from(to), ok, q, s, i32::from(one), yes, k)
            }
            MessageCase::Tell { to, f, c, g } => Message::tell(i32::from(to), f, c, g),
            MessageCase::Log { to, l, e, n } => Message::log(i32::from(to), l, e, i32::from(n)),
        };
        assert_eq!(rebuilt, Some(m), "{m:?}");
        assert!(seen.insert(m), "{m:?}");
    }
    assert_eq!(Message::from_index(Message::COUNT), None);
    println!("{}", seen.len());
}
"#;

/// The parts of the index that number the fields of `Ask` and `Log`: a Boolean, a set, a
/// record with a sentinel, sequences and a domain with gaps, each by its dense index in the
/// method of its variant, which `index` calls.
const PARTS: [&str; 16] = [
    "Message(MessageCase::Ask { .. }) => self.index_ask(),",
    "fn index_ask(self) -> Option<i32> {",
    "+ yes.then_some(0)?",
    "+ i32::from(ok) * 16",
    "+ set_index(q, &[0, 1])? * 4",
    "+ (if s.b() == -1 && s.w() == -1 {",
    "ok: r / 16 % 2 == 1,",
    "q: set_at(r, 4, &[0, 1]),",
    "Slot { b: -1, w: -1 }",
    "+ int_index(i32::from(n), &[1, 3])?,",
    "n: int_at(r, 1, &[1, 3]),",
    "0 => IntSeq2::try_from_items([])?,",
    "let found = Self::at_index(i);",
    "0..=63 => Self::at_ask(i),",
    "64..=207 => Self::at_tell(i - 64),",
    "fn at_log(r: usize) -> Option<Self> {",
];

#[test]
fn every_position_of_a_message_of_every_field_type_round_trips() {
    for flags in [&[][..], &["--multiple_out_files"][..]] {
        let (out, rich) = drive("RichCluster.cfg", "rich", DRIVER, flags);
        // 2 * 2 * 4 * 4 Ask, 2 * 9 * 2 * 4 Tell, 2 * 13 * 7 * 2 Log: as many as `tla-rs`
        // counts.
        assert_eq!(out.trim(), "572", "{flags:?}");
        if flags.is_empty() {
            let lib = std::fs::read_to_string(rich.join("src/lib.rs")).unwrap();
            for part in PARTS {
                assert_code_contains(&lib, part);
            }
        }
    }
}

/// The driver of `DenseNode.tla`: each position decodes to a distinct value that indexes back
/// and that its constructor builds; a constructor admits a sequence exactly when its items lie
/// in the field's own set; and no value planted outside its type has an index.
const DENSE: &str = r#"
use std::collections::HashSet;
use dense::{IntSeq1, IntSeq1Seq1, IntSeq2, Message, MessageCase, Node, SetSeq1};

fn rebuilt(m: Message) -> Option<Message> {
    match m.case() {
        MessageCase::Range { to, n, h } => Message::range(i32::from(to), n, h),
        MessageCase::Gaps { to, s, g } => Message::gaps(i32::from(to), s, i32::from(g)),
        MessageCase::Off { to, off, q } => Message::off(i32::from(to), off, q),
        MessageCase::Pairs { to, p, v, b } => Message::pairs(i32::from(to), p, v, b),
        MessageCase::Logs { to, a, b } => Message::logs(i32::from(to), a, b),
        MessageCase::Ones { to, l, m } => Message::ones(i32::from(to), l, m),
        MessageCase::Sets { to, s, t } => Message::sets(i32::from(to), s, t),
        MessageCase::Nest { to, r, f } => Message::nest(i32::from(to), r, f),
    }
}

fn within<T>(items: impl IntoIterator<Item = T>, set: impl Fn(&T) -> bool) -> bool {
    items.into_iter().all(|x| set(&x))
}

fn main() {
    let mut seen = HashSet::new();
    for i in 0..Message::COUNT {
        let m = Message::from_index(i).expect("a value at each position below COUNT");
        assert_eq!(m.index(), Some(i), "{m:?}");
        assert_eq!(rebuilt(m), Some(m));
        assert!(seen.insert(m), "{m:?}");
    }
    assert_eq!(Message::from_index(Message::COUNT), None);

    let none = IntSeq2::try_from_items([]).unwrap();
    let mut pairs = vec![none];
    for x in -3..=8 {
        pairs.extend(IntSeq2::try_from_items([x]));
        pairs.extend((-3..=8).filter_map(|y| IntSeq2::try_from_items([x, y])));
    }
    // IntSeq2 holds the sequences over Bit and over Val.
    assert_eq!(pairs.len(), 1 + 3 + 9);
    for q in pairs {
        let bits = within(q.iter(), |x| (0..=1).contains(x));
        assert_eq!(Message::logs(0, q, none).is_some(), bits, "{q:?}");
        assert!(Message::logs(0, none, q).is_some(), "{q:?}");
        assert_eq!(Node::try_new(0, q, 0, 0, 0).is_some(), bits, "{q:?}");
        let empty = IntSeq1Seq1::try_from_items([]).unwrap();
        assert_eq!(Message::nest(0, empty, [none, q]).is_some(), bits, "{q:?}");
    }
    let no = IntSeq1::try_from_items([]).unwrap();
    let ones: Vec<IntSeq1> = (-3..=8).filter_map(|x| IntSeq1::try_from_items([x])).collect();
    // IntSeq1 holds the sequences over High, {5} and Bit.
    assert_eq!(ones.len(), 5);
    for q in ones {
        let has = |set: &[i32]| within(q.iter(), |x| set.contains(x));
        assert_eq!(Message::ones(0, q, no).is_some(), has(&[5, 6, 7]), "{q:?}");
        assert_eq!(Message::ones(0, no, q).is_some(), has(&[5]), "{q:?}");
        assert_eq!(IntSeq1Seq1::try_from_items([q]).is_some(), has(&[0, 1]), "{q:?}");
    }
    let empty = SetSeq1::try_from_items([]).unwrap();
    for x in 0..=u8::MAX {
        // SetSeq1 holds the sets over Bit and over Gap.
        let q = SetSeq1::try_from_items([x]);
        assert_eq!(q.is_some(), x & !0b10_0111 == 0, "{x}");
        if let Some(q) = q {
            assert_eq!(Message::sets(0, q, empty).is_some(), x & !0b11 == 0, "{x}");
            assert_eq!(Message::sets(0, empty, q).is_some(), x & !0b10_0100 == 0, "{x}");
        }
    }
    for (k, m) in dense::planted::outside().into_iter().enumerate() {
        assert_eq!(m.index(), None, "{k}: {m:?}");
    }
    println!("{}", seen.len());
}
"#;

/// A module of `dense` that builds values outside `Message`, one field of each outside its set.
const OUTSIDE: &str = r#"
/// Values outside their types.
pub mod planted {
    use super::*;

    /// Each a message with one field outside its set.
    #[must_use]
    pub fn outside() -> [Message; 11] {
        let (none, two) = (IntSeq2 { len: 0, items: [0, 0] }, IntSeq2 { len: 1, items: [2, 0] });
        let (no, six) = (IntSeq1 { len: 0, items: [0] }, IntSeq1 { len: 1, items: [6] });
        let (empty, set) = (SetSeq1 { len: 0, items: [0] }, SetSeq1 { len: 1, items: [4] });
        let off = |off, len, item| {
            Message(MessageCase::Off { to: 0, off, q: BoolSeq1 { len, items: [item] } })
        };
        [
            Message(MessageCase::Range { to: 0, n: [9, 0], h: [5, 5] }),
            Message(MessageCase::Range { to: 0, n: [0, -3], h: [5, 5] }),
            Message(MessageCase::Range { to: 0, n: [0, 0], h: [5, 4] }),
            Message(MessageCase::Range { to: 2, n: [0, 0], h: [5, 5] }),
            Message(MessageCase::Gaps { to: 0, s: 1, g: 2 }),
            Message(MessageCase::Gaps { to: 0, s: 0, g: 3 }),
            off(false, 1, true),
            off(true, 0, false),
            Message(MessageCase::Logs { to: 0, a: two, b: none }),
            Message(MessageCase::Ones { to: 0, l: no, m: six }),
            Message(MessageCase::Sets { to: 0, s: set, t: empty }),
        ]
    }
}
"#;

#[test]
fn nested_values_and_shared_sequences_index_back_and_each_holder_checks_its_own_set() {
    let (out, dense) = drive_planted("DenseCluster.cfg", "dense", OUTSIDE, DENSE, &[]);
    // 288 Range, 16 Gaps, 4 Off, 72 Pairs, 182 Logs, 16 Ones, 50 Sets, 392 Nest: as many as
    // `tla-rs` counts.
    assert_eq!(out.trim(), "1020");
    // `a` is over a part of the struct's items, and `b` over all of them, which needs no check.
    let lib = std::fs::read_to_string(dense.join("src/lib.rs")).unwrap();
    assert_code_contains(
        &lib,
        "pub fn logs(to: i32, a: IntSeq2, b: IntSeq2) -> Option<Self> {
            let valid = (0..=1).contains(&to) && a.iter().all(|item0| (0..=1).contains(&item0));
            if !valid {",
    );
}

/// The driver of `DenseEdge.tla`: each position decodes to a distinct value that indexes back
/// and that its constructor builds, and an integer far below its field's range has no index.
const EDGE: &str = r#"
use std::collections::HashSet;
use edge::{IntSeq1, Message, MessageCase};

fn main() {
    let mut seen = HashSet::new();
    for i in 0..Message::COUNT {
        let m = Message::from_index(i).expect("a value at each position below COUNT");
        assert_eq!(m.index(), Some(i), "{m:?}");
        let rebuilt = match m.case() {
            MessageCase::A { to, s } => Message::a(to, s),
            MessageCase::IndexA { to } => Message::index_a(to),
            MessageCase::AtA { to } => Message::at_a(to),
            MessageCase::AtIndex { to } => Message::at_index(to),
            MessageCase::OfEvent { to } => Message::of_event(to),
            MessageCase::Index { to, q } => Message::index_value(to, q),
            MessageCase::LoHi { s } => Message::lo_hi(s),
            MessageCase::One { yes, none } => Message::one(yes, none),
            MessageCase::Names { int_index, set_index, digit, int_at, set_at, narrow, valid, item0 } => {
                Message::names(int_index, set_index, digit, int_at, set_at, narrow, valid, item0)
            }
            MessageCase::Far { f } => Message::far(f),
        };
        assert_eq!(rebuilt, Some(m));
        assert!(seen.insert(m), "{m:?}");
    }
    let far = IntSeq1::try_from_items([-2_147_483_647]).unwrap();
    assert_eq!(Message::far(far), None);
    assert_eq!(edge::planted::far(far).index(), None);
    println!("{}", seen.len());
}
"#;

/// A module of `edge` that builds a message of any sequence.
const FAR: &str = r#"
/// Values outside their types.
pub mod planted {
    use super::*;

    /// The message `Far` of `f`, unchecked.
    #[must_use]
    pub fn far(f: IntSeq1) -> Message {
        Message(MessageCase::Far { f })
    }
}
"#;

#[test]
fn names_of_the_index_and_integers_at_the_ends_of_32_bits_compile_and_index_back() {
    let (out, edge) = drive_planted("DenseEdge.cfg", "edge", FAR, EDGE, &[]);
    // 8 A, 2 each of IndexA, AtA, AtIndex and OfEvent, 14 Index, 4 lo-hi, 1 One, 1024 Names,
    // 9 Far.
    assert_eq!(out.trim(), "1068");
    let lib = std::fs::read_to_string(edge.join("src/lib.rs")).unwrap();
    for part in [
        "pub fn index_a(to: i32) -> Option<Self> {",
        "fn index_a_value(self) -> Option<i32> {",
        "pub fn at_index(to: i32) -> Option<Self> {",
        "let found = Self::at_index_value(i);",
        "fn at_one() -> Option<Self> {",
        "pub(crate) fn of_event_value(x: Event) -> Self {",
        "valid: valid_value,",
        "item0: item0_value,",
    ] {
        assert_code_contains(&lib, part);
    }
}
