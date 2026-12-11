-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Eval

/-!
A program logic for `Core`: judgments that a run ends without a fault in a
state a property holds of, a rule for each statement that runs a block
(`if`, `for`, `match`, a call) and one for a statement whose step is known
(`Runs.next`, for `let`, assignment, `emit` and a ghost update), each
proved from `Core.eval`'s definitions. `core_vc` applies the rules one
statement at a time, so a proof unfolds only the next statement; what an
operation needs (no overflow, an index in bounds) is left as a goal of its
own, which is how the obligations of G3 arise.
-/

namespace UltrastateGraph.Core

/-- `ss` runs from `env` without a fault, and `Q` holds of the environment
it ends in. -/
def Runs (c : Ctx) (env : Env) (ss : List Stmt) (Q : Env → Prop) : Prop :=
  ∃ e, exec c env ss = .ok e ∧ Q e

/-- A loop's body runs for each of `xs` in turn, bound to `n` as integers
of `r`, and `Q` holds of the environment after the last. -/
def Loops (c : Ctx) (n : String) (r : Rep) (body : List Stmt) : List Int → Env → (Env → Prop) → Prop
  | [], env, Q => Q env
  | x :: xs, env, Q =>
    Runs c (env.bind n (.int x r)) body fun e => Loops c n r body xs (e.trim env.locals.length) Q

/-- The first case that matches `v` runs, and `Q` holds of the environment
after, its own locals left out. -/
def Cases (c : Ctx) (env : Env) (v : Val) : List Case → (Env → Prop) → Prop
  | [], _ => False
  | .mk name binds body :: ks, Q =>
    match armBinds name binds v with
    | some bs => Runs c (env.bindAll bs) body fun e => Q (e.trim env.locals.length)
    | none => Cases c env v ks Q

/-- A function's meaning, called in `env` with `args`, gives a result `P`
holds of. -/
def SemRuns (sem : Sem) (env : Env) (args : List Val) (P : Env × Option Val → Prop) : Prop :=
  ∃ r, sem env args = .ok r ∧ P r

/-- A function's result, evaluated in `after`, is a value of its type, and
`P` holds of it. -/
def Returns (c : Ctx) (after : Env) : Option (Ty × Expr) → (Option Val → Prop) → Prop
  | none, P => P none
  | some (t, e), P => ∃ v, evalE c after e = .ok v ∧ c.conforms t v = true ∧ P (some v)

namespace Runs

variable {c : Ctx} {env : Env} {ss : List Stmt} {Q : Env → Prop}

theorem nil (h : Q env) : Runs c env [] Q :=
  ⟨env, by simp [exec], h⟩

/-- A statement whose step is known, then the rest. -/
theorem next {s : Stmt} {e1 : Env} (hs : step c env s = .ok e1) (k : Runs c e1 ss Q) :
    Runs c env (s :: ss) Q := by
  obtain ⟨e, he, hq⟩ := k
  exact ⟨e, by simp [exec, hs, he, bind, Except.bind], hq⟩

/-- A branch's block, its locals left out after it, then the rest. -/
theorem ite {cnd : Expr} {yes no : List Stmt} {b : Bool}
    (hc : evalE c env cnd = .ok (.bool b))
    (k : Runs c env (if b then yes else no) fun e => Runs c (e.trim env.locals.length) ss Q) :
    Runs c env (.ite cnd yes no :: ss) Q := by
  obtain ⟨e, he, e2, he2, hq⟩ := k
  refine ⟨e2, ?_, hq⟩
  cases b <;> simp_all [exec, Core.step, bind, Except.bind]

theorem loops_sound {n : String} {r : Rep} {body : List Stmt} :
    ∀ {xs : List Int} {env : Env} {Q : Env → Prop}, Loops c n r body xs env Q →
      ∃ e, xs.foldlM (init := env)
        (fun e x => do .ok ((← exec c (e.bind n (.int x r)) body).trim e.locals.length)) = .ok e ∧ Q e
  | [], env, Q, h => ⟨env, rfl, h⟩
  | x :: xs, env, Q, h => by
    obtain ⟨e, he, hk⟩ := h
    obtain ⟨e2, he2, hq⟩ := loops_sound hk
    refine ⟨e2, ?_, hq⟩
    simp only [List.foldlM_cons, bind, Except.bind] at he2 ⊢
    simp only [he]
    exact he2

/-- A loop over a domain's values, then the rest. -/
theorem for_ {n d : String} {body : List Stmt} {dom : Domain} {r : Rep}
    (hd : c.prog.domain? d = some dom) (hr : dom.rep? = some r)
    (k : Loops c n r body dom.values env fun e => Runs c e ss Q) :
    Runs c env (.for_ n d body :: ss) Q := by
  obtain ⟨e, he, e2, he2, hq⟩ := loops_sound k
  refine ⟨e2, ?_, hq⟩
  simp only [exec, Core.step, hd, hr, Option.bind_some, bind, Except.bind] at he ⊢
  simp only [he, he2]

theorem cases_sound {v : Val} :
    ∀ {ks : List Case} {Q : Env → Prop}, Cases c env v ks Q → ∃ e, runCases c env v ks = .ok e ∧ Q e
  | [], _, h => h.elim
  | .mk name binds body :: ks, Q, h => by
    unfold Cases at h
    split at h
    · rename_i bs hb
      obtain ⟨e, he, hq⟩ := h
      exact ⟨e.trim env.locals.length, by simp [runCases, runCase, hb, he, bind, Except.bind], hq⟩
    · rename_i hb
      obtain ⟨e, he, hq⟩ := cases_sound h
      exact ⟨e, by simp [runCases, runCase, hb, he], hq⟩

/-- A `match` statement, then the rest. -/
theorem match_ {s : Expr} {ks : List Case} {v : Val} (hv : evalE c env s = .ok v)
    (k : Cases c env v ks fun e => Runs c e ss Q) : Runs c env (.match_ s ks :: ss) Q := by
  obtain ⟨e, he, e2, he2, hq⟩ := cases_sound k
  exact ⟨e2, by simp [exec, Core.step, hv, he, bind, Except.bind, he2], hq⟩

/-- A call of an action, then the rest. -/
theorem call {f : String} {args : List Expr} {vs : List Val} {sem : Sem}
    (hvs : evalEs c env args = .ok vs) (hf : c.sem? f = some sem)
    (k : SemRuns sem env vs fun r => Runs c { r.1 with locals := env.locals } ss Q) :
    Runs c env (.call f args :: ss) Q := by
  obtain ⟨⟨after, res⟩, hs, e, he, hq⟩ := k
  exact ⟨e, by simp [exec, Core.step, hvs, hf, hs, he, bind, Except.bind], hq⟩

end Runs

/-- A function's meaning, from its body's run: its arguments bound, its
body run, an action's state a value of the state's record, and its result
returned. -/
theorem Fn.semRuns {p : Prog} {before : Table} {f : Fn} {env inner : Env} {args : List Val}
    {P : Env × Option Val → Prop}
    (hlen : args.length = f.params.length)
    (hb : Ctx.bindParams { prog := p, fns := before, fn := f.name } { env with locals := [] } f.params args
      = .ok inner)
    (k : Runs { prog := p, fns := before, fn := f.name } inner f.body fun after =>
      (f.kind = .action →
        Ctx.conforms { prog := p, fns := before, fn := f.name } (.record p.state) after.state = true) ∧
      Returns { prog := p, fns := before, fn := f.name } after f.result
        fun r => P ({ after with locals := env.locals }, r)) :
    SemRuns (f.sem p before) env args P := by
  obtain ⟨after, he, hact, hret⟩ := k
  unfold Returns at hret
  cases hres : f.result with
  | none =>
    rw [hres] at hret
    refine ⟨_, ?_, hret⟩
    cases hk : f.kind <;>
      simp_all [Fn.sem, Ctx.conform, bind, Except.bind, pure, Except.pure]
  | some te =>
    obtain ⟨t, e⟩ := te
    rw [hres] at hret
    obtain ⟨v, hv, hcv, hp⟩ := hret
    refine ⟨_, ?_, hp⟩
    cases hk : f.kind <;>
      simp_all [Fn.sem, Ctx.conform, bind, Except.bind, pure, Except.pure]

/-- A call of a program's function, from its meaning's run, on a state and
an event that are values of their types. -/
theorem eval_eq {p : Prog} {fn : String} {state event : Val} {args : List Val} {sem : Sem} {o : Outcome}
    (hs : Ctx.conforms { prog := p, fns := fun _ => none, fn } (.record p.state) state = true)
    (he : Ctx.conforms { prog := p, fns := fun _ => none, fn } (.enum p.event) event = true)
    (ht : p.table fn = some sem)
    (k : SemRuns sem { state, event } args fun r => (⟨r.1.state, r.1.out, r.2⟩ : Outcome) = o) :
    eval p fn state event args = .ok o := by
  obtain ⟨⟨after, res⟩, hsem, hp⟩ := k
  simp [eval, hs, he, ht, hsem, bind, Except.bind, hp]

/-- A call of a program's function ends without a fault, from its
meaning's run, on a state and an event that are values of their types. -/
theorem eval_ok {p : Prog} {fn : String} {state event : Val} {args : List Val} {sem : Sem}
    (hs : Ctx.conforms { prog := p, fns := fun _ => none, fn } (.record p.state) state = true)
    (he : Ctx.conforms { prog := p, fns := fun _ => none, fn } (.enum p.event) event = true)
    (ht : p.table fn = some sem)
    (k : SemRuns sem { state, event } args fun _ => True) :
    ∃ o, eval p fn state event args = .ok o := by
  obtain ⟨⟨after, res⟩, hsem, _⟩ := k
  exact ⟨⟨after.state, after.out, res⟩, by simp [eval, hs, he, ht, hsem, bind, Except.bind]⟩

end UltrastateGraph.Core
