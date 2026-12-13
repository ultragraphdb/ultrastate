// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use synod_spike_v2::priest::{Event, Message, Node, NodeOut};
fn main() {
    println!("Node {} B, Event {} B, Message {} B, NodeOut {} B, Cluster {} B",
        size_of::<Node>(), size_of::<Event>(), size_of::<Message>(), size_of::<NodeOut>(),
        size_of::<synod_spike_v2::cluster::Cluster>());
}
