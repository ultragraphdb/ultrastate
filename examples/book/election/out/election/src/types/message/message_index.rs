// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 02:05:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/book/election/spec/ElectionNode.tla
// Inputs:     sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=election examples/book/election/spec examples/book/election/spec/config/MCElectionCluster.cfg examples/book/election/out
// Content:    sha256 66aa4d8c6abefed9f7abd1bfb41b72f5427e2f7d2d1a94dd63bc008103ff8690

//! The position of a `Message` among all values of `Message`, and its inverse.

use crate::{digit, Message, MessageCase};

impl Message {
    /// The number of values of `Message`.
    pub const COUNT: usize = 18;

    /// The position of `self` among all values of `Message`, in `0..Message::COUNT`: a mixed-radix
    /// number over the domains of its fields. `None` for a value outside `Message`.
    #[must_use]
    pub fn index(self) -> Option<usize> {
        let i = match self {
            Message(MessageCase::Ask { to, from }) => {
                if (0..=2).contains(&to) && (0..=2).contains(&from) {
                    Some(i32::from(to) * 3 + i32::from(from))
                } else {
                    None
                }
            }
            Message(MessageCase::Grant { to, from }) => {
                if (0..=2).contains(&to) && (0..=2).contains(&from) {
                    Some(9 + i32::from(to) * 3 + i32::from(from))
                } else {
                    None
                }
            }
        };
        i.and_then(|i| usize::try_from(i).ok())
    }

    /// The value of `Message` at position `i`, the inverse of `index`. `None` from `Message::COUNT` on.
    #[must_use]
    pub fn from_index(i: usize) -> Option<Self> {
        match i {
            0..=8 => Some(Message(MessageCase::Ask {
                to: digit(i, 3, 3, 0),
                from: digit(i, 1, 3, 0),
            })),
            9..=17 => {
                let r = i - 9;
                Some(Message(MessageCase::Grant {
                    to: digit(r, 3, 3, 0),
                    from: digit(r, 1, 3, 0),
                }))
            }
            _ => None,
        }
    }
}
