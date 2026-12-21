// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The printer of `add-tla-generation`: a `TLA-core` node specification, read through
//! `ultrastate_tla`, as a `no_std` Rust crate, and for a cluster the `std` crate of its
//! conformance checks.

mod errors;
mod types;
mod utils;

pub use errors::GenError;
pub use types::{
    CheckCrate, CrateManifest, CrateSettings, CrateSubject, CrateWriter, FnGroup, FnItem,
    GenCommand, GenReport, GeneratedCluster, GeneratedCrate, GeneratedFile, Generator, IntRange,
    IntStorage, PanicCheck, Printer, Provenance, PublishReport, RustType, SetDomain, SetElement,
    TypeDef, TypeField, TypeItem, TypeKind, TypeTable, TypeVariant,
};
