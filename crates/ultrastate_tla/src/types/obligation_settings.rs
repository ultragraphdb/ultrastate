// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// The limits of an obligation check: the outbox's capacity, the product of read values above
/// which an arm's operator calls are abstracted, the evaluations one check may run, and the
/// worker threads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObligationSettings {
    capacity: usize,
    abstraction_limit: u64,
    budget: u64,
    threads: usize,
}

impl ObligationSettings {
    /// Settings for an outbox of `capacity` messages: abstraction above 1,000,000 evaluations,
    /// a budget of 200,000,000 evaluations per check, and a worker per available core.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let threads = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
        Self {
            capacity,
            abstraction_limit: 1_000_000,
            budget: 200_000_000,
            threads,
        }
    }

    /// These settings, with an arm's calls abstracted when its joint check would run more than
    /// `limit` evaluations.
    #[must_use]
    pub fn with_abstraction_limit(self, limit: u64) -> Self {
        Self {
            abstraction_limit: limit,
            ..self
        }
    }

    /// These settings, with at most `budget` evaluations per check.
    #[must_use]
    pub fn with_budget(self, budget: u64) -> Self {
        Self { budget, ..self }
    }

    /// These settings, with `threads` workers, at least one.
    #[must_use]
    pub fn with_threads(self, threads: usize) -> Self {
        Self {
            threads: threads.max(1),
            ..self
        }
    }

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

    /// The worker threads.
    #[must_use]
    pub fn threads(&self) -> usize {
        self.threads
    }
}
