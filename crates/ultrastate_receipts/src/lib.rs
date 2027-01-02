// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Receipts and proof records: the record format, the hashes, and the comparison of each record
//! with a checkout.
//!
//! A record names each thing it depends on in a line ``- <kind> `<name>`: `<value>` `` and ends
//! in a line `Content: <sha256>` over every byte above it. [`Checkout`] compares every receipt of
//! a checkout's `conformance/receipts.tsv` and every proof record with the files they name;
//! [`Command`] is the binary `ultrastate_receipts`. None of its commands runs a check, builds or
//! reads git history: they read files, hash them and compare text.
//!
//! [`RocqRecord`] is the record of a Rocq proof, which a gate writes claim by claim;
//! [`CoreReceipt`] seals a generated Rust core against `Spec.v`; and [`Runner`] runs a gate's
//! commands in parallel under a cap of memory and of time.

#![forbid(unsafe_code)]

mod errors;
mod types;
mod utils;

pub use errors::{ReceiptError, UsageError};
pub use types::checkout::{Checkout, Report, Targets, PROVE, PROVE_ROCQ};
pub use types::cluster_gate::{
    ClusterCase, ClusterCaseKind, ClusterGate, ClusterProved, CLUSTER_CASES,
};
pub use types::cluster_receipt::{
    ClusterReceipt, ClusterResult, ClusterSnapshot, PropertyStatus, CLUSTER,
};
pub use types::command::{Command, Source, USAGE};
pub use types::comparison::Comparison;
pub use types::core_gate::{CoreCase, CoreGate, CoreProved, CORE_CASES};
pub use types::core_receipt::{CoreConfig, CoreReceipt, CoreSnapshot, SearchMode, StillMode, RUST};
pub use types::crate_receipt::{CrateReceipt, Key, CHECKS, COVERING};
pub use types::gate::{Caps, Job, JobEnd, JobReport, Runner};
pub use types::kind::Kind;
pub use types::list_row::ListRow;
pub use types::named_line::NamedLine;
pub use types::proof_record::{ProofRecord, PROOFS};
pub use types::receipt_list::ReceiptList;
pub use types::record::Record;
pub use types::rocq_claim::RocqClaim;
pub use types::rocq_gate::{Case, ClaimName, Outcome, ProofList, Proved, RocqGate, CASES};
pub use types::rocq_pending::RocqPending;
pub use types::rocq_proof::{RocqProof, ROCQ};
pub use types::rocq_record::RocqRecord;
pub use types::rocq_source::RocqSource;
pub use types::rocq_subject::RocqSubject;
pub use types::scheduled_receipt::ScheduledReceipt;
pub use types::spec_paths::SpecPaths;
pub use types::status::Status;
pub use utils::hash::{code_of, core_sha256, is_comment, sha256, sha256_of};
pub use utils::json::json_string;
pub use utils::model_sources::{covering_sources, model_sources};
pub use utils::modules::{library, module_file, modules, STANDARD};
pub use utils::pins::{refused, rocq_pin, tla_rs_pin, tlapm_pin, ROCQ_VERSION};
pub use utils::text_files::{read_record, read_text, universal_newlines, write_whole};
pub use utils::tla_scan::{extended, instantiated, module_code, strip};
