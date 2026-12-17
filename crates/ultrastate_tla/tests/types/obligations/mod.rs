// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A test that holds a model of its own runs in a child process, through
//! `utils_tests::process::in_own_process`; the others share the Synod model this process
//! holds.

#[cfg(test)]
pub mod obligations_abstract_tests;
#[cfg(test)]
pub mod obligations_arms_tests;
#[cfg(test)]
pub mod obligations_check_tests;
#[cfg(test)]
pub mod obligations_classes_tests;
#[cfg(test)]
pub mod obligations_joint_tests;
#[cfg(test)]
pub mod obligations_operator_tests;
#[cfg(test)]
pub mod obligations_pairs_tests;
#[cfg(test)]
pub mod obligations_reads_tests;
#[cfg(test)]
pub mod obligations_represent_tests;
#[cfg(test)]
mod obligations_sample_tests;
#[cfg(test)]
mod obligations_tests;
#[cfg(test)]
pub mod obligations_verdict_tests;
