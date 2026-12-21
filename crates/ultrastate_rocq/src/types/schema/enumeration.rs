// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// A set of strings as an inductive type.
#[derive(Clone, Debug)]
pub(crate) struct Enumeration {
    pub(crate) name: String,
    /// Each string with its constructor.
    pub(crate) elements: Vec<(String, String)>,
}

impl Enumeration {
    /// The constructor of the string `text`.
    pub(crate) fn element(&self, text: &str) -> Option<&str> {
        let found = self.elements.iter().find(|(string, _)| string == text);
        found.map(|(_, constructor)| constructor.as_str())
    }
}
