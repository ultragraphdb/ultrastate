// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The index of `Message` generated from the fixture `RichCluster.tla`, whose messages carry
//! Booleans, a set, functions, sets of strings, integers of one value and of a domain with gaps,
//! a record with a sentinel, and sequences of integers and of records: a driver compiled
//! against the generated crate, with debug assertions, decodes every position, and each value
//! indexes to its position and is one its checked constructor builds.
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

use cluster_driver::drive;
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
