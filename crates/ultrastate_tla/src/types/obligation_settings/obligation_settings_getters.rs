// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::ObligationSettings;

impl ObligationSettings {
    /// The most messages one step may send.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// The evaluations of a joint check above which an arm's calls are abstracted.
    #[must_use]
    pub fn abstraction_limit(&self) -> u64 {
        self.abstraction_limit
    }

    /// The most evaluations one check may run.
    #[must_use]
    pub fn budget(&self) -> u64 {
        self.budget
    }

    /// The most distinct results an abstracted operator may have.
    #[must_use]
    pub fn result_limit(&self) -> usize {
        self.result_limit
    }

    /// The random nodes that check each arm's read set.
    #[must_use]
    pub fn samples(&self) -> u64 {
        self.samples
    }

    /// The seed of the random nodes.
    #[must_use]
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The worker threads.
    #[must_use]
    pub fn threads(&self) -> usize {
        self.threads
    }
}
