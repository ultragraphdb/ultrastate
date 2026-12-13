// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_value::Symbol;

/// What an expression's value carries of `Step`'s `s` that the reads recorded so far do not
/// cover.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ReadSource {
    /// `s`, whole or with some fields replaced by `EXCEPT`.
    Node,
    /// The field of `s`, or a part of it.
    Field(Symbol),
    /// A record, or a record updated by `EXCEPT`, that holds `s` or a value holding it.
    Holds,
    /// Nothing of `s` beyond the recorded reads.
    Other,
}
