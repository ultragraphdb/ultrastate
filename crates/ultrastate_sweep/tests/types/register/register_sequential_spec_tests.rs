// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A register's operational semantics.

use ultrastate_sweep::{Register, RegisterOp, RegisterRet, SequentialSpec};

#[test]
fn models_expected_semantics() {
    let mut r = Register::new('A');
    assert_eq!(r.invoke(&RegisterOp::Read), RegisterRet::ReadOk('A'));
    assert_eq!(r.invoke(&RegisterOp::Write('B')), RegisterRet::WriteOk);
    assert_eq!(r.invoke(&RegisterOp::Read), RegisterRet::ReadOk('B'));
}

#[test]
fn accepts_valid_histories() {
    assert!(Register::new('A').is_valid_history(vec![]));
    assert!(Register::new('A').is_valid_history(vec![
        (RegisterOp::Read, RegisterRet::ReadOk('A')),
        (RegisterOp::Write('B'), RegisterRet::WriteOk),
        (RegisterOp::Read, RegisterRet::ReadOk('B')),
        (RegisterOp::Write('C'), RegisterRet::WriteOk),
        (RegisterOp::Read, RegisterRet::ReadOk('C')),
    ]));
}

#[test]
fn rejects_invalid_histories() {
    assert!(!Register::new('A').is_valid_history(vec![
        (RegisterOp::Read, RegisterRet::ReadOk('B')),
        (RegisterOp::Write('B'), RegisterRet::WriteOk),
    ]));
    assert!(!Register::new('A').is_valid_history(vec![
        (RegisterOp::Write('B'), RegisterRet::WriteOk),
        (RegisterOp::Read, RegisterRet::ReadOk('A')),
    ]));
}

#[test]
fn rejects_a_return_of_another_operation() {
    assert!(!Register::new('A').is_valid_step(&RegisterOp::Write('B'), &RegisterRet::ReadOk('B')));
    assert!(!Register::new('A').is_valid_step(&RegisterOp::Read, &RegisterRet::WriteOk));
}

#[test]
fn holds_its_value() {
    let mut r = Register::new('A');
    assert_eq!(r.value(), &'A');
    assert!(r.is_valid_step(&RegisterOp::Write('B'), &RegisterRet::WriteOk));
    assert_eq!(r.value(), &'B');
    assert_eq!(Register::<char>::default(), Register::new('\0'));
}
