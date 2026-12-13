// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::OperatorReport;

#[test]
fn an_operator_report_keeps_its_counts() {
    let report = OperatorReport::new("Senders", vec!["prevVotes".to_owned()], 1_000, 8);
    assert_eq!(report.operator(), "Senders");
    assert_eq!(report.fields(), ["prevVotes"]);
    assert_eq!((report.evaluations(), report.results()), (1_000, 8));
}
