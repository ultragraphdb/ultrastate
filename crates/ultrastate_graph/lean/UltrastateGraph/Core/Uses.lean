-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Syntax

/-!
What a function reads of the event and whom it calls: `Prog.readsEvent`
tells whether a function, or a function it calls, names `event`.
-/

namespace UltrastateGraph.Core

/-- What a piece of a program names: `event`, or a call of a function. -/
inductive Use where
  | event
  | call (fn : String)
  deriving Repr, DecidableEq

mutual
/-- What an expression names. -/
def Expr.uses : Expr → List Use
  | .event => [.event]
  | .bool _ | .num _ _ | .var _ | .state | .none_ _ | .empty _ _ => []
  | .field e _ | .not e | .some_ e | .fill e _ | .widen e _ | .narrow e _ | .len e | .last e => e.uses
  | .index a b | .bin _ a b | .push a b | .take a b | .drop a b | .append a b => a.uses ++ b.uses
  | .ite a b c | .set a b c => a.uses ++ b.uses ++ c.uses
  | .record _ args | .variant _ _ args => Expr.usesAll args
  | .call f args => .call f :: Expr.usesAll args
  | .match_ s arms => s.uses ++ Arm.usesAll arms

/-- What expressions name. -/
def Expr.usesAll : List Expr → List Use
  | [] => []
  | e :: es => e.uses ++ Expr.usesAll es

/-- What arms' bodies name. -/
def Arm.usesAll : List Arm → List Use
  | [] => []
  | .mk _ _ e :: as => e.uses ++ Arm.usesAll as
end

/-- What a place's indexes name. -/
def Place.uses : Place → List Use
  | .var _ | .state => []
  | .field p _ => p.uses
  | .index p i => p.uses ++ i.uses

mutual
/-- What a statement names. -/
def Stmt.uses : Stmt → List Use
  | .let_ _ _ _ e | .emit e => e.uses
  | .assign p e => p.uses ++ e.uses
  | .ite c yes no => c.uses ++ Stmt.usesAll yes ++ Stmt.usesAll no
  | .for_ _ _ body | .ghost body => Stmt.usesAll body
  | .call f args => .call f :: Expr.usesAll args
  | .match_ s cases => s.uses ++ Case.usesAll cases

/-- What statements name. -/
def Stmt.usesAll : List Stmt → List Use
  | [] => []
  | s :: ss => s.uses ++ Stmt.usesAll ss

/-- What cases' bodies name. -/
def Case.usesAll : List Case → List Use
  | [] => []
  | .mk _ _ body :: ks => Stmt.usesAll body ++ Case.usesAll ks
end

/-- What a function's body and result name. -/
def Fn.uses (f : Fn) : List Use :=
  Stmt.usesAll f.body ++ (f.result.map (·.2.uses)).getD []

/-- Whether function `fn` names `event`, or calls a function that does,
looking at most `k` calls deep. -/
def Prog.readsEventFrom (p : Prog) : Nat → String → Bool
  | 0, _ => false
  | k + 1, fn =>
    match p.fn? fn with
    | some f => f.uses.any fun
      | .event => true
      | .call g => p.readsEventFrom k g
    | none => false

/-- Whether function `fn` names `event`, or calls a function that does. A
function calls only functions before it, so as many calls deep as there are
functions is every call. -/
def Prog.readsEvent (p : Prog) (fn : String) : Bool :=
  p.readsEventFrom (p.fns.length + 1) fn

end UltrastateGraph.Core
