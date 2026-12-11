// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of a `Label` written out.

use crate::utils_tests::charts::every::GRAPH;
use ultrastate_statechart::Tran;

#[test]
fn the_label_of_a_row_that_is_not_there_is_a_question_mark() {
    assert_eq!(GRAPH.label(Tran::at(u16::MAX)).to_string(), "?");
}
