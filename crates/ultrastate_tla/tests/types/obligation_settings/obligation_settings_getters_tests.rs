// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::ObligationSettings;

#[test]
fn each_getter_reads_its_own_limit() {
    let settings = ObligationSettings::new(19)
        .with_abstraction_limit(23)
        .with_budget(29)
        .with_result_limit(31)
        .with_samples(37, 41)
        .with_threads(43);
    let read = [
        settings.capacity() as u64,
        settings.abstraction_limit(),
        settings.budget(),
        settings.result_limit() as u64,
        settings.samples(),
        settings.seed(),
        settings.threads() as u64,
    ];
    assert_eq!(read, [19, 23, 29, 31, 37, 41, 43]);
}
