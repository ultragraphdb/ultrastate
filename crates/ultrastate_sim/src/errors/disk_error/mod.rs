// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Why a call to the disk failed.

mod disk_error_display;

/// Why a call to the [`Disk`](crate::Disk) failed. Each stands for one
/// error number of a POSIX system, named beside it, which an adapter to an
/// I/O interface gives back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiskError {
    /// No file is open under the handle, or not for this use (`EBADF`).
    BadHandle,
    /// An argument is out of range, such as an empty path or a length of 0
    /// (`EINVAL`).
    Invalid,
    /// The device failed: a fault of the disk (`EIO`).
    Io,
    /// The path names a directory where a file is needed (`EISDIR`).
    IsDirectory,
    /// Nothing has the name (`ENOENT`).
    NotFound,
    /// The disk has no room: no slot for a file, a name or a directory, or
    /// a file would grow past its size (`ENOSPC`).
    NoSpace,
    /// The file system does not do this, as when it refuses to punch a
    /// hole (`EOPNOTSUPP`).
    NotSupported,
    /// The root cannot be renamed (`EBUSY`).
    Busy,
    /// The name is taken (`EEXIST`).
    Exists,
    /// A path is longer than the disk's longest (`ENAMETOOLONG`).
    NameTooLong,
    /// A part of the path is a file where a directory is needed
    /// (`ENOTDIR`).
    NotDirectory,
    /// A directory to be replaced is not empty (`ENOTEMPTY`).
    NotEmpty,
}
