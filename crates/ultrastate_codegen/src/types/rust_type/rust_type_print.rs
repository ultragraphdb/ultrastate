// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{GenError, RustType};

impl RustType {
    /// The Rust type of a value as expressions compute it: an integer is `i32`.
    ///
    /// # Errors
    /// [`GenError::Internal`] for a type no expression has fixed.
    pub fn compute_type(&self) -> Result<String, GenError> {
        match self {
            Self::Int(_) => Ok("i32".to_owned()),
            Self::Bool => Ok("bool".to_owned()),
            Self::Enum(name)
            | Self::Struct(name, _)
            | Self::Union(name, _)
            | Self::Seq(name, _, _)
            | Self::Subset(name, _) => Ok(name.clone()),
            Self::Bits(_) => Ok("Set".to_owned()),
            Self::Array(len, element) => Ok(format!("[{}; {len}]", element.storage_type()?)),
            Self::Opt(element) => Ok(format!("Option<{}>", element.storage_type()?)),
            Self::Unknown => Err(GenError::Internal(
                "a type no expression fixed is printed".to_owned(),
            )),
        }
    }

    /// The Rust type of a value as a field stores it: an integer is `Int`.
    ///
    /// # Errors
    /// [`GenError::Internal`] for a type no expression has fixed.
    pub fn storage_type(&self) -> Result<String, GenError> {
        if self.is_int() {
            Ok("Int".to_owned())
        } else {
            self.compute_type()
        }
    }

    /// `code`, computed as `self`, as a field of this type stores it.
    #[must_use]
    pub fn store(&self, code: &str) -> String {
        let code = crate::utils::code::bare(code);
        if self.is_int() {
            format!("narrow({code})")
        } else {
            code
        }
    }

    /// `code`, a field of this type, as expressions compute it.
    #[must_use]
    pub fn load(&self, code: &str) -> String {
        if self.is_int() {
            format!("i32::from({code})")
        } else {
            code.to_owned()
        }
    }
}
