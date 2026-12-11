-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Check

/-!
Ghost state erased: from a program, its ghost updates; from a value, the
values of its records' ghost fields, each replaced by `Val.erased`; from an
environment and an outcome, the ghost state of each value they hold.

An erased record keeps its ghost fields' positions, each holding
`Val.erased`, which no operation outside a ghost update observes; its
other fields correspond one to one to the fields of generated code.
-/

namespace UltrastateGraph.Core

/-- The value an erased ghost field holds. -/
def Val.erased : Val := .opt none

mutual
/-- `v` with the value of each ghost field of each record in it erased;
`p` declares the records. -/
def Val.erase (p : Prog) : Val → Val
  | .record n vs => .record n (Val.eraseRecord p n vs)
  | .arr vs => .arr (Val.eraseAll p vs)
  | .seq cap vs => .seq cap (Val.eraseAll p vs)
  | .opt o => .opt (Val.eraseOpt p o)
  | .variant n vs => .variant n (Val.eraseAll p vs)
  | .bool b => .bool b
  | .int x r => .int x r

/-- The values of the fields of a record named `n`, with ghost state
erased. -/
def Val.eraseRecord (p : Prog) (n : String) (vs : List Val) : List Val :=
  match p.record? n with
  | some d => Val.eraseFields p d d.fields vs
  | none => Val.eraseAll p vs

/-- The values of a record's fields, of `fs` the fields of `d` still
unmatched, with ghost state erased: a ghost field's value replaced by
`Val.erased`; values past the declared fields erased in turn. -/
def Val.eraseFields (p : Prog) (d : RecDecl) : List (String × Ty) → List Val → List Val
  | (f, _) :: fs, v :: vs => (if d.isGhost f then Val.erased else Val.erase p v) :: Val.eraseFields p d fs vs
  | [], vs => Val.eraseAll p vs
  | _ :: _, [] => []

/-- Values with ghost state erased. -/
def Val.eraseAll (p : Prog) : List Val → List Val
  | [] => []
  | v :: vs => Val.erase p v :: Val.eraseAll p vs

/-- An optional value with ghost state erased. -/
def Val.eraseOpt (p : Prog) : Option Val → Option Val
  | none => none
  | some v => some (Val.erase p v)
end

/-- An environment with ghost state erased from every value it holds. -/
def Env.erase (p : Prog) (env : Env) : Env where
  state := env.state.erase p
  event := env.event.erase p
  locals := env.locals.map fun l => { l with val := l.val.erase p }
  out := env.out.map (·.erase p)

/-- An outcome with ghost state erased from every value it holds. -/
def Outcome.erase (p : Prog) (o : Outcome) : Outcome where
  state := o.state.erase p
  out := o.out.map (·.erase p)
  result := o.result.map (·.erase p)

mutual
/-- Statements without their ghost updates. -/
def Stmt.eraseAll : List Stmt → List Stmt
  | [] => []
  | .ghost _ :: ss => Stmt.eraseAll ss
  | .let_ n t m e :: ss => .let_ n t m e :: Stmt.eraseAll ss
  | .assign q e :: ss => .assign q e :: Stmt.eraseAll ss
  | .ite c yes no :: ss => .ite c (Stmt.eraseAll yes) (Stmt.eraseAll no) :: Stmt.eraseAll ss
  | .for_ n d body :: ss => .for_ n d (Stmt.eraseAll body) :: Stmt.eraseAll ss
  | .emit e :: ss => .emit e :: Stmt.eraseAll ss
  | .call f args :: ss => .call f args :: Stmt.eraseAll ss
  | .match_ s cases :: ss => .match_ s (Case.eraseAll cases) :: Stmt.eraseAll ss

/-- Cases whose bodies are without their ghost updates. -/
def Case.eraseAll : List Case → List Case
  | [] => []
  | .mk n binds body :: ks => .mk n binds (Stmt.eraseAll body) :: Case.eraseAll ks
end

/-- A function without its ghost updates. -/
def Fn.erase (f : Fn) : Fn :=
  { f with body := Stmt.eraseAll f.body }

/-- A program without its ghost updates. Its records keep their ghost
fields, which nothing it runs reads or assigns. -/
def Prog.erase (p : Prog) : Prog :=
  { p with fns := p.fns.map Fn.erase }

/-- Whether a fault stopped a ghost update. -/
def Fault.isGhost : Fault → Bool
  | .ghost _ => true
  | _ => false

/-- `r'` is `r` with ghost state erased by `e`: the same value erased, or
the same fault, unless `r` is a fault of a ghost update, which erasing
the update erases. -/
def Erased {α β : Type} (e : α → β) : Except Fault α → Except Fault β → Prop
  | .ok a, r' => r' = .ok (e a)
  | .error f, r' => f.isGhost = true ∨ r' = .error f

end UltrastateGraph.Core
