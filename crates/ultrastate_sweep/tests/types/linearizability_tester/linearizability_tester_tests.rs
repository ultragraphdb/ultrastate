// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Recorded histories of a register held to its sequential specification.

use ultrastate_sweep::{ConsistencyTester, LinearizabilityTester, SequentialSpec};

/// A register of one value, initially 0.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Register(pub u8);

/// An operation on the register.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Op {
    Write(u8),
    Read,
}

/// What an operation returns.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Ret {
    Written,
    Read(u8),
}

impl SequentialSpec for Register {
    type Op = Op;
    type Ret = Ret;

    fn invoke(&mut self, op: &Op) -> Ret {
        match op {
            Op::Write(value) => {
                self.0 = *value;
                Ret::Written
            }
            Op::Read => Ret::Read(self.0),
        }
    }
}

/// A tester of an empty history.
pub fn tester() -> LinearizabilityTester<u8, Register> {
    LinearizabilityTester::default()
}

#[test]
fn an_empty_history_is_linearizable() {
    let tester = tester();
    assert!(tester.is_empty());
    assert_eq!(tester.len(), 0);
    assert!(tester.is_consistent());
    assert_eq!(tester.serialized_history(), Some(Vec::new()));
}

#[test]
fn a_read_after_a_write_returned_sees_the_write() {
    let mut tester = tester();
    assert!(tester.on_invret(0, Op::Write(1), Ret::Written).is_ok());
    assert!(tester.on_invret(1, Op::Read, Ret::Read(1)).is_ok());
    assert_eq!(tester.len(), 2);
    assert!(!tester.is_empty());
    let order = vec![(Op::Write(1), Ret::Written), (Op::Read, Ret::Read(1))];
    assert_eq!(tester.serialized_history(), Some(order));
}

#[test]
fn a_stale_read_is_not_linearizable() {
    let mut tester = tester();
    assert!(tester.on_invret(0, Op::Write(1), Ret::Written).is_ok());
    assert!(tester.on_invret(1, Op::Read, Ret::Read(0)).is_ok());
    assert!(!tester.is_consistent());
    assert_eq!(tester.serialized_history(), None);
}

#[test]
fn overlapping_calls_take_effect_in_either_order() {
    for (seen, first) in [(0, Op::Read), (1, Op::Write(1))] {
        let mut tester = tester();
        assert!(tester.on_invoke(0, Op::Write(1)).is_ok());
        assert!(tester.on_invoke(1, Op::Read).is_ok());
        assert!(tester.on_return(1, Ret::Read(seen)).is_ok());
        assert!(tester.on_return(0, Ret::Written).is_ok());
        let order = tester.serialized_history().unwrap();
        assert_eq!(order[0].0, first, "the read saw {seen}");
    }
}

#[test]
fn a_write_in_flight_may_have_taken_effect_or_not() {
    for seen in [0, 1] {
        let mut tester = tester();
        assert!(tester.on_invoke(0, Op::Write(1)).is_ok());
        assert!(tester.on_invret(1, Op::Read, Ret::Read(seen)).is_ok());
        assert!(tester.is_consistent(), "the read saw {seen}");
    }
    let mut tester = tester();
    assert!(tester.on_invoke(0, Op::Write(1)).is_ok());
    assert!(tester.on_invret(1, Op::Read, Ret::Read(2)).is_ok());
    assert!(!tester.is_consistent(), "no write of 2");
}

#[test]
fn a_write_in_flight_takes_its_specified_return_where_it_takes_effect() {
    let mut tester = tester();
    assert!(tester.on_invoke(0, Op::Write(1)).is_ok());
    assert!(tester.on_invret(1, Op::Read, Ret::Read(1)).is_ok());
    let order = vec![(Op::Write(1), Ret::Written), (Op::Read, Ret::Read(1))];
    assert_eq!(tester.serialized_history(), Some(order));
}

#[test]
fn a_write_in_flight_that_no_read_saw_is_left_out() {
    let mut tester = tester();
    assert!(tester.on_invret(1, Op::Read, Ret::Read(0)).is_ok());
    assert!(tester.on_invoke(0, Op::Write(1)).is_ok());
    assert_eq!(
        tester.serialized_history(),
        Some(vec![(Op::Read, Ret::Read(0))])
    );
}

#[test]
fn a_call_invoked_after_another_returned_comes_after_it() {
    // Read 1 returned before Write(1) was invoked: no order keeps real time.
    let mut tester = tester();
    assert!(tester.on_invret(1, Op::Read, Ret::Read(1)).is_ok());
    assert!(tester.on_invret(0, Op::Write(1), Ret::Written).is_ok());
    assert!(!tester.is_consistent());
}

#[test]
fn the_search_backtracks_from_an_order_that_fails_later() {
    // Both writes overlap the first read; only Write(2) then Write(1) explains the reads.
    let mut tester = tester();
    assert!(tester.on_invoke(0, Op::Write(1)).is_ok());
    assert!(tester.on_invoke(1, Op::Write(2)).is_ok());
    assert!(tester.on_return(0, Ret::Written).is_ok());
    assert!(tester.on_return(1, Ret::Written).is_ok());
    assert!(tester.on_invret(2, Op::Read, Ret::Read(1)).is_ok());
    let order = tester.serialized_history().unwrap();
    let writes: Vec<Op> = order.into_iter().map(|(op, _)| op).take(2).collect();
    assert_eq!(writes, vec![Op::Write(2), Op::Write(1)]);
}

#[test]
fn a_tester_starts_from_the_specification_given() {
    let mut tester = LinearizabilityTester::new(Register(7));
    assert!(tester.on_invret(0u8, Op::Read, Ret::Read(7)).is_ok());
    assert!(tester.is_consistent());
    let copy = tester.clone();
    assert_eq!(copy, tester);
    assert!(format!("{copy:?}").contains("Register(7)"));
}
