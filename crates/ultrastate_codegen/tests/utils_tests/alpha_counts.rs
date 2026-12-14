// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the α check of each cluster fixture's check crate prints.

/// The α check `alpha` of a fixture prints: its node ids, each type it enumerates with its
/// number of values and its `in type` count, and each type it skips with the reason.
pub type AlphaCounts = (
    usize,
    &'static [(&'static str, usize, &'static str)],
    &'static [(&'static str, &'static str)],
);

/// The α check of the fixture `name`.
pub fn alpha_counts(name: &str) -> AlphaCounts {
    const TOO_MANY: &str = "more than 2^16 values";
    match name {
        "tiny" => (
            2,
            &[
                ("Node", 8, "8"),
                ("Message", 10, "10"),
                ("LocalEvent", 4, "4"),
                ("Event", 14, "14"),
                ("NodeOut", 88, "-"),
                ("MessageSet", 1024, "-"),
                ("IdValSet", 16, "-"),
                ("Option<Message>", 11, "-"),
                ("[Node; 2]", 64, "-"),
                ("[IdValSet; 2]", 256, "-"),
            ],
            &[("TinyCluster", TOO_MANY)],
        ),
        "wide" => (
            3,
            &[
                ("Node", 9, "9"),
                ("Message", 9, "9"),
                ("Local", 2, "2"),
                ("Event", 11, "11"),
                ("MessageSeq2", 91, "-"),
                ("NodeOut", 819, "819"),
                ("MessageSet", 512, "-"),
                ("TupleSet2", 512, "-"),
                ("LocalSet", 4, "-"),
                ("Mark", 2, "2"),
                ("MarkSet", 4, "-"),
                ("[Node; 3]", 729, "-"),
            ],
            &[
                ("TupleSet", TOO_MANY),
                ("WideCluster", TOO_MANY),
                ("[TupleSet; 3]", TOO_MANY),
                ("[MessageSet; 3]", TOO_MANY),
            ],
        ),
        _ => (
            2,
            &[
                ("Color", 2, "2"),
                ("Note", 4, "4"),
                ("Mark", 8, "8"),
                ("Node", 16384, "16384"),
                ("LocalEvent", 8, "8"),
                ("Message", 6, "6"),
                ("Event", 14, "14"),
                ("MessageSet", 64, "-"),
                ("Set", 4, "-"),
                ("[bool; 2]", 4, "-"),
                ("[Color; 2]", 4, "-"),
                ("[Set; 2]", 16, "-"),
                ("Option<Message>", 7, "-"),
            ],
            &[
                ("NodeOut", TOO_MANY),
                ("MixedCluster", TOO_MANY),
                ("[Node; 2]", TOO_MANY),
            ],
        ),
    }
}
