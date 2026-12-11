// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Hierarchical state machines declared once, in Rust.
//!
//! [`statechart!`] takes a declaration in which each line states one fact
//! and gives the machine's dispatch as static `match`es, a constant
//! [`Graph`] of its rows, counters of what a run took ([`Cover`]), and,
//! with the feature `draw`, its drawing as text in the Linear Statechart
//! Notation. `docs/ultrastate_statechart.md` describes the notation and its
//! semantics.

#[cfg(feature = "draw")]
mod errors;
mod macros;
mod traits;
mod types;
mod utils;

#[cfg(feature = "draw")]
pub use errors::{DrawingError, QModelError};
pub use traits::{Event, Signal};
pub use types::{
    Counts, Cover, Graph, Hooks, Kind, Label, Memory, Outcome, Row, Step, Tables, Tran, Unhandled,
    COVER_ON, COVER_SHARDS, LEVELS_MOST, NO_ROW, NO_STATE, STATES_MOST,
};
#[cfg(feature = "draw")]
pub use types::{Coverage, View};
#[cfg(feature = "draw")]
pub use utils::draw::{check_drawing, draw};
#[cfg(feature = "draw")]
pub use utils::qmodel::to_qmodel;
pub use utils::run::{start, transit};
pub use utils::thread_shard::cover_shard;
