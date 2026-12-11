// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! An actor's identifier, its conversions and its envelope.

use ultrastate_sweep::{Envelope, Id};

#[test]
fn converts_to_and_from_numbers() {
    let id = Id::new(3);
    assert_eq!(usize::from(id), 3);
    assert_eq!(u64::from(id), 3);
    assert_eq!(Id::from(3_usize), id);
    assert_eq!(Id::vec_from([0_usize, 2]), vec![Id::new(0), Id::new(2)]);
    assert_eq!(Id::default(), Id::new(0));
}

#[test]
fn writes_itself_out() {
    assert_eq!(format!("{:?}", Id::new(7)), "Id(7)");
    assert_eq!(Id::new(7).to_string(), "7");
}

#[test]
fn an_envelope_holds_its_parts() {
    let envelope = Envelope::new(Id::new(0), Id::new(1), 'x');
    assert_eq!(envelope.src(), Id::new(0));
    assert_eq!(envelope.dst(), Id::new(1));
    assert_eq!(envelope.msg(), &'x');
    let borrowed = envelope.borrowed();
    assert_eq!(borrowed.msg(), &&'x');
    assert_eq!(borrowed.to_cloned_msg(), envelope);
    assert_eq!(envelope.into_msg(), 'x');
}
