// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A history recorded by both testers: its size, and its invalidity once
//! invalid.

use ultrastate_sweep::{
    ConsistencyTester, LinearizabilityTester, Register, RegisterOp, RegisterRet,
    SequentialConsistencyTester,
};

#[test]
fn a_history_counts_its_operations() {
    let mut tester = LinearizabilityTester::<u8, Register<char>>::default();
    assert!(tester.is_empty());
    let _tester = tester
        .on_invret(0, RegisterOp::Write('B'), RegisterRet::WriteOk)
        .unwrap()
        .on_invoke(1, RegisterOp::Read)
        .unwrap();
    assert_eq!(tester.len(), 2);
    assert!(!tester.is_empty());

    let mut sequential = SequentialConsistencyTester::<u8, Register<char>>::default();
    assert!(sequential.is_empty());
    let _sequential = sequential.on_invoke(1, RegisterOp::Read).unwrap();
    assert_eq!(sequential.len(), 1);
    assert!(!sequential.is_empty());
}

#[test]
fn an_invalid_history_stays_invalid() {
    let mut tester = LinearizabilityTester::<u8, Register<char>>::new(Register::new('A'));
    assert!(tester.on_return(0, RegisterRet::WriteOk).is_err());
    assert_eq!(
        tester.on_invoke(0, RegisterOp::Read).map(|_| ()),
        Err("Earlier history was invalid.".to_owned())
    );
    assert_eq!(
        tester.on_return(0, RegisterRet::WriteOk).map(|_| ()),
        Err("Earlier history was invalid.".to_owned())
    );
    assert!(!tester.is_consistent());
    assert_eq!(tester.serialized_history(), None);

    let mut sequential = SequentialConsistencyTester::<u8, Register<char>>::new(Register::new('A'));
    assert!(sequential.on_return(0, RegisterRet::WriteOk).is_err());
    assert_eq!(
        sequential.on_invoke(0, RegisterOp::Read).map(|_| ()),
        Err("Earlier history was invalid.".to_owned())
    );
    assert_eq!(
        sequential.on_return(0, RegisterRet::WriteOk).map(|_| ()),
        Err("Earlier history was invalid.".to_owned())
    );
    assert!(!sequential.is_consistent());
    assert_eq!(sequential.serialized_history(), None);
}
