// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The types of the crate.

mod counts;
mod cover;
#[cfg(feature = "draw")]
mod coverage;
mod graph;
mod hooks;
mod kind;
mod label;
mod memory;
mod outcome;
mod row;
mod step;
mod tables;
mod tran;
mod unhandled;
#[cfg(feature = "draw")]
mod view;

pub use counts::Counts;
pub use cover::{Cover, COVER_ON, COVER_SHARDS};
#[cfg(feature = "draw")]
pub use coverage::Coverage;
pub use graph::{Graph, LEVELS_MOST, STATES_MOST};
pub use hooks::Hooks;
pub use kind::Kind;
pub use label::Label;
pub use memory::Memory;
pub use outcome::Outcome;
pub use row::{Row, NO_ROW};
pub use step::Step;
pub use tables::{Tables, NO_STATE};
pub use tran::Tran;
pub use unhandled::Unhandled;
#[cfg(feature = "draw")]
pub use view::View;
