// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Why a machine cannot be written as a QModel file.

mod qmodel_error_display;

/// Why [`to_qmodel`](crate::to_qmodel) failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QModelError {
    /// The name of the machine, a state or a signal is not one the format
    /// takes: ASCII letters, digits and `_`, not starting with a digit.
    NotAName {
        /// The name, without a raw identifier's `r#`.
        name: String,
    },
    /// A signal is named `CATCH_ALL`, the format's trigger of any signal.
    CatchAll,
}
