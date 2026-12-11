// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (the chooser of `longshore_common`),
// Apache-2.0.

//! One decision with more than one answer.

use crate::Asked;

/// One decision with more than one answer, and the budgets left when it
/// was asked: two decisions alike but for what the budgets still allow
/// lead to different runs, so they are different decisions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Decision {
    asked: Asked,
    answers: u16,
    faults_left: u32,
    orders_left: Option<u32>,
}

impl Decision {
    /// The decision `asked` with `answers` answers, asked when
    /// `faults_left` faults and `orders_left` departures from the first
    /// order (`None`: any number) were still allowed.
    #[must_use]
    pub const fn new(
        asked: Asked,
        answers: u16,
        faults_left: u32,
        orders_left: Option<u32>,
    ) -> Self {
        Self {
            asked,
            answers,
            faults_left,
            orders_left,
        }
    }

    /// What was asked.
    #[must_use]
    pub const fn asked(self) -> Asked {
        self.asked
    }

    /// How many answers it has: the answers are `0..answers`.
    #[must_use]
    pub const fn answers(self) -> u16 {
        self.answers
    }

    /// The faults still allowed when it was asked.
    #[must_use]
    pub const fn faults_left(self) -> u32 {
        self.faults_left
    }

    /// The departures from the first order still allowed when it was asked;
    /// `None` when unbounded.
    #[must_use]
    pub const fn orders_left(self) -> Option<u32> {
        self.orders_left
    }
}
