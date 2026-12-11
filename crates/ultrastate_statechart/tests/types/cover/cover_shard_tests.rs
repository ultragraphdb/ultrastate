// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of the shards a `Cover` keeps its counters in.

use core::mem::{align_of, size_of};
use ultrastate_statechart::{Cover, COVER_SHARDS};

#[test]
fn each_shard_lies_on_cache_lines_of_its_own() {
    // A shard is aligned to 128 bytes, and so is the table.
    assert_eq!(align_of::<Cover<1, 0>>(), 128);
    // A shard of 16 counters fills one line of 128 bytes, and one of 17
    // two: the next shard starts on a line of its own. The signal's name
    // takes a line after the shards.
    assert_eq!(size_of::<Cover<16, 0>>(), COVER_SHARDS * 128 + 128);
    assert_eq!(size_of::<Cover<17, 0>>(), COVER_SHARDS * 256 + 128);
    assert_eq!(size_of::<Cover<9, 8>>(), COVER_SHARDS * 256 + 128);
}
