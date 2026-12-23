// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::ir::{Set, UnionTy};

/// The records of one tag as a constructor of the messages or the events.
#[derive(Clone, Debug)]
pub(crate) struct Constructor {
    pub(crate) union: UnionTy,
    pub(crate) tag: String,
    pub(crate) name: String,
    /// Each field but the tag with its domain, in order.
    pub(crate) fields: Vec<(String, Set)>,
    /// Whether this is the event of a message's arrival.
    pub(crate) is_arrival: bool,
}
