// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::ObligationSettings;

#[test]
fn the_default_settings_are_new_settings() {
    let (default, new) = (ObligationSettings::default(), ObligationSettings::new());
    assert_eq!(default, new);
    assert_eq!(default.budget(), 200_000_000);
}
