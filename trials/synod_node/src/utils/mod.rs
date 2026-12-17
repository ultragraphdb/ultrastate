// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Helpers of the program.

mod addressee;
mod bytes;
mod checksum;

pub use addressee::addressee;
pub(crate) use bytes::{covered, get, put};
pub(crate) use checksum::checksum;
