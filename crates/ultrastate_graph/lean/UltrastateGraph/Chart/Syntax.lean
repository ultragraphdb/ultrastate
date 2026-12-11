-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0

/-!
A chart: every construct of the notation (S0) as data. States, their
parents, entry and exit actions, initial transitions with actions, shallow
and deep history, transitions with one or more signals, targets entered
directly or through history, internal transitions, `pass`, and choices
after an optional action. Guards and actions are named; a core's are its
`Core` functions. A choice's last branch is `[else]` by construction.
-/

namespace UltrastateGraph.Chart

/-- What a state's history remembers. -/
inductive Memory where
  /-- The direct substate last entered. -/
  | shallow
  /-- The leaf last entered. -/
  | deep
  deriving Repr, DecidableEq, Inhabited

mutual
/-- What a state does with a signal it names. -/
inductive Outcome where
  /-- `-> target / action;`, or `-> target history / action;`. -/
  | go (target : String) (history : Bool) (action : Option String)
  /-- `/ action;` or `;`: an internal transition. -/
  | stay (action : Option String)
  /-- `pass;`: the event left to the parent. -/
  | pass
  /-- `/ action { [g] … [else] … }`: the action, then the branches in order. -/
  | choice (action : Option String) (branches : Branches)

/-- A choice's branches in evaluation order, `[else]` last. -/
inductive Branches where
  /-- `[guard] outcome`, then the rest. -/
  | guard (guard : String) (outcome : Outcome) (rest : Branches)
  /-- `[else] outcome`. -/
  | else_ (outcome : Outcome)
end

deriving instance Repr for Outcome, Branches
deriving instance DecidableEq for Outcome

/-- `SIG, SIG2 outcome`: the signals a state names in one item, and what it
does with them. -/
structure Handler where
  signals : List String
  outcome : Outcome
  deriving Repr, DecidableEq

/-- `initial -> target / action;`. -/
structure Initial where
  target : String
  action : Option String := none
  deriving Repr, DecidableEq

/-- `history shallow -> default;` or `history deep -> default;`. -/
structure History where
  memory : Memory
  default : String
  deriving Repr, DecidableEq

/-- A state and its items, in the notation's order. -/
structure StateDecl where
  name : String
  parent : Option String := none
  entry : Option String := none
  exit : Option String := none
  initial : Option Initial := none
  history : Option History := none
  handlers : List Handler := []
  deriving Repr, DecidableEq

/-- A chart: its name, its initial transition, and its states in
declaration order. -/
structure Chart where
  name : String
  initial : Initial
  states : List StateDecl
  deriving Repr, DecidableEq

/-- Whether `n` is an identifier: an ASCII letter or `_`, then ASCII
letters, digits and `_`. -/
def isIdent (n : String) : Bool :=
  match n.toList with
  | [] => false
  | c :: cs => (c.isAlpha || c == '_') && cs.all fun c => c.isAlphanum || c == '_'

/-- The words of the notation, which no name may be. -/
def words : List String := ["entry", "exit", "initial", "history", "shallow", "deep", "else", "pass"]

end UltrastateGraph.Chart
