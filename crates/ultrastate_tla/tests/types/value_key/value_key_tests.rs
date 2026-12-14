// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{OracleError, Value, ValueKey};

use crate::utils_tests::synod_values::{ints, same, synod_oracle};

#[test]
fn a_key_keeps_its_value_and_fingerprint() {
    let value = ints(&[0, 1]);
    let key = ValueKey::new(value.clone()).unwrap();
    assert!(same(key.value(), &value));
    let range = synod_oracle().apply("Ballot", &[]).unwrap();
    assert_eq!(
        ValueKey::new(range).unwrap().fingerprint(),
        key.fingerprint()
    );
}

#[test]
fn a_value_tla_rs_cannot_fingerprint_has_no_key() {
    let mixed = synod_oracle()
        .set(vec![Value::Int(1), Value::str("a")])
        .unwrap();
    assert!(matches!(ValueKey::new(mixed), Err(OracleError::Value(_))));
}
