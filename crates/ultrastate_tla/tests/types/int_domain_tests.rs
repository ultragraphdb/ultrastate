// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{IntDomain, IntSet};

#[test]
fn an_int_domain_sorts_and_deduplicates() {
    let domain = IntDomain::new(Some("D"), vec![2, -1, 2, 0], None);
    assert_eq!(*domain.values(), IntSet::from(vec![-1, 0, 2]));
    assert_eq!(
        (domain.name(), domain.lower(), domain.upper()),
        (Some("D"), Some(-1), Some(2))
    );
    let empty = IntDomain::new(None, vec![], None);
    assert_eq!((empty.lower(), empty.upper()), (None, None));
}
