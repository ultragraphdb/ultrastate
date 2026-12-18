// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Two scripts compared.

use crate::Script;

/// Two scripts are equal when every field is, and both or neither answer
/// past the end by a function: function pointers have no address that is
/// sure to be one function's alone, so the functions are not compared.
impl PartialEq for Script {
    fn eq(&self, other: &Self) -> bool {
        let Self {
            answers,
            at,
            asked,
            next,
            departed,
            faults,
            free,
            orders,
            usual,
            branch,
            beyond,
            past,
        } = self;
        (
            answers, at, asked, next, departed, faults, free, orders, usual,
        ) == (
            &other.answers,
            &other.at,
            &other.asked,
            &other.next,
            &other.departed,
            &other.faults,
            &other.free,
            &other.orders,
            &other.usual,
        ) && branch.is_some() == other.branch.is_some()
            && (beyond, past) == (&other.beyond, &other.past)
    }
}

impl Eq for Script {}
