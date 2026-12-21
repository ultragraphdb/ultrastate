// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;

use ultrastate_receipts::Caps;

#[test]
fn the_caps_as_given_and_by_default() {
    let caps = Caps::new(64, Duration::from_secs(2));
    assert_eq!(
        (caps.memory_mb(), caps.time()),
        (64, Duration::from_secs(2))
    );
    let default = Caps::default();
    assert_eq!(default, Caps::new(4096, Duration::from_secs(300)));
}
