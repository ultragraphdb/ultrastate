// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A vector's operational semantics as a stack.

use ultrastate_sweep::{SequentialSpec, VecOp, VecRet};

#[test]
fn models_expected_semantics() {
    let mut v = vec!['A'];
    assert_eq!(v.invoke(&VecOp::Len), VecRet::LenOk(1));
    assert_eq!(v.invoke(&VecOp::Push('B')), VecRet::PushOk);
    assert_eq!(v.invoke(&VecOp::Len), VecRet::LenOk(2));
    assert_eq!(v.invoke(&VecOp::Pop), VecRet::PopOk(Some('B')));
    assert_eq!(v.invoke(&VecOp::Len), VecRet::LenOk(1));
    assert_eq!(v.invoke(&VecOp::Pop), VecRet::PopOk(Some('A')));
    assert_eq!(v.invoke(&VecOp::Len), VecRet::LenOk(0));
    assert_eq!(v.invoke(&VecOp::Pop), VecRet::PopOk(None));
    assert_eq!(v.invoke(&VecOp::Len), VecRet::LenOk(0));
}

#[test]
fn accepts_valid_histories() {
    assert!(Vec::<isize>::new().is_valid_history(vec![]));
    assert!(Vec::new().is_valid_history(vec![
        (VecOp::Push(10), VecRet::PushOk),
        (VecOp::Push(20), VecRet::PushOk),
        (VecOp::Len, VecRet::LenOk(2)),
        (VecOp::Pop, VecRet::PopOk(Some(20))),
        (VecOp::Len, VecRet::LenOk(1)),
        (VecOp::Pop, VecRet::PopOk(Some(10))),
        (VecOp::Len, VecRet::LenOk(0)),
        (VecOp::Pop, VecRet::PopOk(None)),
    ]));
}

#[test]
fn rejects_invalid_histories() {
    assert!(!Vec::new().is_valid_history(vec![
        (VecOp::Push(10), VecRet::PushOk),
        (VecOp::Push(20), VecRet::PushOk),
        (VecOp::Len, VecRet::LenOk(1)),
        (VecOp::Push(30), VecRet::PushOk),
    ]));
    assert!(!Vec::new().is_valid_history(vec![
        (VecOp::Push(10), VecRet::PushOk),
        (VecOp::Push(20), VecRet::PushOk),
        (VecOp::Pop, VecRet::PopOk(Some(10))),
    ]));
}

#[test]
fn rejects_a_return_of_another_operation() {
    for (op, ret) in [
        (VecOp::Push(1), VecRet::PopOk(None)),
        (VecOp::Push(1), VecRet::LenOk(0)),
        (VecOp::Pop, VecRet::PushOk),
        (VecOp::Pop, VecRet::LenOk(0)),
        (VecOp::Len, VecRet::PushOk),
        (VecOp::Len, VecRet::PopOk(None)),
    ] {
        assert!(!Vec::new().is_valid_step(&op, &ret), "{op:?} {ret:?}");
    }
}
