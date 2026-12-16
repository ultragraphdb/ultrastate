// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;

/// The fields of the node one arm of `step` reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmReads {
    tag: String,
    fields: BTreeSet<String>,
    whole: Option<String>,
}

impl ArmReads {
    pub(crate) fn new(tag: String) -> Self {
        Self {
            tag,
            fields: BTreeSet::new(),
            whole: None,
        }
    }

    /// The event's variant, which names the arm.
    #[must_use]
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// The fields read, by their names in the core.
    #[must_use]
    pub fn fields(&self) -> &BTreeSet<String> {
        &self.fields
    }

    /// The first construct for which the whole node counts as read, if any.
    #[must_use]
    pub fn whole(&self) -> Option<&str> {
        self.whole.as_deref()
    }

    pub(crate) fn read(&mut self, field: String) {
        let _new = self.fields.insert(field);
    }

    pub(crate) fn read_whole(&mut self, why: impl FnOnce() -> String) {
        let _reason = self.whole.get_or_insert_with(why);
    }
}
