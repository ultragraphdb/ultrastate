// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer and simulator (the chooser of
// `longshore_common`), Apache-2.0; see NOTICE.

//! How a script answers a fault and a draw.

use crate::{Asked, Decision, Fault, Kind, Script};

impl Script {
    /// Whether `fault`, at `per_million` in a million, fires. Not asked
    /// when the rate is zero, or when the fault spends the budget and it
    /// is spent.
    pub(crate) fn chance(&mut self, fault: Fault, per_million: u32) -> bool {
        let spends = !self.free.contains(&fault);
        if per_million == 0 || (spends && self.faults == 0) {
            return false;
        }
        let fires = self.take(Asked::Fault(fault), 2) == 1;
        if fires && spends {
            self.faults -= 1;
        }
        fires
    }

    /// One of `0..n`, for a draw of `kind`. `n` must not be zero.
    pub(crate) fn below(&mut self, kind: Kind, n: u64) -> u64 {
        if self.usual & kind.bit() != 0 {
            return kind.usual(n);
        }
        let count = kind.answers(n);
        if count <= 1 || (kind == Kind::Pick && self.orders == Some(0)) {
            return 0;
        }
        let i = self.take(Asked::Draw(kind), count);
        if kind == Kind::Pick && i != 0 {
            if let Some(left) = self.orders.as_mut() {
                *left -= 1;
            }
        }
        kind.value(n, i)
    }

    /// The answer to the decision `asked` with `count` answers: from the
    /// list; past its end from the branch, from the seed, or 0. An answer
    /// out of range is answered 0, and the first such place is kept.
    fn take(&mut self, asked: Asked, count: u16) -> u16 {
        if self.next.is_some() {
            return 0;
        }
        let decision = Decision::new(asked, count, self.faults, self.orders);
        let answer = match self.answers.get(self.at) {
            Some(&answer) => answer,
            None => match (self.branch, self.beyond.as_mut()) {
                (Some(branch), _) => {
                    let answer = branch(decision, self);
                    self.answers.push(answer);
                    answer
                }
                (None, Some(rng)) => {
                    self.past += 1;
                    return rng.below(u64::from(count)) as u16;
                }
                (None, None) => {
                    self.next = Some(decision);
                    return 0;
                }
            },
        };
        self.at += 1;
        self.asked.push(decision);
        if answer < count {
            return answer;
        }
        if self.departed.is_none() {
            self.departed = Some(self.at - 1);
        }
        0
    }
}
