// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::Expr;

use crate::TypeField;

/// One arm of a `CASE` on a tag: the union, the local matched, the tag, its variant's fields, and
/// the arm's condition and body.
pub(crate) struct ArmScope<'a> {
    /// The union matched.
    pub union: &'a str,
    /// The Rust name of the local matched.
    pub scrutinee: &'a str,
    /// The tag of the arm.
    pub tag: &'a str,
    /// The fields of the tag's variant.
    pub fields: &'a [TypeField],
    /// The condition `x.tag = "A"`.
    pub cond: &'a Expr,
    /// The arm's body.
    pub body: &'a Expr,
}
