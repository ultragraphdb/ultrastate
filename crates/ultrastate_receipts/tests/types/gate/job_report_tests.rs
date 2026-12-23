// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;

use ultrastate_receipts::{JobEnd, JobReport};

#[test]
fn only_the_status_0_is_a_success() {
    let report = |end| JobReport::new(end, b"out".to_vec(), Duration::from_secs(1), 7);
    let good = report(JobEnd::Finished(Some(0)));
    assert!(good.succeeded());
    assert_eq!((good.output(), good.peak_mb()), (&b"out"[..], 7));
    assert_eq!(good.time(), Duration::from_secs(1));
    for end in [
        JobEnd::Finished(Some(1)),
        JobEnd::Finished(None),
        JobEnd::MemoryCap,
        JobEnd::TimeCap,
    ] {
        assert!(!report(end).succeeded());
        assert_eq!(report(end).end(), end);
    }
}
