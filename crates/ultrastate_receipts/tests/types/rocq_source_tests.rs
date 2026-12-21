// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::RocqSource;

#[test]
fn the_rocq_text_where_a_line_says_so_alone() {
    for text in ["source rocq", "a b\n  source\trocq \nc", "source rocq\r\n"] {
        assert_eq!(RocqSource::of(text), RocqSource::Rocq, "{text:?}");
    }
    for text in [
        "",
        "source tla",
        "# source rocq",
        "source rocq too",
        "source\nrocq",
        "Source rocq",
    ] {
        assert_eq!(RocqSource::of(text), RocqSource::Tla, "{text:?}");
    }
}
