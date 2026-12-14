// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{AdmittedPair, PairKind, Value};

#[test]
fn a_pair_names_its_arm_kind_node_and_event() {
    let (node, event) = (Value::Int(1), Value::str("Bump"));
    let pair = AdmittedPair::new("Bump", PairKind::Sampled, &node, &event);
    assert_eq!(pair.arm(), "Bump");
    assert_eq!(pair.kind(), PairKind::Sampled);
    assert_eq!(pair.node().to_string(), "1");
    assert_eq!(pair.event().to_string(), "\"Bump\"");
}
