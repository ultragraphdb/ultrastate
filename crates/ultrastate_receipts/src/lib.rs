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
//! [`Command`] is the binary `ultrastate_receipts`. Nothing here runs a check, builds or reads
//! git history: it reads files, hashes them and compares text.

#![forbid(unsafe_code)]

mod errors;
mod types;
mod utils;

pub use errors::{ReceiptError, UsageError};
pub use types::checkout::{Checkout, Report, Targets, PROVE};
pub use types::command::{Command, Source, USAGE};
pub use types::comparison::Comparison;
pub use types::crate_receipt::{CrateReceipt, Key, CHECKS};
pub use types::kind::Kind;
pub use types::list_row::ListRow;
pub use types::named_line::NamedLine;
pub use types::proof_record::{ProofRecord, PROOFS};
pub use types::receipt_list::ReceiptList;
pub use types::record::Record;
pub use types::scheduled_receipt::ScheduledReceipt;
pub use types::spec_paths::SpecPaths;
pub use types::status::Status;
pub use utils::hash::{code_of, core_sha256, is_comment, sha256, sha256_of};
pub use utils::json::json_string;
pub use utils::model_sources::model_sources;
pub use utils::modules::{library, module_file, modules, STANDARD};
pub use utils::pins::{refused, tla_rs_pin, tlapm_pin};
pub use utils::text_files::{read_record, read_text, universal_newlines, write_whole};
pub use utils::tla_scan::{extended, instantiated, module_code, strip};
