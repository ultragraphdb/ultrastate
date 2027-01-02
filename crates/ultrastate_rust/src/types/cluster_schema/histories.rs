// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! History field, index domain, and element type definitions for cluster schemas.

use crate::AstTerm;

/// Symbolic `{C : Constants}`-polymorphic domain predicate for a history index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndexPred {
    /// `Member <expr> <var>` (definitionally equal to `Abbreviation Priest := Member N`, etc.).
    Member(String),
    /// `<lo> <= <var> <= <hi>` using symbolic bounds (e.g. `0` and `MaxNumber`).
    Range {
        /// Symbolic lower bound expression.
        lo: String,
        /// Symbolic upper bound expression.
        hi: String,
    },
    /// Named unary predicate definition `<name> <var>`.
    Named(String),
}

/// Bound index on a history variable (e.g., `q : Member N q`, `0 <= q0 <= MaxNumber`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryIndex {
    binder: String,
    lo: i64,
    hi: i64,
    pred: IndexPred,
}

impl HistoryIndex {
    pub(super) const fn new(binder: String, lo: i64, hi: i64, pred: IndexPred) -> Self {
        Self {
            binder,
            lo,
            hi,
            pred,
        }
    }

    /// Binder variable name.
    #[must_use]
    pub fn binder(&self) -> &str {
        &self.binder
    }

    /// Inclusive lower bound at the core's instance.
    #[must_use]
    pub const fn lo(&self) -> i64 {
        self.lo
    }

    /// Inclusive upper bound at the core's instance.
    #[must_use]
    pub const fn hi(&self) -> i64 {
        self.hi
    }

    /// Symbolic `{C : Constants}`-polymorphic domain predicate.
    #[must_use]
    pub const fn pred(&self) -> &IndexPred {
        &self.pred
    }

    /// Gallina domain proposition over `var` (never baking instance integers).
    #[must_use]
    pub fn gallina_pred(&self, var: &str) -> String {
        match &self.pred {
            IndexPred::Member(n) => format!("Member {n} {var}"),
            IndexPred::Range { lo, hi } => format!("{lo} <= {var} <= {hi}"),
            IndexPred::Named(p) => format!("{p} {var}"),
        }
    }
}

/// Element type stored inside a set or sequence history variable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryElem {
    /// Integer in `lo..=hi` (with optional `Member` predicate name).
    IntRange {
        /// Inclusive lower bound.
        lo: i64,
        /// Inclusive upper bound.
        hi: i64,
        /// Named unary predicate (e.g. `Server`) if used.
        pred_name: Option<String>,
    },
    /// Boolean element.
    Bool,
    /// Fieldless enum type (short Rocq name).
    Enum(String),
    /// Nested record type (short Rocq name).
    Record(String),
    /// Pair `(A * B)`.
    Pair(Box<HistoryElem>, Box<HistoryElem>),
    /// Left-associated triple `((A * B) * C)`.
    Triple(Box<HistoryElem>, Box<HistoryElem>, Box<HistoryElem>),
}

impl HistoryElem {
    /// Gallina type expression.
    #[must_use]
    pub fn gallina_type(&self) -> String {
        match self {
            Self::IntRange { .. } => "Z".to_owned(),
            Self::Bool => "bool".to_owned(),
            Self::Enum(n) | Self::Record(n) => n.clone(),
            Self::Pair(a, b) => format!("({} * {})", a.gallina_type(), b.gallina_type()),
            Self::Triple(a, b, c) => format!(
                "(({} * {}) * {})",
                a.gallina_type(),
                b.gallina_type(),
                c.gallina_type()
            ),
        }
    }

    /// Gallina equality function name (`Z.eqb`, `pair_eqb ...`, `<R>_eqb`, etc.).
    #[must_use]
    pub fn gallina_eqb<F: Fn(&str) -> bool>(&self, spec_has_rec_eqb: &F) -> String {
        match self {
            Self::IntRange { .. } => "Z.eqb".to_owned(),
            Self::Bool => "Bool.eqb".to_owned(),
            Self::Enum(n) | Self::Record(n) => {
                if spec_has_rec_eqb(n) {
                    format!("{n}_eqb")
                } else {
                    format!("core_{n}_eqb")
                }
            }
            Self::Pair(a, b) => format!(
                "(pair_eqb {} {})",
                a.gallina_eqb(spec_has_rec_eqb),
                b.gallina_eqb(spec_has_rec_eqb)
            ),
            Self::Triple(a, b, c) => format!(
                "(pair_eqb (pair_eqb {} {}) {})",
                a.gallina_eqb(spec_has_rec_eqb),
                b.gallina_eqb(spec_has_rec_eqb),
                c.gallina_eqb(spec_has_rec_eqb)
            ),
        }
    }
}

/// Representation of a cluster history field on `State` / `StateX`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryKind {
    /// Set-valued history (`... -> T -> Prop` in `State`, `... -> list T` in `StateX`).
    Set {
        /// Outer index domains in declaration order.
        indices: Vec<HistoryIndex>,
        /// Element type and domain.
        elem: HistoryElem,
    },
    /// Sequence-valued history (`... -> list T` in both `State` and `StateX`).
    Seq {
        /// Outer index domains in declaration order.
        indices: Vec<HistoryIndex>,
        /// Maximum sequence length at the core's instance.
        max_len: usize,
        /// Element type and domain.
        elem: HistoryElem,
    },
}

/// One history field of `State` / `StateX` paired with its `Take` and `takeX` expressions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryField {
    name: String,
    x_name: String,
    kind: HistoryKind,
    take_binders: Vec<String>,
    elem_binder: Option<String>,
    take_rhs: AstTerm,
    take_x_expr: AstTerm,
    init_x_expr: AstTerm,
}

impl HistoryField {
    #[expect(
        clippy::too_many_arguments,
        reason = "constructs HistoryField from parsed State, StateXOK, Take, takeX, and initX parts"
    )]
    pub(super) const fn new(
        name: String,
        x_name: String,
        kind: HistoryKind,
        take_binders: Vec<String>,
        elem_binder: Option<String>,
        take_rhs: AstTerm,
        take_x_expr: AstTerm,
        init_x_expr: AstTerm,
    ) -> Self {
        Self {
            name,
            x_name,
            kind,
            take_binders,
            elem_binder,
            take_rhs,
            take_x_expr,
            init_x_expr,
        }
    }

    /// Field name on `Proof.Spec.State`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Field name on `Proof.Exec.StateX`.
    #[must_use]
    pub fn x_name(&self) -> &str {
        &self.x_name
    }

    /// Set or sequence classification with extracted bounds.
    #[must_use]
    pub const fn kind(&self) -> &HistoryKind {
        &self.kind
    }

    /// Whether this history is set-valued (as opposed to sequence-valued).
    #[must_use]
    pub const fn is_set(&self) -> bool {
        matches!(self.kind, HistoryKind::Set { .. })
    }

    /// Outer index domains.
    #[must_use]
    pub fn indices(&self) -> &[HistoryIndex] {
        match &self.kind {
            HistoryKind::Set { indices, .. } | HistoryKind::Seq { indices, .. } => indices,
        }
    }

    /// Element type.
    #[must_use]
    pub const fn elem(&self) -> &HistoryElem {
        match &self.kind {
            HistoryKind::Set { elem, .. } | HistoryKind::Seq { elem, .. } => elem,
        }
    }

    /// Binder names for outer indices in `Take`'s conjunct.
    #[must_use]
    pub fn take_binders(&self) -> &[String] {
        &self.take_binders
    }

    /// Element binder name in `Take`'s `iff` conjunct (for `Set` histories).
    #[must_use]
    pub fn elem_binder(&self) -> Option<&str> {
        self.elem_binder.as_deref()
    }

    /// Exact RHS expression from `Take`'s conjunct for this history.
    #[must_use]
    pub const fn take_rhs(&self) -> &AstTerm {
        &self.take_rhs
    }

    /// Next-state field expression from `Exec.v`'s `takeX`.
    #[must_use]
    pub const fn take_x_expr(&self) -> &AstTerm {
        &self.take_x_expr
    }

    /// Initial field expression from `Exec.v`'s `initX`.
    #[must_use]
    pub const fn init_x_expr(&self) -> &AstTerm {
        &self.init_x_expr
    }

    /// Full Gallina type of this history field in `StateX`.
    #[must_use]
    pub fn state_x_gallina_type(&self) -> String {
        let mut ty = format!("list {}", self.elem().gallina_type());
        for _ in self.indices() {
            ty = format!("Z -> {ty}");
        }
        ty
    }
}
