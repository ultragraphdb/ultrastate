// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

pub(crate) mod arm_scope;
mod check_crate;
pub(crate) mod const_item;
pub(crate) mod const_value;
mod crate_subject;
mod crate_writer;
pub(crate) mod domain_source;
pub(crate) mod env;
pub(crate) mod expr_scope;
mod fn_group;
mod fn_item;
pub(crate) mod frame;
mod gen_command;
mod gen_report;
mod generated_cluster;
mod generated_crate;
mod generated_file;
mod generator;
mod int_range;
pub(crate) mod layout;
pub(crate) mod let_closure;
pub(crate) mod let_groups;
pub(crate) mod mod_file;
mod panic_check;
mod printer;
mod provenance;
mod publish_report;
mod rust_type;
mod set_element;
pub(crate) mod top_case;
mod type_def;
mod type_field;
mod type_item;
mod type_kind;
mod type_table;
mod type_variant;
pub(crate) mod variant_digits;
pub(crate) mod variant_index;

pub use check_crate::CheckCrate;
pub use crate_subject::CrateSubject;
pub use crate_writer::CrateWriter;
pub use fn_group::FnGroup;
pub use fn_item::FnItem;
pub use gen_command::GenCommand;
pub use gen_report::GenReport;
pub use generated_cluster::GeneratedCluster;
pub use generated_crate::GeneratedCrate;
pub use generated_file::GeneratedFile;
pub use generator::Generator;
pub use int_range::IntRange;
pub use panic_check::PanicCheck;
pub use printer::Printer;
pub use provenance::Provenance;
pub use publish_report::PublishReport;
pub use rust_type::RustType;
pub use set_element::SetElement;
pub use type_def::TypeDef;
pub use type_field::TypeField;
pub use type_item::TypeItem;
pub use type_kind::TypeKind;
pub use type_table::TypeTable;
pub use type_variant::TypeVariant;
