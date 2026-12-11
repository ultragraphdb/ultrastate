// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A sequential spec checked by its default steps: each invokes the
//! operation and compares the return.

use ultrastate_sweep::SequentialSpec;

/// A counter whose only operation increments it and returns the new count.
struct Counter(u8);

impl SequentialSpec for Counter {
    type Op = ();
    type Ret = u8;

    fn invoke(&mut self, _op: &()) -> u8 {
        self.0 += 1;
        self.0
    }
}

#[test]
fn the_default_step_invokes_and_compares() {
    assert!(Counter(0).is_valid_step(&(), &1));
    assert!(!Counter(0).is_valid_step(&(), &2));
    assert!(Counter(0).is_valid_history([((), 1), ((), 2)]));
    assert!(!Counter(0).is_valid_history([((), 1), ((), 1)]));
}
