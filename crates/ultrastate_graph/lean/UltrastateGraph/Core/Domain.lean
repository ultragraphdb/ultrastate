-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Pred

/-!
Domains: sets of integers with a lower bound, an upper bound and a
predicate, and the Rust integer type each is printed as.
-/

namespace UltrastateGraph.Core

/-- A Rust integer type. -/
inductive Rep where
  | u8 | u16 | u32 | u64 | i8 | i16 | i32 | i64
  deriving Repr, DecidableEq, Inhabited

/-- The width of a representation, in bits. -/
def Rep.bits : Rep → Nat
  | .u8 | .i8 => 8
  | .u16 | .i16 => 16
  | .u32 | .i32 => 32
  | .u64 | .i64 => 64

/-- Whether a representation is unsigned. -/
def Rep.unsigned : Rep → Bool
  | .u8 | .u16 | .u32 | .u64 => true
  | .i8 | .i16 | .i32 | .i64 => false

/-- The least value of a representation. -/
def Rep.min (r : Rep) : Int :=
  if r.unsigned then 0 else -(2 ^ (r.bits - 1) : Nat)

/-- The greatest value of a representation. -/
def Rep.max (r : Rep) : Int :=
  if r.unsigned then (2 ^ r.bits - 1 : Nat) else (2 ^ (r.bits - 1) - 1 : Nat)

/-- The bits of `x` in the representation, two's complement for a
signed one, as a natural number below `2 ^ r.bits`. -/
def Rep.toBits (r : Rep) (x : Int) : Nat :=
  (x % (2 ^ r.bits : Nat)).toNat

/-- The value whose bits in the representation are `n`. -/
def Rep.ofBits (r : Rep) (n : Nat) : Int :=
  if !r.unsigned && n ≥ 2 ^ (r.bits - 1) then (n : Int) - (2 ^ r.bits : Nat) else n

/-- Whether `x` lies within the representation. -/
def Rep.holds (r : Rep) (x : Int) : Bool :=
  decide (r.min ≤ x ∧ x ≤ r.max)

/-- Whether every value of `r` is a value of `s`. -/
def Rep.within (r s : Rep) : Bool :=
  decide (s.min ≤ r.min ∧ r.max ≤ s.max)

/-- The narrowest representation that holds every integer from `lo` to
`hi`: unsigned when `lo` is not negative; none if no Rust integer type
holds them. -/
def Rep.narrowest (lo hi : Int) : Option Rep :=
  let candidates := if 0 ≤ lo then [Rep.u8, .u16, .u32, .u64] else [Rep.i8, .i16, .i32, .i64]
  candidates.find? fun r => r.holds lo && r.holds hi

/-- A domain: the integers `x` with `lo ≤ x ≤ hi` for which `pred` holds,
its one variable named `x`. -/
structure Domain where
  name : String
  lo : Int
  hi : Int
  pred : Pred := .true_
  deriving Repr, DecidableEq, Inhabited

/-- Whether `x` is a value of the domain. -/
def Domain.mem (d : Domain) (x : Int) : Bool :=
  decide (d.lo ≤ x ∧ x ≤ d.hi) && d.pred.eval (fun _ => x)

/-- The Rust integer type the domain is printed as. -/
def Domain.rep? (d : Domain) : Option Rep :=
  Rep.narrowest d.lo d.hi

/-- The `k` integers from `x` on that `d` holds, in order. -/
def Domain.from (d : Domain) (x : Int) : Nat → List Int
  | 0 => []
  | k + 1 => if d.mem x then x :: d.from (x + 1) k else d.from (x + 1) k

/-- The domain's values, in order. -/
def Domain.values (d : Domain) : List Int :=
  d.from d.lo (d.hi - d.lo + 1).toNat

/-- A value of the domain, as a Lean type. -/
abbrev Domain.Val (d : Domain) : Type :=
  { x : Int // d.lo ≤ x ∧ x ≤ d.hi ∧ d.pred.eval (fun _ => x) = true }

/-- Why a domain is refused, if it is: bounds out of order, a variable
other than `x`, a remainder by zero, or no Rust integer type that holds
its bounds. -/
def Domain.refusal (d : Domain) : Option String :=
  if d.hi < d.lo then
    some s!"domain `{d.name}`: its upper bound {d.hi} is below its lower bound {d.lo}"
  else if d.pred.vars.any (· != "x") then
    some s!"domain `{d.name}`: its predicate names a variable other than `x`"
  else if d.pred.remByZero then
    some s!"domain `{d.name}`: its predicate takes a remainder by zero"
  else if d.rep?.isNone then
    some s!"domain `{d.name}`: no Rust integer type holds {d.lo} to {d.hi}"
  else none

end UltrastateGraph.Core
