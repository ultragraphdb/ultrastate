// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

use ultrastate_tla::{Value, ValueKey};

use crate::utils_tests::synod_values::{ints, synod_oracle};

#[test]
fn a_key_hashes_as_its_fingerprint() {
    let hasher: BuildHasherDefault<DefaultHasher> = BuildHasherDefault::default();
    let key = ValueKey::new(ints(&[0, 1])).unwrap();
    let range = ValueKey::new(synod_oracle().apply("Ballot", &[]).unwrap()).unwrap();
    assert_eq!(hasher.hash_one(&key), hasher.hash_one(&range));
    let mut expected = DefaultHasher::new();
    std::hash::Hasher::write_u64(&mut expected, key.fingerprint());
    assert_eq!(hasher.hash_one(&key), std::hash::Hasher::finish(&expected));
    assert_ne!(
        hasher.hash_one(&key),
        hasher.hash_one(ValueKey::new(Value::Int(0)).unwrap())
    );
}
