-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0

/-!
The predicate language of domains and records: comparisons between named
variables and constants, the remainder by a constant, `&&`, `||` and `!`.
A domain's predicate names one variable, `x`; a record's names its fields.
-/

namespace UltrastateGraph.Core

/-- A term: a variable, a constant, or a term's remainder by a positive
constant, truncated toward zero as Rust's `%` is. -/
inductive Term where
  | var (name : String)
  | lit (value : Int)
  | rem (term : Term) (by_ : Nat)
  deriving Repr, DecidableEq, Inhabited

/-- A comparison. -/
inductive Cmp where
  | lt | le | eq | ne | ge | gt
  deriving Repr, DecidableEq, Inhabited

/-- A predicate. -/
inductive Pred where
  | true_
  | cmp (op : Cmp) (a b : Term)
  | and (p q : Pred)
  | or (p q : Pred)
  | not (p : Pred)
  deriving Repr, DecidableEq, Inhabited

/-- The value of a term, with each variable's value given by `env`. -/
def Term.eval (env : String → Int) : Term → Int
  | .var n => env n
  | .lit c => c
  | .rem t m => (t.eval env).tmod m

/-- Whether the comparison holds of `a` and `b`. -/
def Cmp.eval : Cmp → Int → Int → Bool
  | .lt, a, b => decide (a < b)
  | .le, a, b => decide (a ≤ b)
  | .eq, a, b => decide (a = b)
  | .ne, a, b => decide (a ≠ b)
  | .ge, a, b => decide (a ≥ b)
  | .gt, a, b => decide (a > b)

/-- Whether the predicate holds, with each variable's value given by
`env`. -/
def Pred.eval (env : String → Int) : Pred → Bool
  | .true_ => true
  | .cmp op a b => op.eval (a.eval env) (b.eval env)
  | .and p q => p.eval env && q.eval env
  | .or p q => p.eval env || q.eval env
  | .not p => !p.eval env

/-- The variables a term names. -/
def Term.vars : Term → List String
  | .var n => [n]
  | .lit _ => []
  | .rem t _ => t.vars

/-- The variables a predicate names. -/
def Pred.vars : Pred → List String
  | .true_ => []
  | .cmp _ a b => a.vars ++ b.vars
  | .and p q | .or p q => p.vars ++ q.vars
  | .not p => p.vars

/-- Whether a term takes a remainder by zero, which the language refuses. -/
def Term.remByZero : Term → Bool
  | .var _ | .lit _ => false
  | .rem t m => m == 0 || t.remByZero

/-- Whether a predicate takes a remainder by zero. -/
def Pred.remByZero : Pred → Bool
  | .true_ => false
  | .cmp _ a b => a.remByZero || b.remByZero
  | .and p q | .or p q => p.remByZero || q.remByZero
  | .not p => p.remByZero

end UltrastateGraph.Core
