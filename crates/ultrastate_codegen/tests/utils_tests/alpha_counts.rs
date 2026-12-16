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

/// The reason the α check skips a type of more than 2^16 values.
const TOO_MANY: &str = "more than 2^16 values";

/// The α check of the fixture `tiny`.
const TINY: AlphaCounts = (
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
);

/// The α check of the fixture `wide`.
const WIDE: AlphaCounts = (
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
);

/// The α check of the fixture `rich`.
const RICH: AlphaCounts = (
    2,
    &[
        ("bool", 2, "-"),
        ("Int", 5, "-"),
        ("Set", 4, "-"),
        ("IntSeq2", 13, "-"),
        ("Slot", 4, "4"),
        ("Node", 14976, "14976"),
        ("LocalEvent", 3, "3"),
        ("Kind", 1, "-"),
        ("Color", 2, "2"),
        ("Entry", 6, "6"),
        ("EntrySeq1", 7, "-"),
        ("Message", 572, "572"),
        ("Event", 575, "575"),
        ("MessageSeq1", 573, "-"),
        ("TupleSet", 4096, "-"),
        ("[Int; 2]", 9, "-"),
        ("[bool; 2]", 4, "-"),
    ],
    &[
        ("NodeOut", TOO_MANY),
        ("MessageSet", TOO_MANY),
        ("RichCluster", TOO_MANY),
        ("[Node; 2]", TOO_MANY),
    ],
);

/// The α check of the fixture `mixed`.
const MIXED: AlphaCounts = (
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
);

/// Those of the fixture `dense`, whose sequence structs hold the sequences of every type that
/// shares them.
const DENSE: AlphaCounts = (
    2,
    &[
        ("IntSeq2", 13, "-"),
        ("Node", 672, "672"),
        ("BoolSeq1", 2, "-"),
        ("Pair", 6, "6"),
        ("Vote", 3, "3"),
        ("IntSeq1", 6, "-"),
        ("SetSeq1", 17, "-"),
        ("IntSeq1Seq1", 4, "-"),
        ("Message", 1020, "1020"),
        ("Event", 1022, "1022"),
        ("MessageSeq1", 1021, "-"),
        ("[IntSeq2; 2]", 169, "-"),
    ],
    &[
        ("NodeOut", TOO_MANY),
        ("MessageSet", TOO_MANY),
        ("DenseCluster", TOO_MANY),
        ("[Node; 2]", TOO_MANY),
    ],
);

/// Those of the fixture `message`, whose `Set` is wider than the sets of its node.
const MESSAGE: AlphaCounts = (
    2,
    &[
        ("bool", 2, "-"),
        ("Int", 3, "-"),
        ("ValValSet", 16, "-"),
        ("Node", 1536, "1536"),
        ("LocalEvent", 15, "15"),
        ("Message", 2, "2"),
        ("Event", 17, "17"),
        ("Option<Message>", 3, "-"),
        ("NodeOut", 4608, "-"),
        ("QZ", 32, "-"),
        ("MessageSet", 4, "-"),
    ],
    &[
        ("Set", TOO_MANY),
        ("SetsCluster", TOO_MANY),
        ("[Node; 2]", TOO_MANY),
    ],
);

/// The α check of the fixture `name`; `mixed` for any other name.
pub fn alpha_counts(name: &str) -> AlphaCounts {
    match name {
        "tiny" => TINY,
        "wide" => WIDE,
        "rich" => RICH,
        "dense" => DENSE,
        "message" => MESSAGE,
        _ => MIXED,
    }
}
