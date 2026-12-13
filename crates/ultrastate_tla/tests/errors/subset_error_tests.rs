// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{Location, Refusal, SubsetError};

#[test]
fn an_error_with_a_location_names_it_first() {
    let error = SubsetError::new(Refusal::Enabled, Some(Location::new("Priest", 3, 7)));
    assert_eq!(error.refusal(), &Refusal::Enabled);
    assert_eq!(error.location(), Some(&Location::new("Priest", 3, 7)));
    assert_eq!(error.to_string(), "Priest.tla:3:7: ENABLED");
}

#[test]
fn an_error_without_a_location_is_the_refusal_alone() {
    let error = SubsetError::new(Refusal::MissingDefinition("Step".to_owned()), None);
    assert_eq!(error.location(), None);
    assert_eq!(error.to_string(), "TLA-core requires the definition Step");
}
