// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What each error says.

use std::error::Error;
use ultrastate_sim::DiskError;

#[test]
fn each_error_says_what_failed() {
    let all = [
        DiskError::BadHandle,
        DiskError::Invalid,
        DiskError::Io,
        DiskError::IsDirectory,
        DiskError::NotFound,
        DiskError::NoSpace,
        DiskError::NotSupported,
        DiskError::Busy,
        DiskError::Exists,
        DiskError::NameTooLong,
        DiskError::NotDirectory,
        DiskError::NotEmpty,
    ];
    let mut said: Vec<String> = all.iter().map(ToString::to_string).collect();
    assert!(said.iter().all(|s| !s.is_empty()));
    said.sort();
    said.dedup();
    assert_eq!(said.len(), all.len());
    assert_eq!(DiskError::Io.to_string(), "the device failed");
    assert!(DiskError::Io.source().is_none());
}
