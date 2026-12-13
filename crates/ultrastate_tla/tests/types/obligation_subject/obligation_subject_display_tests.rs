// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::ObligationSubject;

#[test]
fn a_subject_names_the_arm_or_the_operator_and_its_arm() {
    assert_eq!(
        ObligationSubject::Arm("Forget".to_owned()).to_string(),
        "the arm Forget"
    );
    let operator = ObligationSubject::Operator {
        operator: "MaxVoteDec".to_owned(),
        arm: "StartPolling".to_owned(),
    };
    assert_eq!(
        operator.to_string(),
        "the operator MaxVoteDec, called by the arm StartPolling"
    );
}
