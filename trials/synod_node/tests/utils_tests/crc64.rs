// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! CRC-64/XZ bit by bit, written apart from the program's own: for tests that forge whole frames and
//! records.

/// The checksum of `bytes`.
pub fn crc64(bytes: &[u8]) -> u64 {
    let mut crc = u64::MAX;
    for byte in bytes {
        crc ^= u64::from(*byte);
        for _ in 0..8 {
            let low = crc & 1;
            crc >>= 1;
            if low == 1 {
                crc ^= 0xC96C_5795_D787_0F42;
            }
        }
    }
    !crc
}

/// Gives `bytes` the checksum that fits what follows the first eight.
pub fn seal(bytes: &mut [u8]) {
    let sum = crc64(&bytes[8..]);
    bytes[..8].copy_from_slice(&sum.to_le_bytes());
}
