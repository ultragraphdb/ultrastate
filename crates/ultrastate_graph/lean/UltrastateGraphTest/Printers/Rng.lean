-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0

/-!
The seeded generator the printers' checks draw values from: SplitMix64,
started for each item checked from the recorded `seed` and the item's name,
so that every host draws the same values.
-/

namespace UltrastateGraphTest.Printers

/-- The recorded seed of every draw. -/
def seed : UInt64 := 0x5EED20260404C0DE

/-- A SplitMix64 generator: its state. -/
structure Rng where
  state : UInt64
  deriving Repr, Inhabited

/-- The next 64 bits, and the generator after them. -/
def Rng.next (g : Rng) : UInt64 × Rng :=
  let s := g.state + 0x9E3779B97F4A7C15
  let z := (s ^^^ (s >>> 30)) * 0xBF58476D1CE4E5B9
  let z := (z ^^^ (z >>> 27)) * 0x94D049BB133111EB
  (z ^^^ (z >>> 31), ⟨s⟩)

/-- The 64-bit FNV-1a hash of a string's UTF-8 bytes. -/
def fnv (s : String) : UInt64 :=
  s.toUTF8.foldl (fun h b => (h ^^^ b.toUInt64) * 0x100000001B3) 0xCBF29CE484222325

/-- The generator of the item named `item`: `seed` mixed with its name. -/
def Rng.of (item : String) : Rng :=
  ⟨seed ^^^ fnv item⟩

/-- A computation that draws from the generator. -/
abbrev G := StateM Rng

/-- The next 64 bits. -/
def word : G UInt64 :=
  modifyGet Rng.next

/-- A natural number below `n`, for `0 < n ≤ 2 ^ 128`: two words taken
modulo `n`. -/
def below (n : Nat) : G Nat := do
  let hi ← word
  let lo ← word
  pure ((hi.toNat * 2 ^ 64 + lo.toNat) % max n 1)

/-- An integer from `lo` to `hi`, both included; `lo` if `hi < lo`. -/
def between (lo hi : Int) : G Int := do
  pure (lo + (← below (hi - lo + 1).toNat))

/-- One of `xs`, chosen uniformly; `none` if there is none. -/
def pick {α : Type} (xs : Array α) : G (Option α) := do
  if xs.isEmpty then pure none else pure xs[← below xs.size]?

end UltrastateGraphTest.Printers
