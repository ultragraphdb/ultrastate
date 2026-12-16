// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 9f05d42fdafab2e4bc7ea00ccb095860f45d4c241f0a88dd60a1a216388bc68f

//! The position of a `Message` among all values of `Message`, and its inverse.

use crate::{digit, IntSeq1, Message, MessageCase};

impl Message {
    /// The number of values of `Message`.
    pub const COUNT: usize = 495;

    /// The position of `self` among all values of `Message`, in `0..Message::COUNT`: a mixed-radix
    /// number over the domains of its fields. `None` for a value outside `Message`.
    #[must_use]
    pub fn index(self) -> Option<usize> {
        let i = match self {
            Message(MessageCase::Prepare { to, v, op, n, k }) => {
                if (0..=2).contains(&to)
                    && (0..=1).contains(&v)
                    && (0..=1).contains(&op)
                    && (1..=1).contains(&n)
                    && (0..=1).contains(&k)
                {
                    Some(
                        i32::from(to) * 8
                            + i32::from(v) * 4
                            + i32::from(op) * 2
                            + (i32::from(n) - 1) * 2
                            + i32::from(k),
                    )
                } else {
                    None
                }
            }
            Message(MessageCase::PrepareOk { to, v, n, i }) => {
                if (0..=2).contains(&to)
                    && (0..=1).contains(&v)
                    && (1..=1).contains(&n)
                    && (0..=2).contains(&i)
                {
                    Some(
                        24 + i32::from(to) * 6
                            + i32::from(v) * 3
                            + (i32::from(n) - 1) * 3
                            + i32::from(i),
                    )
                } else {
                    None
                }
            }
            Message(MessageCase::Commit { to, v, k }) => {
                if (0..=2).contains(&to) && (0..=1).contains(&v) && (0..=1).contains(&k) {
                    Some(42 + i32::from(to) * 4 + i32::from(v) * 2 + i32::from(k))
                } else {
                    None
                }
            }
            Message(MessageCase::StartViewChange { to, v, i }) => {
                if (0..=2).contains(&to) && (0..=1).contains(&v) && (0..=2).contains(&i) {
                    Some(54 + i32::from(to) * 6 + i32::from(v) * 3 + i32::from(i))
                } else {
                    None
                }
            }
            Message(MessageCase::DoViewChange { .. }) => self.index_do_view_change(),
            Message(MessageCase::StartView { .. }) => self.index_start_view(),
            Message(MessageCase::Recovery { to, i, x }) => {
                if (0..=2).contains(&to) && (0..=2).contains(&i) && (1..=1).contains(&x) {
                    Some(324 + i32::from(to) * 3 + i32::from(i) + (i32::from(x) - 1))
                } else {
                    None
                }
            }
            Message(MessageCase::RecoveryResponse { .. }) => self.index_recovery_response(),
        };
        i.and_then(|i| usize::try_from(i).ok())
    }

    /// The value of `Message` at position `i`, the inverse of `index`. `None` from `Message::COUNT` on.
    #[must_use]
    pub fn from_index(i: usize) -> Option<Self> {
        let found = Self::at_index(i);
        debug_assert!(
            found.is_some() || i >= Self::COUNT,
            "a value at every position below COUNT"
        );
        found
    }

    /// The value of `Message` at position `i`; `None` from `Message::COUNT` on.
    fn at_index(i: usize) -> Option<Self> {
        match i {
            0..=23 => Some(Message(MessageCase::Prepare {
                to: digit(i, 8, 3, 0),
                v: digit(i, 4, 2, 0),
                op: digit(i, 2, 2, 0),
                n: digit(i, 2, 1, 1),
                k: digit(i, 1, 2, 0),
            })),
            24..=41 => {
                let r = i - 24;
                Some(Message(MessageCase::PrepareOk {
                    to: digit(r, 6, 3, 0),
                    v: digit(r, 3, 2, 0),
                    n: digit(r, 3, 1, 1),
                    i: digit(r, 1, 3, 0),
                }))
            }
            42..=53 => {
                let r = i - 42;
                Some(Message(MessageCase::Commit {
                    to: digit(r, 4, 3, 0),
                    v: digit(r, 2, 2, 0),
                    k: digit(r, 1, 2, 0),
                }))
            }
            54..=71 => {
                let r = i - 54;
                Some(Message(MessageCase::StartViewChange {
                    to: digit(r, 6, 3, 0),
                    v: digit(r, 3, 2, 0),
                    i: digit(r, 1, 3, 0),
                }))
            }
            72..=287 => Self::at_do_view_change(i - 72),
            288..=323 => Self::at_start_view(i - 288),
            324..=332 => {
                let r = i - 324;
                Some(Message(MessageCase::Recovery {
                    to: digit(r, 3, 3, 0),
                    i: digit(r, 1, 3, 0),
                    x: digit(r, 1, 1, 1),
                }))
            }
            333..=494 => Self::at_recovery_response(i - 333),
            _ => None,
        }
    }

    /// The position of `self` among all values of `Message` when its tag is `DoViewChange`; `None` for a
    /// value outside `Message` or of another tag.
    fn index_do_view_change(self) -> Option<i32> {
        match self {
            Message(MessageCase::DoViewChange { to, v, l, vn, k, i }) => {
                if (0..=2).contains(&to)
                    && (0..=1).contains(&v)
                    && (0..=1).contains(&vn)
                    && (0..=1).contains(&k)
                    && (0..=2).contains(&i)
                {
                    Some(
                        72 + i32::from(to) * 72
                            + i32::from(v) * 36
                            + l.iter().try_fold(0_i32, |acc0, item0| {
                                Some(acc0 * 2 + (0..=1).contains(&item0).then_some(item0)? + 1)
                            })? * 12
                            + i32::from(vn) * 6
                            + i32::from(k) * 3
                            + i32::from(i),
                    )
                } else {
                    None
                }
            }
            Message(MessageCase::Prepare { .. })
            | Message(MessageCase::PrepareOk { .. })
            | Message(MessageCase::Commit { .. })
            | Message(MessageCase::StartViewChange { .. })
            | Message(MessageCase::StartView { .. })
            | Message(MessageCase::Recovery { .. })
            | Message(MessageCase::RecoveryResponse { .. }) => None,
        }
    }

    /// The value of `Message` tagged `DoViewChange` at position `r` among those values.
    fn at_do_view_change(r: usize) -> Option<Self> {
        Some(Message(MessageCase::DoViewChange {
            to: digit(r, 72, 3, 0),
            v: digit(r, 36, 2, 0),
            l: {
                let d0 = r / 12 % 3;
                match d0 {
                    0 => IntSeq1::try_from_items([])?,
                    _ => IntSeq1::try_from_items([i32::from(digit(d0 - 1, 1, 2, 0))])?,
                }
            },
            vn: digit(r, 6, 2, 0),
            k: digit(r, 3, 2, 0),
            i: digit(r, 1, 3, 0),
        }))
    }

    /// The position of `self` among all values of `Message` when its tag is `StartView`; `None` for a
    /// value outside `Message` or of another tag.
    fn index_start_view(self) -> Option<i32> {
        match self {
            Message(MessageCase::StartView { to, v, l, k }) => {
                if (0..=2).contains(&to) && (0..=1).contains(&v) && (0..=1).contains(&k) {
                    Some(
                        288 + i32::from(to) * 12
                            + i32::from(v) * 6
                            + l.iter().try_fold(0_i32, |acc0, item0| {
                                Some(acc0 * 2 + (0..=1).contains(&item0).then_some(item0)? + 1)
                            })? * 2
                            + i32::from(k),
                    )
                } else {
                    None
                }
            }
            Message(MessageCase::Prepare { .. })
            | Message(MessageCase::PrepareOk { .. })
            | Message(MessageCase::Commit { .. })
            | Message(MessageCase::StartViewChange { .. })
            | Message(MessageCase::DoViewChange { .. })
            | Message(MessageCase::Recovery { .. })
            | Message(MessageCase::RecoveryResponse { .. }) => None,
        }
    }

    /// The value of `Message` tagged `StartView` at position `r` among those values.
    fn at_start_view(r: usize) -> Option<Self> {
        Some(Message(MessageCase::StartView {
            to: digit(r, 12, 3, 0),
            v: digit(r, 6, 2, 0),
            l: {
                let d0 = r / 2 % 3;
                match d0 {
                    0 => IntSeq1::try_from_items([])?,
                    _ => IntSeq1::try_from_items([i32::from(digit(d0 - 1, 1, 2, 0))])?,
                }
            },
            k: digit(r, 1, 2, 0),
        }))
    }

    /// The position of `self` among all values of `Message` when its tag is `RecoveryResponse`; `None` for a
    /// value outside `Message` or of another tag.
    fn index_recovery_response(self) -> Option<i32> {
        match self {
            Message(MessageCase::RecoveryResponse { to, v, x, l, k, j }) => {
                if (0..=2).contains(&to)
                    && (0..=1).contains(&v)
                    && (1..=1).contains(&x)
                    && (-1..=1).contains(&k)
                    && (0..=2).contains(&j)
                {
                    Some(
                        333 + i32::from(to) * 54
                            + i32::from(v) * 27
                            + (i32::from(x) - 1) * 27
                            + l.iter().try_fold(0_i32, |acc0, item0| {
                                Some(acc0 * 2 + (0..=1).contains(&item0).then_some(item0)? + 1)
                            })? * 9
                            + (i32::from(k) + 1) * 3
                            + i32::from(j),
                    )
                } else {
                    None
                }
            }
            Message(MessageCase::Prepare { .. })
            | Message(MessageCase::PrepareOk { .. })
            | Message(MessageCase::Commit { .. })
            | Message(MessageCase::StartViewChange { .. })
            | Message(MessageCase::DoViewChange { .. })
            | Message(MessageCase::StartView { .. })
            | Message(MessageCase::Recovery { .. }) => None,
        }
    }

    /// The value of `Message` tagged `RecoveryResponse` at position `r` among those values.
    fn at_recovery_response(r: usize) -> Option<Self> {
        Some(Message(MessageCase::RecoveryResponse {
            to: digit(r, 54, 3, 0),
            v: digit(r, 27, 2, 0),
            x: digit(r, 27, 1, 1),
            l: {
                let d0 = r / 9 % 3;
                match d0 {
                    0 => IntSeq1::try_from_items([])?,
                    _ => IntSeq1::try_from_items([i32::from(digit(d0 - 1, 1, 2, 0))])?,
                }
            },
            k: digit(r, 3, 3, -1),
            j: digit(r, 1, 3, 0),
        }))
    }
}
