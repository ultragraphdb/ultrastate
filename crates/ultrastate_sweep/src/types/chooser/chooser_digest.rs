// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (the chooser of `longshore_common`),
// Apache-2.0.

//! A chooser in a digest.

use crate::{Chooser, Digest, Digester};
use std::hash::Hasher;

/// What of a chooser goes into a digest: what decides its later answers.
/// A seeded chooser's place in its sequence does; a scripted one's place in
/// its list does not, as it only records how the world was reached, but the
/// budgets it has left and the kinds it takes as usual do.
impl Digest for Chooser {
    fn digest(&self, d: &mut Digester) {
        match self {
            Self::Seeded(rng) => {
                d.write_u8(0);
                d.add(rng);
            }
            Self::Scripted(s) => {
                d.write_u8(1);
                d.write_u32(s.faults_left());
                d.add(&s.orders_left());
                d.write_u8(s.usual_set());
            }
        }
    }
}
