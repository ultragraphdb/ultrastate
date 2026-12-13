// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{EnumType, TlaType};

use crate::typing_model::type_of;

#[test]
fn a_string_written_twice_counts_once() {
    let dup = type_of("Dup");
    assert_eq!(
        dup,
        TlaType::Enum(EnumType::new(
            Some("Dup"),
            vec!["a".to_owned(), "b".to_owned()]
        ))
    );
    assert_eq!(dup.cardinality(), Some(2));
}

#[test]
fn a_boolean_written_twice_counts_once() {
    assert_eq!(type_of("Bools"), TlaType::Bool(vec![false, true]));
}
