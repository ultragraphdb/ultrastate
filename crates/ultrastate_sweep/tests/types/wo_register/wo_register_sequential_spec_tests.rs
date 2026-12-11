// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A write-once register's operational semantics.

use ultrastate_sweep::{SequentialSpec, WORegister, WORegisterOp, WORegisterRet};

#[test]
fn models_expected_semantics() {
    let mut r = WORegister::new(None);
    assert_eq!(r.invoke(&WORegisterOp::Write('A')), WORegisterRet::WriteOk);
    assert_eq!(
        r.invoke(&WORegisterOp::Read),
        WORegisterRet::ReadOk(Some('A'))
    );
    assert_eq!(
        r.invoke(&WORegisterOp::Write('B')),
        WORegisterRet::WriteFail
    );
    assert_eq!(
        r.invoke(&WORegisterOp::Read),
        WORegisterRet::ReadOk(Some('A'))
    );
}

#[test]
fn accepts_valid_histories() {
    let none_char: Option<char> = None;
    assert!(WORegister::new(none_char).is_valid_history(vec![]));
    assert!(WORegister::new(none_char).is_valid_history(vec![
        (WORegisterOp::Read, WORegisterRet::ReadOk(None)),
        (WORegisterOp::Write('A'), WORegisterRet::WriteOk),
        (WORegisterOp::Read, WORegisterRet::ReadOk(Some('A'))),
        (WORegisterOp::Write('B'), WORegisterRet::WriteFail),
        (WORegisterOp::Read, WORegisterRet::ReadOk(Some('A'))),
        (WORegisterOp::Write('C'), WORegisterRet::WriteFail),
        (WORegisterOp::Read, WORegisterRet::ReadOk(Some('A'))),
    ]));
}

#[test]
fn rejects_invalid_histories() {
    let none_char: Option<char> = None;
    assert!(!WORegister::new(Some('A')).is_valid_history(vec![
        (WORegisterOp::Read, WORegisterRet::ReadOk(Some('A'))),
        (WORegisterOp::Write('B'), WORegisterRet::WriteOk),
    ]));
    assert!(!WORegister::new(none_char).is_valid_history(vec![
        (WORegisterOp::Read, WORegisterRet::ReadOk(Some('A'))),
        (WORegisterOp::Write('A'), WORegisterRet::WriteOk),
    ]));
    assert!(!WORegister::new(none_char).is_valid_history(vec![
        (WORegisterOp::Read, WORegisterRet::ReadOk(None)),
        (WORegisterOp::Write('A'), WORegisterRet::WriteOk),
        (WORegisterOp::Write('B'), WORegisterRet::WriteOk),
    ]));
}

#[test]
fn rejects_a_return_of_another_operation() {
    let none: Option<char> = None;
    let write_a = WORegisterOp::Write('A');
    assert!(!WORegister::new(none).is_valid_step(&write_a, &WORegisterRet::WriteFail));
    assert!(!WORegister::new(none).is_valid_step(&write_a, &WORegisterRet::ReadOk(None)));
    assert!(!WORegister::new(none).is_valid_step(&WORegisterOp::Read, &WORegisterRet::WriteOk));
    assert!(!WORegister::new(none).is_valid_step(&WORegisterOp::Read, &WORegisterRet::WriteFail));
    assert!(!WORegister::new(Some('A')).is_valid_step(&write_a, &WORegisterRet::WriteFail));
}

#[test]
fn a_write_of_the_value_held_succeeds() {
    let mut r = WORegister::new(Some('A'));
    assert_eq!(r.invoke(&WORegisterOp::Write('A')), WORegisterRet::WriteOk);
    assert!(r.is_valid_step(&WORegisterOp::Write('A'), &WORegisterRet::WriteOk));
    assert_eq!(r.value(), Some(&'A'));
    assert_eq!(WORegister::<char>::default().value(), None);
}
