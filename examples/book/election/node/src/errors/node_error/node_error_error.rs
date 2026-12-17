// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::error::Error;

use crate::NodeError;

impl Error for NodeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Port { source, .. } | Self::Socket(source) | Self::File { source, .. } => {
                Some(source)
            }
            Self::UnknownNode(_) | Self::BadVote { .. } => None,
        }
    }
}
