// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A disk error as text.

use crate::DiskError;
use std::fmt;

impl fmt::Display for DiskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BadHandle => "no file is open under this handle for this use",
            Self::Invalid => "an argument is out of range",
            Self::Io => "the device failed",
            Self::IsDirectory => "the path names a directory",
            Self::NotFound => "nothing has this name",
            Self::NoSpace => "the disk has no room",
            Self::NotSupported => "the file system does not do this",
            Self::Busy => "the root cannot be renamed",
            Self::Exists => "the name is taken",
            Self::NameTooLong => "the path is too long",
            Self::NotDirectory => "a part of the path is not a directory",
            Self::NotEmpty => "the directory is not empty",
        })
    }
}

impl std::error::Error for DiskError {}
