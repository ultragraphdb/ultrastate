// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Generated `no_std`, zero-allocation Rust core.

#![no_std]
#![forbid(unsafe_code)]

mod ops;
mod step;
mod types;

pub use ops::{
andb, bool_eqb, card, choose, list_app, list_cons, list_existsb, list_filter,
list_flat_map, list_forallb, list_map, list_nil, look, majb, members, negb, orb,
seq_elt, seq_len, seq_nilb, subsetb, tabulate, upd, z_add, z_div, z_eqb, z_leb,
z_ltb, z_mod, z_sub, zr,
};
pub use step::{init_node, step};
pub use types::{Event, EventCase, Int, Message, MessageCase, Node, NodeOut};

// stale core modification
