// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod obligation_settings_getters;

/// The limits of an obligation check: the outbox's capacity, the product of read values above
/// which an arm's operator calls are abstracted, the evaluations one check may run, the
/// distinct results an abstracted operator may have, the random nodes that check each arm's
/// read set and their seed, and the worker threads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObligationSettings {
    capacity: usize,
    abstraction_limit: u64,
    budget: u64,
    result_limit: usize,
    samples: u64,
    seed: u64,
    threads: usize,
}

impl ObligationSettings {
    /// Settings for an outbox of `capacity` messages: abstraction above 1,000,000 evaluations,
    /// a budget of 200,000,000 evaluations per check, at most 10,000 results per abstracted
    /// operator, 20,000 random nodes per arm for its read set, and a worker per available core.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let threads = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
        Self {
            capacity,
            abstraction_limit: 1_000_000,
            budget: 200_000_000,
            result_limit: 10_000,
            samples: 20_000,
            seed: 0x5eed,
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

    /// These settings, with the calls of an operator abstracted only while it has at most
    /// `limit` distinct results.
    #[must_use]
    pub fn with_result_limit(self, limit: usize) -> Self {
        Self {
            result_limit: limit,
            ..self
        }
    }

    /// These settings, with each arm's read set checked on `samples` random nodes drawn from
    /// `seed`.
    #[must_use]
    pub fn with_samples(self, samples: u64, seed: u64) -> Self {
        Self {
            samples,
            seed,
            ..self
        }
    }

    /// These settings, with `threads` workers, at least one.
    #[must_use]
    pub fn with_threads(self, threads: usize) -> Self {
        Self {
            threads: threads.max(1),
            ..self
        }
    }
}
