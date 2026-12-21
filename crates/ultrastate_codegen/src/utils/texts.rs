// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The fixed texts of a generated crate.

/// The `tla-rs` commit the workspace pins (`Cargo.toml`).
pub(crate) const TLA_RS_COMMIT: &str = "f1f6c668965d";

/// The license header of the repository's sources (`scripts/license-headers.py`).
pub(crate) const LICENSE: &str = "// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.\n\
//\n\
// Licensed under the Apache License, Version 2.0 (the \"License\").\n\
// SPDX-License-Identifier: Apache-2.0\n";

/// The edition of UltraState's workspace, which a generated manifest inherits unless it stands alone.
/// rustfmt formats for the crate's edition, so `cargo fmt` leaves the output as it is.
pub(crate) const EDITION: &str = "2021";

/// The marker every generated file carries in its header.
pub(crate) const GENERATED_MARK: &str = "GENERATED CODE. DO NOT EDIT";

/// The crate attributes of a generated crate, after its documentation. The crate takes the
/// workspace's lint table; the attributes add what a generated core holds beyond it.
pub(crate) const CRATE_ATTRIBUTES: &str = "#![no_std]\n\
#![forbid(unsafe_code)]\n\
#![deny(clippy::indexing_slicing, clippy::as_conversions, clippy::cast_possible_truncation)]\n\n";
