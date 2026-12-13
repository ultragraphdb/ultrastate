// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::refusal_lines;

#[test]
fn a_duplicate_tag_is_refused() {
    assert_eq!(
        refusal_lines("DuplicateTag"),
        [("two record sets carry the tag \"Inc\"".to_owned(), 6)]
    );
}

#[test]
fn a_duplicate_of_a_tag_in_a_referenced_definition_is_refused() {
    assert_eq!(
        refusal_lines("DuplicateTagReferenced"),
        [("two record sets carry the tag \"Reset\"".to_owned(), 6)]
    );
}
