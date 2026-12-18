// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! The end of the process, and a power loss.

use super::Disk;
use crate::Chooser;

impl Disk {
    /// The process ended: every handle is closed, and a file whose last
    /// name went while it was open is gone. Everything written stays as it
    /// is, synced or not: the kernel holds it.
    pub fn process_exit(&mut self) {
        self.close_all();
        for ii in 0..self.inodes.len() {
            self.free_inode_if_dead(ii);
        }
    }

    /// The power is lost: every handle is closed, and the chooser settles
    /// what no sync covered. Each unsynced write is kept whole, lost, or
    /// cut at a sector boundary; with
    /// [`DiskFaults::any_sectors`](crate::DiskFaults::any_sectors), each of
    /// its sectors is kept or lost on its own. Each other unsynced change to
    /// a file, and each unsynced change to a directory, is kept or lost.
    /// What a failed sync left readable is lost.
    pub fn power_loss(&mut self, chooser: &mut Chooser) {
        self.close_all();
        self.settle_write_log(chooser);
        self.settle_dir_log(chooser);
        self.names.copy_from_slice(&self.durable_names);
        self.name_bytes.copy_from_slice(&self.durable_name_bytes);
        for ino in &mut self.inodes {
            ino.live_links = ino.durable_links;
        }
        for ii in 0..self.inodes.len() {
            self.free_inode_if_dead(ii);
        }
    }

    /// Close every handle.
    fn close_all(&mut self) {
        self.open_slots.fill(None);
        for ino in &mut self.inodes {
            ino.opens = 0;
        }
    }
}
