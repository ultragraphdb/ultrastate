// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Helpers of the checks a declaration passes when it is compiled.

use crate::utils::names::same;
use crate::{Kind, Row, NO_ROW};

const WORDS: [&str; 8] = [
    "entry", "exit", "initial", "history", "shallow", "deep", "else", "pass",
];

/// Stop the build with a message made of `parts`.
#[expect(
    clippy::panic,
    reason = "a rule of the notation is broken: the panic is the compile error, in a const context"
)]
pub(crate) const fn fail(parts: [&str; 5]) -> ! {
    let mut text = [0u8; 200];
    let mut n = 0;
    let mut p = 0;
    while p < parts.len() {
        let bytes = parts[p].as_bytes();
        let mut i = 0;
        while i < bytes.len() && n < text.len() {
            text[n] = bytes[i];
            n += 1;
            i += 1;
        }
        p += 1;
    }
    let (head, _) = text.split_at(n);
    // A cut inside a character keeps what stands before it.
    let valid = match core::str::from_utf8(head) {
        Ok(_) => n,
        Err(e) => e.valid_up_to(),
    };
    let (head, _) = head.split_at(valid);
    match core::str::from_utf8(head) {
        Ok(message) => panic!("{}", message),
        Err(_) => panic!("statechart: a rule is broken"),
    }
}

/// Refuse a name that is one of the notation's words.
pub(crate) const fn not_a_word(name: &str, guard: bool) {
    let mut w = 0;
    while w < WORDS.len() {
        // `else` is the name of a choice's last branch.
        let own = guard && same(name, "else");
        if same(name, WORDS[w]) && !own {
            fail(["`", name, "` is one of the notation's words", "", ""]);
        }
        w += 1;
    }
}

/// Whether the state at row `below` is the state at row `above` or lies
/// under it.
pub(crate) const fn within(rows: &[Row], below: u16, above: u16) -> bool {
    let mut at = below;
    while at != NO_ROW {
        if at == above {
            return true;
        }
        at = rows[at as usize].up;
    }
    false
}

/// The order a state's own items stand in: entry, exit, initial, history,
/// then its transitions.
pub(crate) const fn rank(kind: Kind) -> u8 {
    match kind {
        Kind::State => 0,
        Kind::Entry => 1,
        Kind::Exit => 2,
        Kind::Initial => 3,
        Kind::History => 4,
        Kind::Transition | Kind::Choice | Kind::Branch => 5,
    }
}
