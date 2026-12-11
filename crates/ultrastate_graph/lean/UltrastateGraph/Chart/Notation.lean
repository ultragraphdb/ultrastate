-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Syntax

/-!
`chart! { … }`: the notation's grammar (S0) as a Lean term. A chart
expands to the `Chart` of `Syntax.lean` it writes, constructor by
constructor, so a chart written in it is the same term as one written as
data.

```
chart! {
  machine Light;
  initial -> off;
  state off { Switch -> on history; }
  state on {
    entry / lit;
    exit / dark;
    initial -> dim;
    history shallow -> bright;
    Switch -> off;
  }
  state dim : on { entry / dimmed; Turn -> bright; }
  state bright : on { entry / full; Turn, Tap -> dim; }
}
```

The header names the machine only: `machine Name;`. Its context, event
and signal types are Rust's, and `Chart` has no place for them.

A name is one Lean identifier. A name that is a Lean keyword (`if`, `do`,
`fun`, `at`, `from`, `in`, `match`, `then`, `where`, …) is written in
guillemets, `«if»`, and stands for `if`. Lean comments, `--` and `/- -/`,
take the place of Rust's.

The expansion refuses:
* a name that is one of `words`, or that is a dotted Lean identifier;
* a choice that does not end in `[else]`, or that has a branch after it;
* a state's items out of the order `entry`, `exit`, `initial`, `history`,
  transitions, or one of the first four twice;
* a history whose memory is neither `shallow` nor `deep`.
-/

namespace UltrastateGraph.Chart

/-! ### Syntax

The notation's words are no Lean keywords: each is an identifier the
rules match by its text, and a category whose rules start with one reads
an identifier both ways (`behavior := both`). `entry / a;`, `exit / a;`
and `initial -> t;` also read as a transition of a signal of that name;
their own rules take priority. -/

/-- What a state does with the signals of an item, or what a branch of a
choice does. -/
declare_syntax_cat chart_outcome (behavior := both)
/-- A branch of a choice: `[guard] outcome` or `[else] outcome`. -/
declare_syntax_cat chart_branch
/-- An item of a state. -/
declare_syntax_cat chart_item (behavior := both)

/-- `-> target;`, `-> target history;`, each with an optional `/ action`
before the `;`. -/
syntax (name := oGo) " -> " ident (&"history")? (" / " ident)? ";" : chart_outcome
/-- `/ action;`: an internal transition with an action. -/
syntax (name := oStay) " / " ident ";" : chart_outcome
/-- `;`: an internal transition doing nothing. -/
syntax (name := oNone) ";" : chart_outcome
/-- `pass;`: the event left to the parent. -/
syntax (name := oPass) &"pass" ";" : chart_outcome
/-- `{ [g] outcome … [else] outcome }`, with an optional `/ action` before
the block. -/
syntax (name := oChoice) (" / " ident)? " { " chart_branch* " }" : chart_outcome

/-- `[guard] outcome`. -/
syntax (name := bGuard) "[" ident "] " chart_outcome : chart_branch
/-- `[else] outcome`. -/
syntax (name := bElse) "[" "else" "] " chart_outcome : chart_branch

/-- `entry / action;`. -/
syntax (name := iEntry) (priority := high) &"entry" " / " ident ";" : chart_item
/-- `exit / action;`. -/
syntax (name := iExit) (priority := high) &"exit" " / " ident ";" : chart_item
/-- `initial -> target;`, with an optional `/ action` before the `;`. -/
syntax (name := iInitial) (priority := high) &"initial" " -> " ident (" / " ident)? ";" : chart_item
/-- `history shallow -> default;` or `history deep -> default;`. -/
syntax (name := iHistory) &"history" ident " -> " ident ";" : chart_item
/-- `SIG, SIG2 outcome`. -/
syntax (name := iHandler) ident,+ chart_outcome : chart_item

/-- `state name { … }` or `state name : parent { … }`. -/
syntax chartState := &"state" ident (" : " ident)? " { " chart_item* " }"

/-- A chart: its machine's name, its initial transition, its states. -/
syntax (name := chartTerm) "chart! " " { " &"machine" ident ";" &"initial" " -> " ident (" / " ident)? ";"
  chartState* " }" : term

/-! ### Expansion -/

/-- The name an identifier writes; refused at the identifier if it is one
of `words`, dotted, or no identifier of ASCII letters, digits and `_`. -/
def nameOf (id : Lean.Syntax) : Lean.MacroM String :=
  match id.getId.eraseMacroScopes with
  | .str .anonymous n =>
    if words.contains n then
      Lean.Macro.throwErrorAt id s!"`{n}` is one of the notation's words"
    else if !isIdent n then Lean.Macro.throwErrorAt id s!"`{n}` is no identifier"
    else pure n
  | n => Lean.Macro.throwErrorAt id s!"`{n}` is no name; a name is one identifier, without `.`"

/-- A name as a Lean term. -/
def nameTerm (id : Lean.Syntax) : Lean.MacroM Lean.Term := do
  pure (Lean.quote (← nameOf id))

/-- The action of an optional `/ action`: `none`, or `some "action"`. -/
def actionOf (opt : Lean.Syntax) : Lean.MacroM Lean.Term := do
  if opt.getNumArgs == 0 then `(none) else `(some $(← nameTerm opt[1]))

/-- The initial transition `-> target` with an optional `/ action`. -/
def initialOf (target opt : Lean.Syntax) : Lean.MacroM Lean.Term := do
  `(({ target := $(← nameTerm target), action := $(← actionOf opt) } : Initial))

/-- A list of terms as a Lean list. -/
def listTerm (xs : Array Lean.Term) : Lean.MacroM Lean.Term :=
  `([$xs,*])

mutual
/-- An outcome; `st` and `sig` name the state and the item's first signal
in a refusal. -/
partial def expOutcome (st sig : String) (stx : Lean.Syntax) : Lean.MacroM Lean.Term := do
  let k := stx.getKind
  if k == ``oGo then
    let history : Lean.Term ← if stx[2].getNumArgs == 0 then `(false) else `(true)
    `(Outcome.go $(← nameTerm stx[1]) $history $(← actionOf stx[3]))
  else if k == ``oStay then `(Outcome.stay (some $(← nameTerm stx[1])))
  else if k == ``oNone then `(Outcome.stay none)
  else if k == ``oPass then `(Outcome.pass)
  else if k == ``oChoice then
    `(Outcome.choice $(← actionOf stx[0]) $(← expBranches st sig stx stx[2].getArgs.toList))
  else Lean.Macro.throwUnsupported

/-- The branches of the choice `at_`, in order; refused unless the last,
and only the last, is `[else]`. -/
partial def expBranches (st sig : String) (at_ : Lean.Syntax) :
    List Lean.Syntax → Lean.MacroM Lean.Term
  | [b] =>
    if b.getKind == ``bElse then do `(Branches.else_ $(← expOutcome st sig b[3]))
    else expGuard st sig at_ b []
  | b :: rest =>
    if b.getKind == ``bElse then refuse
    else expGuard st sig at_ b rest
  | [] => refuse
where
  /-- The refusal of a choice that does not end in its one `[else]`. -/
  refuse : Lean.MacroM Lean.Term :=
    Lean.Macro.throwErrorAt at_ s!"a choice ends in `[else]`: state `{st}`, signal `{sig}`"

/-- The guarded branch `b`, then the branches `rest`. -/
partial def expGuard (st sig : String) (at_ b : Lean.Syntax) (rest : List Lean.Syntax) :
    Lean.MacroM Lean.Term := do
  `(Branches.guard $(← nameTerm b[1]) $(← expOutcome st sig b[3]) $(← expBranches st sig at_ rest))
end

/-- The place of an item in a state's order: `entry`, `exit`, `initial`,
`history`, then the transitions. -/
def rankOf (k : Lean.SyntaxNodeKind) : Nat :=
  if k == ``iEntry then 1 else if k == ``iExit then 2
  else if k == ``iInitial then 3 else if k == ``iHistory then 4 else 5

/-- The items of a state, collected into the fields of its `StateDecl`. -/
structure Items where
  entry : Option Lean.Term := none
  exit : Option Lean.Term := none
  initial : Option Lean.Term := none
  history : Option Lean.Term := none
  handlers : Array Lean.Term := #[]

/-- An optional term as a Lean `Option`. -/
def optTerm : Option Lean.Term → Lean.MacroM Lean.Term
  | none => `(none)
  | some t => `(some $t)

/-- The memory a history names, or a refusal at it. -/
def memoryOf (id : Lean.Syntax) : Lean.MacroM Lean.Term :=
  match id.getId.eraseMacroScopes.toString (escape := false) with
  | "shallow" => `(Memory.shallow)
  | "deep" => `(Memory.deep)
  | m => Lean.Macro.throwErrorAt id s!"a history is `shallow` or `deep`, not `{m}`"

/-- A state; its items stand in their order, each of the first four at
most once. -/
def expState (stx : Lean.Syntax) : Lean.MacroM Lean.Term := do
  let st ← nameOf stx[1]
  let parent ← if stx[2].getNumArgs == 0 then `(none) else `(some $(← nameTerm stx[2][1]))
  let mut its : Items := {}
  let mut last := 0
  for it in stx[4].getArgs do
    let k := it.getKind
    let r := rankOf k
    if r < last || (r == last && r != 5) then
      Lean.Macro.throwErrorAt it
        s!"state `{st}`: its items stand in the order `entry`, `exit`, `initial`, `history`, transitions, each of the first four at most once"
    last := r
    if k == ``iEntry then its := { its with entry := some (← nameTerm it[2]) }
    else if k == ``iExit then its := { its with exit := some (← nameTerm it[2]) }
    else if k == ``iInitial then its := { its with initial := some (← initialOf it[2] it[3]) }
    else if k == ``iHistory then
      let h ← `(({ memory := $(← memoryOf it[1]), default := $(← nameTerm it[3]) } : History))
      its := { its with history := some h }
    else if k == ``iHandler then
      let sigs ← it[0].getSepArgs.mapM nameOf
      let out ← expOutcome st (sigs[0]?.getD "") it[1]
      let h ← `(Handler.mk $(← listTerm (sigs.map Lean.quote)) $out)
      its := { its with handlers := its.handlers.push h }
    else Lean.Macro.throwUnsupported
  `(({ name := $(Lean.quote st), parent := $parent, entry := $(← optTerm its.entry),
       exit := $(← optTerm its.exit), initial := $(← optTerm its.initial),
       history := $(← optTerm its.history), handlers := $(← listTerm its.handlers) } : StateDecl))

/-- `chart! { … }` expands to the `Chart` it writes. -/
@[macro chartTerm] def expandChart : Lean.Macro := fun stx => do
  let states ← stx[10].getArgs.mapM expState
  `(({ name := $(← nameTerm stx[3]), initial := $(← initialOf stx[7] stx[8]),
       states := $(← listTerm states) } : Chart))

end UltrastateGraph.Chart
