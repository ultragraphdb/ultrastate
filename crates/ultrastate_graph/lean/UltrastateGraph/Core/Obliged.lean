-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Eval
import UltrastateGraph.Core.Uses

/-!
The obligations of G3 as Lean propositions. A function of a program is
obliged when, on every input its types admit (a state its record and the
record's relation admit, an event of the event's type, and arguments of
its parameters' types), `Core.eval` ends without a fault; each fault names
the obligation it breaks (`Fault.obligation`). Each conforming value is
taken apart one level by a lemma for its type's former.
-/

namespace UltrastateGraph.Core

/-- What a call of function `fn` of `p` is evaluated in. -/
def Prog.ctx (p : Prog) (fn : String) : Ctx := { prog := p, fns := fun _ => none, fn }

/-- Whether a call of `fn` takes `state`, `event` and `args` as inputs: a
state its record admits, an event of the event's type, and one argument of
its type for each parameter. -/
def Prog.isInput (p : Prog) (fn : String) (state event : Val) (args : List Val) : Bool :=
  (p.ctx fn).conforms (.record p.state) state && (p.ctx fn).conforms (.enum p.event) event &&
    match p.fn? fn with
    | some f => f.params.length == args.length && (f.params.zip args).all fun ((_, t), a) => (p.ctx fn).conforms t a
    | none => false

/-- Function `fn` of `p` is obliged: on every input, `Core.eval` ends
without a fault. -/
def Prog.Obliged (p : Prog) (fn : String) : Prop :=
  ∀ state event args, p.isInput fn state event args = true → ∃ o, eval p fn state event args = .ok o

/-- Every function of `p` is obliged. -/
def Prog.Obligations (p : Prog) : Prop :=
  ∀ f ∈ p.fns, p.Obliged f.name

/-! ### A value of a type, taken apart one level -/

section Elim

variable (c : Ctx) (n : Nat) (v : Val)

/-- A value of `bool`. -/
theorem conformsN_bool : c.conformsN (n + 1) .bool v = true ↔ ∃ b, v = .bool b := by
  cases v <;> simp [Ctx.conformsN] <;>
    first
    | exact ⟨fun h => ⟨_, _, ⟨rfl, rfl⟩, h⟩, fun ⟨_, _, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact h⟩
    | exact ⟨fun h => ⟨_, ⟨h.1.1.symm, rfl⟩, h.1.2, h.2⟩, fun ⟨_, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact ⟨⟨rfl, h.1⟩, h.2⟩⟩
    | skip
/-- A value of an integer type. -/
theorem conformsN_int (r : Rep) : c.conformsN (n + 1) (.int r) v = true ↔ ∃ x, v = .int x r ∧ r.holds x = true := by
  cases v <;> simp [Ctx.conformsN]
  constructor
  · rintro ⟨rfl, h⟩; exact ⟨_, ⟨rfl, rfl⟩, h⟩
  · rintro ⟨_, ⟨rfl, rfl⟩, h⟩; exact ⟨rfl, h⟩
/-- A value of a domain. -/
theorem conformsN_dom (d : String) : c.conformsN (n + 1) (.dom d) v = true ↔
    ∃ x r, v = .int x r ∧ (match c.prog.domain? d with
      | some dom => dom.rep? == some r && dom.mem x
      | none => false) = true := by
  cases v <;> simp [Ctx.conformsN] <;>
    first
    | exact ⟨fun h => ⟨_, _, ⟨rfl, rfl⟩, h⟩, fun ⟨_, _, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact h⟩
    | exact ⟨fun h => ⟨_, ⟨h.1.1.symm, rfl⟩, h.1.2, h.2⟩, fun ⟨_, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact ⟨⟨rfl, h.1⟩, h.2⟩⟩
    | skip
/-- A value of a record. -/
theorem conformsN_record (name : String) : c.conformsN (n + 1) (.record name) v = true ↔
    ∃ vs, v = .record name vs ∧ (match c.prog.record? name with
      | some decl =>
        decl.fields.length == vs.length &&
          ((decl.fields.filter (!decl.isGhost ·.1)).zip (decl.visibleOf decl.fields vs)).all
            (fun (f, v) => c.conformsN n f.2 v) &&
          decl.rel.eval (Ctx.relEnv decl vs)
      | none => false) = true := by
  cases v <;> simp only [Ctx.conformsN, reduceCtorEq, false_and, exists_false, Bool.false_eq_true, Val.record.injEq]
  rename_i name' vs
  cases hr : c.prog.record? name with
  | none => simp
  | some decl =>
    simp only [Bool.and_eq_true, beq_iff_eq]
    constructor
    · rintro ⟨⟨⟨rfl, h1⟩, h2⟩, h3⟩; exact ⟨vs, ⟨rfl, rfl⟩, ⟨h1, h2⟩, h3⟩
    · rintro ⟨_, ⟨rfl, rfl⟩, ⟨h1, h2⟩, h3⟩; exact ⟨⟨⟨rfl, h1⟩, h2⟩, h3⟩
/-- A value of an array. -/
theorem conformsN_arr (t : Ty) (len : Nat) : c.conformsN (n + 1) (.arr t len) v = true ↔
    ∃ vs, v = .arr vs ∧ vs.length = len ∧ vs.all (c.conformsN n t) = true := by
  cases v <;> simp [Ctx.conformsN] <;>
    first
    | exact ⟨fun h => ⟨_, _, ⟨rfl, rfl⟩, h⟩, fun ⟨_, _, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact h⟩
    | exact ⟨fun h => ⟨_, ⟨h.1.1.symm, rfl⟩, h.1.2, h.2⟩, fun ⟨_, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact ⟨⟨rfl, h.1⟩, h.2⟩⟩
    | skip
/-- A value of a sequence. -/
theorem conformsN_seq (t : Ty) (cap : Nat) : c.conformsN (n + 1) (.seq t cap) v = true ↔
    ∃ vs, v = .seq cap vs ∧ vs.length ≤ cap ∧ vs.all (c.conformsN n t) = true := by
  cases v <;> simp [Ctx.conformsN] <;>
    first
    | exact ⟨fun h => ⟨_, _, ⟨rfl, rfl⟩, h⟩, fun ⟨_, _, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact h⟩
    | exact ⟨fun h => ⟨_, ⟨h.1.1.symm, rfl⟩, h.1.2, h.2⟩, fun ⟨_, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact ⟨⟨rfl, h.1⟩, h.2⟩⟩
    | skip
/-- A value of an option. -/
theorem conformsN_opt (t : Ty) : c.conformsN (n + 1) (.opt t) v = true ↔
    v = .opt none ∨ ∃ w, v = .opt (some w) ∧ c.conformsN n t w = true := by
  cases v with
  | opt o => cases o <;> simp [Ctx.conformsN]
  | _ => simp [Ctx.conformsN]
/-- A value of an enumeration. -/
theorem conformsN_enum (e : String) : c.conformsN (n + 1) (.enum e) v = true ↔
    ∃ name vs, v = .variant name vs ∧ (match c.prog.enum? e with
      | some decl =>
        match decl.variants.find? (·.name == name) with
        | some var => var.fields.length == vs.length && (var.fields.zip vs).all (fun (f, v) => c.conformsN n f.2 v)
        | none => false
      | none => false) = true := by
  cases v <;> simp [Ctx.conformsN] <;>
    first
    | exact ⟨fun h => ⟨_, _, ⟨rfl, rfl⟩, h⟩, fun ⟨_, _, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact h⟩
    | exact ⟨fun h => ⟨_, ⟨h.1.1.symm, rfl⟩, h.1.2, h.2⟩, fun ⟨_, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact ⟨⟨rfl, h.1⟩, h.2⟩⟩
    | skip
end Elim

end UltrastateGraph.Core
