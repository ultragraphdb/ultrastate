-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Obliged

/-!
A call from an obliged function's obligation: `call_value` gives, for a
function proved obliged and called on inputs of its types from an
environment that has emitted nothing, a result that is a value of its
result type, whatever the caller's locals. A caller's obligation then
takes the result apart as an input instead of running the callee; a call
made after an output runs the callee.
-/

namespace UltrastateGraph.Core

theorem bind_ok' {ε α β : Type} {x : Except ε α} {f : α → Except ε β} {b : β} :
    (x >>= f) = .ok b ↔ ∃ a, x = .ok a ∧ f a = .ok b := by
  cases x <;> simp [bind, Except.bind]

/-- A value `conform` gives is the value it was given, of its type. -/
theorem Ctx.conform_ok {c : Ctx} {t : Ty} {w x : Val} (h : c.conform t w = .ok x) :
    x = w ∧ c.conforms t w = true := by
  unfold Ctx.conform at h
  split at h
  · cases h; exact ⟨rfl, by assumption⟩
  · cases h

/-- A function with a result gives a value of the result's type. -/
theorem Fn.sem_result {p : Prog} {before : Table} {f : Fn} {env a : Env} {args : List Val} {r : Option Val}
    {t : Ty} {e : Expr} (h : f.sem p before env args = .ok (a, r)) (hr : f.result = some (t, e)) :
    ∃ v, r = some v ∧ Ctx.conforms { prog := p, fns := before, fn := f.name } t v = true := by
  obtain ⟨name, kind, params, body, result, ref⟩ := f
  simp only at hr
  subst hr
  unfold Fn.sem at h
  simp only [pure, Except.pure] at h
  split at h
  · simp [Ctx.type_] at h
  · split at h <;> simp only [bind_ok', Except.ok.injEq, Prod.mk.injEq] at h
    · obtain ⟨_, _, _, _, _, _, d, _, w, hw, r', rfl, _, rfl⟩ := h
      obtain ⟨rfl, hw'⟩ := Ctx.conform_ok hw
      exact ⟨_, rfl, hw'⟩
    · obtain ⟨_, _, _, _, d, _, w, hw, r', rfl, _, rfl⟩ := h
      obtain ⟨rfl, hw'⟩ := Ctx.conform_ok hw
      exact ⟨_, rfl, hw'⟩

/-- A function's meaning on an environment with locals is its meaning on
the same environment without them, the locals put back. -/
theorem Fn.sem_locals (p : Prog) (before : Table) (f : Fn) (env : Env) (args : List Val) :
    f.sem p before env args =
      (f.sem p before { env with locals := [] } args).map fun r => ({ r.1 with locals := env.locals }, r.2) := by
  obtain ⟨name, kind, params, body, result, ref⟩ := f
  unfold Fn.sem
  simp only
  split
  · simp [Ctx.type_, Except.map]
  · cases Ctx.bindParams _ _ _ _ with
    | error => rfl
    | ok inner =>
      simp only [bind, Except.bind]
      cases exec _ inner body with
      | error => rfl
      | ok after =>
        simp only
        split
        all_goals
          (try cases Ctx.conform { prog := p, fns := before, fn := name } (Ty.record p.state) after.state)
          all_goals (cases result with
            | none => rfl
            | some te =>
              simp only [pure, Except.pure]
              cases evalE { prog := p, fns := before, fn := name } after te.2 with
              | error => rfl
              | ok d => (try simp only); cases Ctx.conform { prog := p, fns := before, fn := name } te.1 d <;> rfl)

/-- Whether a value is of a type depends on the program alone. -/
theorem Ctx.conformsN_prog {c c' : Ctx} (h : c.prog = c'.prog) :
    ∀ n, c.conformsN n = c'.conformsN n
  | 0 => by funext t v; simp [Ctx.conformsN]
  | n + 1 => by
    funext t v
    have ih := Ctx.conformsN_prog h n
    cases t <;> cases v <;> simp [Ctx.conformsN, h, ih]

/-- Whether a value is of a type depends on the program alone. -/
theorem Ctx.conforms_prog {c c' : Ctx} (h : c.prog = c'.prog) (t : Ty) (v : Val) :
    c.conforms t v = c'.conforms t v := by
  simp only [Ctx.conforms, Ctx.depth, h, Ctx.conformsN_prog h]

/-- Conformance in a call of one function is conformance in a call of any
other. -/
theorem Prog.ctx_conforms (p : Prog) (fn fn' : String) (t : Ty) (v : Val) :
    (p.ctx fn).conforms t v = (p.ctx fn').conforms t v :=
  Ctx.conforms_prog (c := p.ctx fn) (c' := p.ctx fn') rfl t v

/-- A call of an obliged function `f` on inputs of its types, from an
environment that has emitted nothing: its run ends without a fault, and
its result is a value of its result type. -/
theorem call_value {p : Prog} {before : Table} {f : Fn} {st ev : Val} {locals : List Local}
    {args : List Val} {t : Ty} {e : Expr}
    (hob : p.Obliged f.name) (ht : p.table f.name = some (f.sem p before))
    (hin : p.isInput f.name st ev args = true) (hr : f.result = some (t, e)) :
    ∃ a v, f.sem p before { state := st, event := ev, locals, out := [] } args = .ok (a, some v) ∧
      Ctx.conforms { prog := p, fns := before, fn := f.name } t v = true := by
  obtain ⟨o, ho⟩ := hob st ev args hin
  simp only [Prog.isInput, Bool.and_eq_true] at hin
  unfold eval at ho
  simp only [Prog.ctx] at hin
  simp only [hin.1.1, hin.1.2, Bool.not_true, Bool.false_eq_true, ↓reduceIte, ht] at ho
  simp only [bind_ok'] at ho
  obtain ⟨⟨a, r⟩, hsem, _⟩ := ho
  obtain ⟨v, rfl, hv⟩ := Fn.sem_result hsem hr
  refine ⟨{ a with locals }, v, ?_, hv⟩
  rw [Fn.sem_locals]
  simp [hsem, Except.map]

end UltrastateGraph.Core
