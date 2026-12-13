// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::TlaType;

/// The sequences over a finite set of length at most a capacity: `BSeq(Message, 3)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeqType {
    element: Box<TlaType>,
    capacity: usize,
}

impl SeqType {
    /// The sequences over `element` of length at most `capacity`.
    #[must_use]
    pub fn new(element: TlaType, capacity: usize) -> Self {
        Self {
            element: Box::new(element),
            capacity,
        }
    }

    /// The type of the elements.
    #[must_use]
    pub fn element(&self) -> &TlaType {
        &self.element
    }

    /// The greatest length.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.capacity
    }
}
