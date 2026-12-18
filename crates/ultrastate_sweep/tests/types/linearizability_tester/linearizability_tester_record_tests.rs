// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A history whose threads invoke twice without a return, or return without an invocation,
//! becomes invalid.

use super::linearizability_tester_tests::{tester, Op, Ret};
use ultrastate_sweep::ConsistencyTester;

#[test]
fn two_calls_in_flight_on_one_thread_make_the_history_invalid() {
    let mut tester = tester();
    assert!(tester.on_invoke(0, Op::Write(1)).is_ok());
    let error = tester.on_invoke(0, Op::Read).unwrap_err();
    assert_eq!(
        error,
        "the thread 0 invoked Read while Write(1) was in flight"
    );
    assert!(!tester.is_consistent());
    assert_eq!(tester.serialized_history(), None);
    let refused = tester.on_return(0, Ret::Written).unwrap_err();
    assert_eq!(refused, "the history became invalid before");
    assert!(tester.on_invoke(1, Op::Read).is_err());
}

#[test]
fn a_return_without_an_invocation_makes_the_history_invalid() {
    let mut tester = tester();
    let error = tester.on_return(3, Ret::Read(0)).unwrap_err();
    assert_eq!(error, "the thread 3 returned Read(0) without an invocation");
    assert!(!tester.is_consistent());
    assert!(tester.on_invoke(3, Op::Read).is_err());
}

#[test]
fn a_thread_may_invoke_again_once_its_call_returned() {
    let mut tester = tester();
    assert!(tester.on_invret(0, Op::Write(4), Ret::Written).is_ok());
    assert!(tester.on_invret(0, Op::Read, Ret::Read(4)).is_ok());
    assert!(tester.is_consistent());
    assert_eq!(tester.len(), 2);
}
