// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::Violation;

#[test]
fn each_violation_says_what_broke() {
    let cases = [
        (
            Violation::Evaluation("no witness".to_owned()),
            "the evaluation fails: no witness",
        ),
        (
            Violation::NotAStepResult("1".to_owned()),
            "the value 1 is not [node |-> s2, out |-> m]",
        ),
        (
            Violation::NodeOutside("its field decree is 2".to_owned()),
            "the next node leaves Node: its field decree is 2",
        ),
        (
            Violation::TooManyMessages {
                sent: 2,
                capacity: 1,
            },
            "2 messages sent; the outbox holds 1",
        ),
        (
            Violation::MessageOutside {
                position: 1,
                message: "[b |-> -1]".to_owned(),
            },
            "message 1, [b |-> -1], is not in Message",
        ),
    ];
    for (violation, text) in cases {
        assert_eq!(violation.to_string(), text);
    }
}
