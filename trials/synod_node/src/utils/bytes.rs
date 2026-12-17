// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Fields at fixed places in frames and records.

/// Where the bytes of a frame begin that its checksum covers: behind the checksum itself.
const COVERED: usize = 8;

/// Writes `value` at `at`.
pub(crate) fn put(bytes: &mut [u8], at: usize, value: &[u8]) {
    if let Some(place) = bytes.get_mut(at..at + value.len()) {
        place.copy_from_slice(value);
    }
}

/// The `L` bytes at `at`, or zeros if `bytes` ends before them.
pub(crate) fn get<const L: usize>(bytes: &[u8], at: usize) -> [u8; L] {
    let found = bytes.get(at..at + L).and_then(|b| b.try_into().ok());
    found.unwrap_or([0; L])
}

/// The part of a frame that its checksum covers.
pub(crate) fn covered(bytes: &[u8]) -> &[u8] {
    bytes.get(COVERED..).unwrap_or_default()
}
