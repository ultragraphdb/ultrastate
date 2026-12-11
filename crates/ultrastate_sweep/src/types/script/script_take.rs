// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (the chooser of `longshore_common`),
// Apache-2.0.

//! How a script answers a fault and a draw.

use crate::{Asked, Decision, Fault, Kind, Script};

impl Script {
    /// Whether `fault`, at `per_million` in a million, fires. Not asked
    /// when the rate is zero or the fault budget is spent.
    pub(crate) fn chance(&mut self, fault: Fault, per_million: u32) -> bool {
        if per_million == 0 || self.faults == 0 {
            return false;
        }
        let fires = self.take(Asked::Fault(fault), 2) == 1;
        if fires {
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
    /// list, or past its end 0.
    fn take(&mut self, asked: Asked, count: u16) -> u16 {
        if self.next.is_some() {
            return 0;
        }
        let decision = Decision::new(asked, count, self.faults, self.orders);
        let Some(&answer) = self.answers.get(self.at) else {
            if !self.branching {
                self.next = Some(decision);
                return 0;
            }
            self.answers.push(0);
            self.at += 1;
            self.asked.push(decision);
            return 0;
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
