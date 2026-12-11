-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Check
import UltrastateGraph.Chart.Machine
import UltrastateGraph.Emit.Module

/-!
The printer of a machine: its program's module (`Module.lean`), then its
chart as Rust.

* `GRAPH`: the chart's rows, built by `ultrastate_graph`'s `Graph` builder
  in the order `statechart!` builds them, so that a row's index, its label
  and its counter are the runtime's; `ROWS`, `STATES` and `SIGNALS`;
* `COVER`: `ultrastate_graph`'s counters, which count only with that
  crate's feature `cover` and not under `--cfg ultrastate_explore`;
* `Leaf`: an enum of the chart's leaves; for each state with history, an
  enum of what it can remember (`Chart.candidates`);
* the configuration, a struct named after the chart: the leaf, and for each
  state with history what it remembers, or `None`;
* `start`, the chart's start steps, and `dispatch`, the flat tree of each
  leaf and signal (`Chart.flatten`) as one `match` on both: actions before
  choices, guards as `if`s, each outcome's steps as calls of its actions,
  a landing through history as a `match` on what the target remembers,
  then what the states with history come to remember and the new leaf.
  Each returns the outcome's row in `GRAPH` as a `Tran`.

A state entered counts its row, an initial transition its row, a history
followed with nothing remembered its row, an outcome that ends the event or
passes it its row, and a signal no state handles the pair of the leaf and
the signal, as `ultrastate_graph`'s runtime counts them. Guards and
actions are the program's functions, called on `state`; each takes the
event and the outbox only if its function does (`takesEvent`,
`takesOutbox`). The chart's items allocate nothing and hold no construct
that panics at run time; `GRAPH`'s `checked()` stops the build, in a
`const`, on a chart that breaks the notation's rules.
-/

namespace UltrastateGraph.Emit

open UltrastateGraph.Core
open UltrastateGraph.Chart

/-! ### The graph -/

/-- What a row of `GRAPH` stands for, as the printer looks rows up: a
state, a state's initial transition (the chart's own for `""`), a state's
history, an outcome, or a row no step looks up. -/
inductive RowKey where
  | state (name : String)
  | initial (state : String)
  | history (state : String)
  | outcome (tran : Tran)
  | other
  deriving DecidableEq, Repr

/-- `s` as a Rust string literal; names are identifiers, so nothing needs
escaping. -/
def quote (s : String) : String := "\"" ++ s ++ "\""

/-- An outcome as a row records it: its `ultrastate_graph::Outcome`, its
target and its action, each empty for none. -/
def outcomeRow : Chart.Outcome → String × String × String
  | .go t false a => ("Target", t, a.getD "")
  | .go t true a => ("History", t, a.getD "")
  | .stay a => ("Internal", "", a.getD "")
  | .pass => ("Pass", "", "")
  | .choice a _ => ("Choice", "", a.getD "")

/-- A branch's builder call at nesting `depth`. -/
def branchCall (g : String) (o : Chart.Outcome) (depth : Nat) : String :=
  let (k, t, a) := outcomeRow o
  s!".branch({quote g}, ultrastate_graph::Outcome::{k}, {quote t}, {quote a}, {depth})"

mutual
/-- The rows of a branch `[g] o` of state `s`'s item on `sig`, reached
through guards `gs`: the branch, then, for a choice, its branches. -/
def branchRows (s sig : String) (gs : List String) (depth : Nat) (g : String) :
    Chart.Outcome → List (String × RowKey)
  | .choice a bs =>
    (branchCall g (.choice a bs) depth, .other) :: branchesRows s sig (gs ++ [g]) (depth + 1) bs
  | o => [(branchCall g o depth, .outcome ⟨s, sig, gs ++ [g]⟩)]

/-- The rows of a choice's branches, in order. -/
def branchesRows (s sig : String) (gs : List String) (depth : Nat) :
    Branches → List (String × RowKey)
  | .guard g o rest => branchRows s sig gs depth g o ++ branchesRows s sig gs depth rest
  | .else_ o => branchRows s sig gs depth "else" o
end

/-- The rows of a state's item: its `on` row, then a choice's branches. -/
def handlerRows (s : String) (h : Handler) : List (String × RowKey) :=
  let sig := h.signals.headD ""
  let (k, t, a) := outcomeRow h.outcome
  let triggers := ", ".intercalate (h.signals.map quote)
  let on := s!".on(&[{triggers}], ultrastate_graph::Outcome::{k}, {quote t}, {quote a})"
  match h.outcome with
  | .choice _ bs => (on, .other) :: branchesRows s sig [] 1 bs
  | _ => [(on, .outcome ⟨s, sig, []⟩)]

/-- The rows of a state: the state, its entry, exit, initial transition and
history, then its items. -/
def stateRows (d : StateDecl) : List (String × RowKey) :=
  [(s!".place({quote d.name}, {quote (d.parent.getD "")})", .state d.name)] ++
  (d.entry.toList.map fun a => (s!".edge(ultrastate_graph::Kind::Entry, {quote a})", .other)) ++
  (d.exit.toList.map fun a => (s!".edge(ultrastate_graph::Kind::Exit, {quote a})", .other)) ++
  (d.initial.toList.map fun i =>
    (s!".begin({quote i.target}, {quote (i.action.getD "")})", .initial d.name)) ++
  (d.history.toList.map fun h =>
    let m := match h.memory with
      | .shallow => "Shallow"
      | .deep => "Deep"
    (s!".recall(ultrastate_graph::Memory::{m}, {quote h.default})", .history d.name)) ++
  d.handlers.flatMap (handlerRows d.name)

/-- The rows of `GRAPH`, in the order `statechart!` builds them: the
chart's initial transition, then each state's rows. -/
def _root_.UltrastateGraph.Chart.Chart.graphRows (c : Chart) : List (String × RowKey) :=
  (s!".top({quote c.initial.target}, {quote (c.initial.action.getD "")})", .initial "") ::
    c.states.flatMap stateRows

/-! ### Names -/

/-- What the printer needs of a machine: its program with ghost updates
erased, its chart, the keys of its rows, and its signals. -/
structure MCtx where
  prog : Prog
  chart : Chart
  rows : List RowKey
  signals : List String

/-- The Rust name of a state as a variant of `Leaf` or of a memory enum. -/
def stateVariant (s : String) : String := upper s

/-- The enum of what state `h`'s history remembers. -/
def memoryType (h : String) : String := upper h ++ "Memory"

/-- The configuration's field of what state `h` remembers. -/
def memoryField (h : String) : String := lower (h ++ "Memory")

/-- The states of a chart that declare history, in declaration order. -/
def historyStates (c : Chart) : List String :=
  c.states.filterMap fun d => d.history.map fun _ => d.name

/-- The leaves of a chart, in declaration order. -/
def leaves (c : Chart) : List String :=
  c.states.filterMap fun d => if c.isLeaf d.name then some d.name else none

/-- The row standing for `k`. -/
def MCtx.row (x : MCtx) (k : RowKey) : M Nat :=
  match x.rows.findIdx? (· == k) with
  | some i => pure i
  | none => .error s!"no row of `GRAPH` for {repr k}"

/-- The module-level items a machine's module adds, which no declaration
may be printed as: a domain's constructor would clash with a constant. -/
def machineItemNames : List String := ["ROWS", "STATES", "SIGNALS", "GRAPH", "COVER"]

/-- Whether the machine's Rust names are distinct where Rust needs them
distinct, and clash with none of its program's; the refusal names the
clash. -/
def checkMachineNames (p : Prog) (c : Chart) : M Unit := do
  let types := typeNames p ++ [("`Tran`", "Tran"), ("the leaves' enumeration", "Leaf"),
    (s!"chart `{c.name}`", upper c.name)] ++
    (historyStates c).map fun h => (s!"what state `{h}` remembers", memoryType h)
  refuseClash "" types
  refuseTaken "" (preludeNames ++ machineItemNames) types
  let leafNames := (leaves c).map fun s => (s!"leaf `{s}`", stateVariant s)
  refuseClash "" leafNames
  refuseTaken "" unescapable leafNames
  for h in historyStates c do
    let remembered := (c.candidates h).map fun s => (s!"state `{s}`", stateVariant s)
    refuseClash s!"what state `{h}` remembers: " remembered
    refuseTaken s!"what state `{h}` remembers: " unescapable remembered
  let methods := [("`leaf`", "leaf"), ("`start`", "start"), ("`dispatch`", "dispatch")] ++
    (historyStates c).map fun h => (s!"what state `{h}` remembers", memoryField h)
  refuseClash s!"the members of `{upper c.name}`: " methods

/-! ### Steps -/

/-- A guard or an action called on `state`, with the event and the outbox
if its function takes them. -/
def MCtx.call (x : MCtx) (f : String) : M String := do
  match x.prog.fn? f with
  | none => .error s!"no function `{f}`"
  | some g =>
    let args := (if takesEvent x.prog f then ["event"] else []) ++
      (if g.kind == .action && takesOutbox x.prog f then ["outbox"] else [])
    pure s!"state.{lower f}({", ".intercalate args})"

/-- An action's call as a statement. -/
def MCtx.act (x : MCtx) (ind a : String) : M String := do
  let call ← x.call a
  match (x.prog.fn? a).bind (·.result) with
  | some (t, _) => pure s!"{ind}let _: {t.rust} = {call};"
  | none => pure s!"{ind}{call};"

/-- An optional action's call. -/
def MCtx.actOpt (x : MCtx) (ind : String) : Option String → M (List String)
  | some a => do pure [← x.act ind a]
  | none => pure []

/-- A counter of row `k` taken. -/
def MCtx.hit (x : MCtx) (ind : String) (k : RowKey) : M String := do
  pure s!"{ind}COVER.hit({← x.row k});"

/-- The lines of one step: a state exited, entered (its row counted), or
settled by its initial transition (its row counted), with its action; or
a transition's action. -/
def MCtx.step (x : MCtx) (ind : String) : Step → M (List String)
  | .exit _ a => x.actOpt ind a
  | .enter s a => do pure ((← x.hit ind (.state s)) :: (← x.actOpt ind a))
  | .begin s a => do pure ((← x.hit ind (.initial s)) :: (← x.actOpt ind a))
  | .act a => do pure [← x.act ind a]

/-- The lines of steps, in order. -/
def MCtx.steps (x : MCtx) (ind : String) (ss : List Step) : M (List String) := do
  pure (← ss.mapM (x.step ind)).flatten

/-- What a state with history comes to remember, as an assignment. -/
def MCtx.write (x : MCtx) (ind : String) (w : String × String) : M String := do
  let (h, v) := w
  if !(x.chart.candidates h).contains v then
    .error s!"state `{h}` would remember `{v}`, which its history cannot hold"
  pure s!"{ind}self.{memoryField h} = Some({memoryType h}::{stateVariant v});"

/-- The lines of a rest: its steps, what the states with history above
its leaf come to remember, then the leaf. -/
def MCtx.rest (x : MCtx) (ind : String) (r : Rest) : M (List String) := do
  let (ss, leaf, ws) := r
  if !x.chart.isLeaf leaf then .error s!"a transition comes to rest at `{leaf}`, which is no leaf"
  pure ((← x.steps ind ss) ++ (← ws.mapM (x.write ind)) ++ [s!"{ind}self.leaf = Leaf::{stateVariant leaf};"])

/-- The lines of a landing: its rest, or a `match` on what the target
remembers, one arm for each thing it can remember and one, counting the
history's row, for nothing. -/
def MCtx.land (x : MCtx) (ind : String) : Land → M (List String)
  | .fixed r => x.rest ind r
  | .recall t d cases => do
    let inner := ind ++ tab ++ tab
    let arms ← cases.mapM fun (m, r) => do
      pure (s!"{ind}{tab}Some({memoryType t}::{stateVariant m}) => \{" :: (← x.rest inner r) ++ [s!"{ind}{tab}}"])
    let none := s!"{ind}{tab}None => \{" :: (← x.hit inner (.history t)) :: (← x.rest inner d) ++ [s!"{ind}{tab}}"]
    pure (s!"{ind}match self.{memoryField t} \{" :: arms.flatten ++ none ++ [s!"{ind}}"])

/-- The tail of an arm that ends with outcome `t`. -/
def MCtx.ended (x : MCtx) (ind : String) (t : Tran) : M String := do
  pure s!"{ind}Some(Tran::at({← x.row (.outcome t)}))"

/-- The lines of a flat tree from the leaf of number `leaf` on the signal
of index `sig`, as a block's statements and its value. -/
def MCtx.flat (x : MCtx) (ind : String) (leaf sig : Nat) : Flat → M (List String)
  | .unhandled => pure [s!"{ind}missed({leaf}, {sig})"]
  | .act a next => do pure ((← x.act ind a) :: (← x.flat ind leaf sig next))
  | .test g yes no => do
    let head := s!"{ind}if {← x.call g} \{"
    let y ← x.flat (ind ++ tab) leaf sig yes
    match no with
    | .test .. =>
      let n ← x.flat ind leaf sig no
      match n with
      | first :: rest => pure (head :: y ++ (s!"{ind}} else {first.drop ind.length}" :: rest))
      | [] => .error "an empty `else`"
    | _ =>
      let n ← x.flat (ind ++ tab) leaf sig no
      pure (head :: y ++ [s!"{ind}} else \{"] ++ n ++ [s!"{ind}}"])
  | .stay t a => do
    pure ((← x.hit ind (.outcome t)) :: (← x.actOpt ind a) ++ [← x.ended ind t])
  | .pass t next => do pure ((← x.hit ind (.outcome t)) :: (← x.flat ind leaf sig next))
  | .move t ss land => do
    pure ((← x.hit ind (.outcome t)) :: (← x.steps ind ss) ++ (← x.land ind land) ++ [← x.ended ind t])

/-- The actions a step runs. -/
def _root_.UltrastateGraph.Chart.Step.actions (s : Step) : List String := s.action.toList

/-- The actions a rest runs. -/
def restActions (r : Rest) : List String := r.1.flatMap Step.actions

/-- The guards and actions a flat tree calls. -/
def _root_.UltrastateGraph.Chart.Flat.calls : Flat → List String
  | .unhandled => []
  | .act a next => a :: next.calls
  | .test g yes no => g :: yes.calls ++ no.calls
  | .stay _ a => a.toList
  | .pass _ next => next.calls
  | .move _ ss land => ss.flatMap Step.actions ++ match land with
    | .fixed r => restActions r
    | .recall _ d cases => restActions d ++ cases.flatMap (restActions ·.2)

/-! ### The machine -/

/-- The pattern of a variant of the event. -/
def signalPattern (p : Prog) (sig : String) : String :=
  let fields := ((p.enum? p.event).bind fun e => e.variants.find? (·.name == sig)).map (·.fields)
  match fields with
  | some (_ :: _) => s!"{upper p.event}::{upper sig} \{ .. }"
  | _ => s!"{upper p.event}::{upper sig}"

/-- The arms of `dispatch`: one for each leaf and signal. -/
def MCtx.arms (x : MCtx) (ind : String) : M (List String) := do
  let c := x.chart
  let arms ← (c.states.zipIdx.filter (c.isLeaf ·.1.name)).mapM fun (d, leaf) => do
    let perSignal ← x.signals.zipIdx.mapM fun (sig, i) => do
      let pat := s!"(Leaf::{stateVariant d.name}, {signalPattern x.prog sig})"
      let body ← x.flat (ind ++ tab) leaf i (c.flatten d.name sig)
      match body with
      | [one] => pure [s!"{ind}{pat} => {one.drop (ind.length + tab.length)},"]
      | _ => pure (s!"{ind}{pat} => \{" :: body ++ [s!"{ind}}"])
    pure perSignal.flatten
  pure arms.flatten

/-- `#[expect(clippy::too_many_lines)]` for a function whose body, between
its braces, is `inner`: Clippy counts those lines, and refuses more than
70. -/
def tooManyLines (ind : String) (inner : List String) (why : String) : List String :=
  if inner.length > 70 then [s!"{ind}#[expect(clippy::too_many_lines, reason = \"{why}\")]"] else []

/-- A parameter named `n`, with a leading `_` if the body does not use it. -/
def param (used : Bool) (n ty : String) : String :=
  s!"{if used then "" else "_"}{n}: {ty}"

/-- The items of a machine's chart, after its program's: `GRAPH` and its
sizes, the counters, the leaves, what each history remembers, and the
configuration with `start` and `dispatch`. -/
def machineItems (p : Prog) (m : Machine) : M (List (List String)) := do
  let c := m.chart
  checkMachineNames p c
  let graph := c.graphRows
  let x : MCtx := { prog := p, chart := c, rows := graph.map (·.2), signals := m.signals }
  let name := upper c.name
  let stateTy := upper p.state
  let eventTy := if byValue p (.enum p.event) then upper p.event else "&" ++ upper p.event
  let hs := historyStates c
  let sizes :=
    [["/// The rows of the chart's graph.", s!"pub const ROWS: usize = {graph.length};"],
     ["/// The chart's states.", s!"pub const STATES: usize = {c.states.length};"],
     ["/// The chart's signals: the variants of the event.",
      s!"pub const SIGNALS: usize = {x.signals.length};"],
     ["/// The names of the signals, by index.",
      s!"const SIGNAL_NAMES: [&str; SIGNALS] = [{", ".intercalate (x.signals.map quote)}];"],
     ["/// The name of the signal of index `index`, or empty.",
      "fn signal_name(index: usize) -> &'static str {",
      s!"{tab}SIGNAL_NAMES.get(index).copied().unwrap_or(\"\")",
      "}"]]
  let graphItem :=
    [s!"/// Chart `{c.name}` as data: its rows in the order `statechart!` builds them, every",
     "/// name resolved, the notation's rules kept. A `Tran` is the index of its row.",
     "pub const GRAPH: ultrastate_graph::Graph<ROWS> = ultrastate_graph::Graph::new()"] ++
    graph.map (tab ++ ·.1) ++ [s!"{tab}.checked();"]
  let cover :=
    ["/// What a run took of the chart: every state entered, every outcome taken, every",
     "/// signal no state handled. Counted only with `ultrastate_graph`'s feature `cover`,",
     "/// and not under `--cfg ultrastate_explore`.",
     "pub static COVER: ultrastate_graph::Cover<ROWS, { STATES * SIGNALS }> =",
     s!"{tab}ultrastate_graph::Cover::new(signal_name);"]
  let missed :=
    ["/// No state handled the signal of index `signal` in the leaf of number `leaf`: counted,",
     "/// and no outcome.",
     "fn missed(leaf: u8, signal: usize) -> Option<Tran> {",
     s!"{tab}COVER.miss(leaf, signal, SIGNALS);",
     s!"{tab}None",
     "}"]
  let reexport := ["pub use ultrastate_graph::Tran;"]
  let nameFn (ss : List String) : List String :=
    [s!"{tab}/// The state's name in chart `{c.name}`.",
     s!"{tab}#[must_use]",
     s!"{tab}pub const fn name(self) -> &'static str \{",
     s!"{tab}{tab}match self \{"] ++
    ss.map (fun s => s!"{tab}{tab}{tab}Self::{stateVariant s} => {quote s},") ++
    [s!"{tab}{tab}}", s!"{tab}}"]
  let stateEnum (ty doc : String) (ss : List String) : List String :=
    [doc, "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]", s!"pub enum {ty} \{"] ++
    ss.flatMap (fun s => [s!"{tab}/// State `{s}`.", s!"{tab}{stateVariant s},"]) ++
    ["}", "", s!"impl {ty} \{"] ++ nameFn ss ++ ["}"]
  let leafEnum := stateEnum "Leaf" s!"/// The leaves of chart `{c.name}`, in declaration order." (leaves c)
  let memoryEnums := hs.map fun h =>
    let what := match (c.decl? h).bind (·.history) with
      | some ⟨.deep, _⟩ => "the leaf below it last entered (deep history)"
      | _ => "the direct substate last entered (shallow history)"
    stateEnum (memoryType h) s!"/// What state `{h}` remembers: {what}." (c.candidates h)
  -- `start`: the chart's initial transition counted, then its steps.
  let (startSs, startLeaf) := c.startSteps
  if !c.isLeaf startLeaf then .error s!"the chart starts at `{startLeaf}`, which is no leaf"
  let startWrites := c.writes startLeaf
  let i2 := tab ++ tab
  let startBody := s!"{i2}COVER.hit(0);" :: (← x.steps i2 startSs)
  let memInit ← hs.mapM fun h => do
    match startWrites.lookup h with
    | some v =>
      if !(c.candidates h).contains v then .error s!"state `{h}` would remember `{v}`"
      pure s!"{i2}{tab}{memoryField h}: Some({memoryType h}::{stateVariant v}),"
    | none => pure s!"{i2}{tab}{memoryField h}: None,"
  let startCalls := startSs.flatMap Step.actions
  let startState := !startCalls.isEmpty
  let startOut := startCalls.any fun a => takesOutbox p a
  let startInner := startBody ++ [s!"{i2}Self \{", s!"{i2}{tab}leaf: Leaf::{stateVariant startLeaf},"] ++
    memInit ++ [s!"{i2}}"]
  let start :=
    [s!"{tab}/// Starts chart `{c.name}` on `state`: its initial transition's action, its target",
     s!"{tab}/// entered from the outermost state down, then initial transitions down to a leaf.",
     s!"{tab}/// The outputs of its actions go to `outbox`."] ++
    tooManyLines tab startInner "one line for each step of the chart's start" ++
    [s!"{tab}pub fn start({param startState "state" s!"&mut {stateTy}"}, {param startOut "outbox" "&mut Outbox"}) -> Self \{"] ++
    startInner ++ [s!"{tab}}"]
  -- `dispatch`: the flat tree of each leaf and signal.
  let arms ← x.arms (i2 ++ tab)
  let calls := (c.states.filter (c.isLeaf ·.name)).flatMap fun d =>
    x.signals.flatMap fun sig => (c.flatten d.name sig).calls
  let dispState := !calls.isEmpty
  let dispOut := calls.any fun a => ((p.fn? a).map (·.kind == .action)).getD false && takesOutbox p a
  let dispInner := [s!"{i2}match (self.leaf, event) \{"] ++ arms ++ [s!"{i2}}"]
  let dispatch :=
    [s!"{tab}/// Runs one event to completion on `state`: the outcome that ended it, as its row in",
     s!"{tab}/// `GRAPH`, or none if no state handled its signal. The outputs of its actions go",
     s!"{tab}/// to `outbox`."] ++
    tooManyLines tab dispInner "one arm for each leaf and signal of the chart" ++
    [s!"{tab}pub fn dispatch(",
     s!"{i2}&mut self,",
     s!"{i2}{param dispState "state" s!"&mut {stateTy}"},",
     s!"{i2}event: {eventTy},",
     s!"{i2}{param dispOut "outbox" "&mut Outbox"},",
     s!"{tab}) -> Option<Tran> \{"] ++
    dispInner ++ [s!"{tab}}"]
  let getters :=
    [s!"{tab}/// The current leaf.", s!"{tab}#[must_use]", s!"{tab}pub const fn leaf(self) -> Leaf \{",
     s!"{i2}self.leaf", s!"{tab}}"] ++
    hs.flatMap fun h =>
      ["", s!"{tab}/// What state `{h}` remembers, or none.", s!"{tab}#[must_use]",
       s!"{tab}pub const fn {memoryField h}(self) -> Option<{memoryType h}> \{",
       s!"{i2}self.{memoryField h}", s!"{tab}}"]
  let config :=
    [s!"/// The configuration of chart `{c.name}`: the current leaf, and what each state with",
     "/// history remembers.",
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]",
     s!"pub struct {name} \{",
     s!"{tab}leaf: Leaf,"] ++
    hs.map (fun h => s!"{tab}{memoryField h}: Option<{memoryType h}>,") ++
    ["}", "", s!"impl {name} \{"] ++ getters ++ [""] ++ start ++ [""] ++ dispatch ++ ["}"]
  pure (sizes ++ [graphItem, cover, reexport, missed, leafEnum] ++ memoryEnums ++ [config])

/-- The module of a machine: its program's items, then its chart's. -/
def machineText (name : String) (m : Machine) : M String := do
  match m.check with
  | .ok () => pure ()
  | .error why => .error s!"the machine `{name}` is refused: {why}"
  let (p, items) ← moduleParts name m.prog
  let more ← machineItems p m
  let doc := moduleDoc name ++
    ["//!",
     s!"//! Then chart `{m.chart.name}`: its `GRAPH`, as `ultrastate_graph` builds it, its `COVER`,",
     "//! its leaves, and its configuration, whose `dispatch` is the chart's flat dispatch (G4)",
     "//! as one `match` on the leaf and the event."]
  pure ("\n".intercalate (license ++ [""] ++ doc ++ forbidUnsafe) ++ "\n\n" ++
    "\n\n".intercalate ((items ++ more).map ("\n".intercalate ·)) ++ "\n")

end UltrastateGraph.Emit
