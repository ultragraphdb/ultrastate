// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A specification as the translation holds it: names resolved, every term typed, sizes symbolic.

mod ir_build;
mod ir_map;
mod ir_replace;
mod ir_table;
mod set;
mod term;
mod ty;

pub(crate) use ir_replace::fresh;
pub(crate) use set::Set;
pub(crate) use term::{Arith, Arm, Term};
pub(crate) use ty::{Ty, UnionTy};
