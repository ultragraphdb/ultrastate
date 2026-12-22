// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The text of the case files. It names what the translation declares, and writes values as
//! `tla-rs` gives them, without the printer of the translation's expressions.

mod case_file;
mod prelude;
mod writer;
mod writer_equal;
mod writer_table;

pub(super) use case_file::CaseFile;
pub(super) use writer::Writer;
