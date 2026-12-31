// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! AST term types for definitions printed by pinned `rocq`.

/// A binder name and its type annotation (if printed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binder {
    /// Bound variable name (`"_"` for anonymous binders).
    name: String,
    /// Binder type term.
    ty: Box<AstTerm>,
    /// Whether the binder was printed as implicit (`{x : T}`).
    implicit: bool,
}

impl Binder {
    /// Creates a binder.
    #[must_use]
    pub fn new(name: String, ty: AstTerm, implicit: bool) -> Self {
        Self {
            name,
            ty: Box::new(ty),
            implicit,
        }
    }

    /// Bound variable name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Replaces the binder name (used when applying `Arguments` metadata).
    pub(super) fn set_name(&mut self, name: String) {
        self.name = name;
    }

    /// Binder type.
    #[must_use]
    pub fn ty(&self) -> &AstTerm {
        &self.ty
    }

    /// Whether the binder is implicit.
    #[must_use]
    pub const fn implicit(&self) -> bool {
        self.implicit
    }
}

/// An argument in an application.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arg {
    term: AstTerm,
}

impl Arg {
    /// Wraps an argument term.
    #[must_use]
    pub const fn new(term: AstTerm) -> Self {
        Self { term }
    }

    /// The argument term.
    #[must_use]
    pub const fn term(&self) -> &AstTerm {
        &self.term
    }
}

/// One branch of a `match` expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchBranch {
    constructor: String,
    binders: Vec<String>,
    body: AstTerm,
}

impl MatchBranch {
    /// Creates a match branch.
    #[must_use]
    pub const fn new(constructor: String, binders: Vec<String>, body: AstTerm) -> Self {
        Self {
            constructor,
            binders,
            body,
        }
    }

    /// Constructor name (or `"_"` for a wildcard branch).
    #[must_use]
    pub fn constructor(&self) -> &str {
        &self.constructor
    }

    /// Bound field variable names in order.
    #[must_use]
    pub fn binders(&self) -> &[String] {
        &self.binders
    }

    /// Branch body expression.
    #[must_use]
    pub const fn body(&self) -> &AstTerm {
        &self.body
    }
}

/// A parsed Gallina term from `rocq`'s `Print` output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AstTerm {
    /// An identifier (possibly fully qualified).
    Ident(String),
    /// A decoded integer literal fitting in `i64`.
    Int(i64),
    /// A decoded positive/negative integer literal exceeding 64 bits.
    BigInt(String),
    /// A boolean literal (`true` or `false`).
    Bool(bool),
    /// Function application `head arg1 arg2 ...` (`explicit_implicit` records `@head`).
    App {
        /// Head expression being applied.
        head: Box<AstTerm>,
        /// Applied arguments in order.
        args: Vec<Arg>,
        /// Whether the head was prefixed by `@`.
        explicit_implicit: bool,
    },
    /// Lambda abstraction `fun binders => body`.
    Fun {
        /// Parameters bound by the lambda.
        binders: Vec<Binder>,
        /// Lambda body.
        body: Box<AstTerm>,
    },
    /// Dependent product `forall binders, body` (or `T -> U`).
    Forall {
        /// Parameters bound by the product.
        binders: Vec<Binder>,
        /// Codomain body.
        body: Box<AstTerm>,
    },
    /// Local binding `let name [: ty] := value in body`.
    Let {
        /// Bound variable name.
        name: String,
        /// Optional type annotation.
        ty: Option<Box<AstTerm>>,
        /// Bound value.
        value: Box<AstTerm>,
        /// Expression in scope of `name`.
        body: Box<AstTerm>,
    },
    /// Pattern match `match scrut [as ...] [in ...] [return ...] with branches end`.
    Match {
        /// Scrutinee expression.
        scrutinee: Box<AstTerm>,
        /// Whether the printed match carries an `as` clause (dependent match).
        has_as: bool,
        /// Optional `return` type annotation.
        ret: Option<Box<AstTerm>>,
        /// Ordered match arms.
        branches: Vec<MatchBranch>,
    },
    /// Recursive `fix` expression (refused in shape validation).
    Fix {
        /// Raw printed fixpoint name.
        name: String,
    },
    /// Sort `Set`, `Prop`, or `Type`.
    Sort(String),
}

impl AstTerm {
    /// Collects all `Ident` occurrences inside this term (including heads and types).
    pub fn collect_idents(&self, out: &mut Vec<String>) {
        match self {
            Self::Ident(name) => out.push(name.clone()),
            Self::Int(_) | Self::BigInt(_) | Self::Bool(_) | Self::Sort(_) => {}
            Self::Fix { name } => out.push(name.clone()),
            Self::App { head, args, .. } => {
                head.collect_idents(out);
                for arg in args {
                    arg.term.collect_idents(out);
                }
            }
            Self::Fun { binders, body } | Self::Forall { binders, body } => {
                for binder in binders {
                    binder.ty.collect_idents(out);
                }
                body.collect_idents(out);
            }
            Self::Let {
                ty, value, body, ..
            } => {
                if let Some(ty) = ty {
                    ty.collect_idents(out);
                }
                value.collect_idents(out);
                body.collect_idents(out);
            }
            Self::Match {
                scrutinee,
                ret,
                branches,
                ..
            } => {
                scrutinee.collect_idents(out);
                if let Some(ret) = ret {
                    ret.collect_idents(out);
                }
                for branch in branches {
                    if branch.constructor != "_" {
                        out.push(branch.constructor.clone());
                    }
                    branch.body.collect_idents(out);
                }
            }
        }
    }
}
