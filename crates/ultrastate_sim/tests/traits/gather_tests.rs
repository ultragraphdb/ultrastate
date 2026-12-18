// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Pieces written as one write.

use crate::utils_tests::disk::{disk, read_all, NEW};
use ultrastate_sim::{Chooser, Gather};

#[test]
fn a_slice_and_an_array_of_pieces() {
    let array: [&[u8]; 3] = [b"ab", b"", b"cde"];
    assert_eq!(array.pieces(), 3);
    assert_eq!(array.piece(2), b"cde");
    let slice: &[&[u8]] = &array;
    assert_eq!(slice.pieces(), 3);
    assert_eq!(slice.piece(0), b"ab");
}

#[test]
fn pieces_go_to_the_file_one_after_the_other() {
    let mut d = disk();
    d.open(0, b"/f", NEW, 0).unwrap();
    let pieces: [&[u8]; 3] = [b"ab", b"", b"cde"];
    assert_eq!(
        d.write_gather(0, 1, &pieces, 0, &mut Chooser::seeded(0)),
        Ok(5)
    );
    let slice: &[&[u8]] = &[b"Z"];
    assert_eq!(
        d.write_gather(0, 0, slice, 0, &mut Chooser::seeded(0)),
        Ok(1)
    );
    assert_eq!(read_all(&mut d, b"/f").unwrap(), b"Zabcde");
}
