// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{Location, StepArm};

#[test]
fn an_arm_keeps_its_tag_place_reads_and_operators() {
    let location = Location::new("SynodPriest", 126, 8);
    let arm = StepArm::new(
        "StartPolling",
        location.clone(),
        vec!["status".to_owned()],
        vec!["Senders".to_owned()],
    );
    assert_eq!(arm.tag(), "StartPolling");
    assert_eq!(arm.location(), &location);
    assert_eq!(arm.reads(), ["status"]);
    assert_eq!(arm.operators(), ["Senders"]);
}
