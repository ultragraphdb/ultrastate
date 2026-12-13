// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::Refusal;

use crate::typing_model::{refusal, unsupported};

#[test]
fn mixed_unions_are_refused() {
    assert_eq!(
        unsupported("Mixed"),
        "Mixed, which mixes tagged records with other values"
    );
    assert_eq!(
        unsupported("RecordBeside"),
        "RecordBeside, a record set beside other values"
    );
    assert_eq!(
        unsupported("ThreeParts"),
        "ThreeParts, a record set beside other values"
    );
    assert_eq!(
        unsupported("BadTag"),
        "a tag field that is not a set of strings"
    );
}

#[test]
fn two_record_sets_with_one_tag_are_refused() {
    assert_eq!(
        refusal("Dups"),
        (Refusal::DuplicateTag("A".to_owned()), Some(45))
    );
}

#[test]
fn an_unbounded_domain_inside_a_field_is_refused_by_the_field() {
    let field = Refusal::UnboundedField {
        field: "f".to_owned(),
        domain: "Nat".to_owned(),
    };
    assert_eq!(refusal("SubNat"), (field, Some(44)));
}
