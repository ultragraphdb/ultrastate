// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A fault by any name, and the disk's.

use ultrastate_sim::Fault;

#[test]
fn a_fault_is_its_name() {
    let dropped = Fault::new("PacketDropped");
    assert_eq!(dropped.name(), "PacketDropped");
    assert_eq!(dropped, Fault::new("PacketDropped"));
    assert_eq!(Fault::new("SyncFail"), Fault::SYNC_FAIL);
    let disk = [
        Fault::SHORT_WRITE,
        Fault::TORN_REPORTED,
        Fault::TORN_SILENT,
        Fault::LOST_REPORTED,
        Fault::LOST_SILENT,
        Fault::MISDIRECTED,
        Fault::READ_ERROR,
        Fault::BIT_FLIP,
        Fault::SYNC_FAIL,
        Fault::RESERVE_REFUSED,
        Fault::PUNCH_REFUSED,
    ];
    let mut names: Vec<&str> = disk.iter().map(|f| f.name()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), disk.len());
}
