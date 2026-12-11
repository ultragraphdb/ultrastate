-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Machine
import UltrastateGraph.Emit.Machine
import UltrastateGraphTest.Printers.Cases

/-!
The printers' check cases of a machine's chart: `start` from each state
the function cases start from, and `dispatch` from configurations, states
and events, each with what `Chart.Machine` gives.

A configuration is written as its leaf's position among the chart's
leaves (`leaves`), then, for each state with history in declaration order
(`historyStates`), `0` if it remembers nothing, else `1` and the position
of what it remembers among its `Chart.candidates`. The lines, after the
function cases (`Cases.lean`):

* `b <state number> = <configuration> | <state> | <outbox>`: `start`
  (`Machine.startOut`);
* `m <state number> <configuration> <event> = <label> | <configuration> | <state> | <outbox>`:
  `dispatch` (`Machine.step`), the outcome written as `Tran.label`, `-`
  if no state handled the event;

the state after written as `stateDiff` writes it, and `= ! <fault>` where
Lean faults.
-/

namespace UltrastateGraphTest.Printers

open UltrastateGraph.Core
open UltrastateGraph.Chart
open UltrastateGraph.Emit

/-- The machine started from `state`, as `Machine.start`, with what its
actions emitted. -/
def _root_.UltrastateGraph.Chart.Machine.startOut (m : Machine) (state : Val) :
    Except Fault (Config × Val × List Val) := do
  m.conformState state
  let (cfg, env) ← m.chart.start m.effects { state, event := .variant "" [] }
  .ok (cfg, env.state, env.out)

/-- `startOut` starts the machine as `Machine.start` does. -/
theorem startOut_start (m : Machine) (state : Val) :
    (m.startOut state).map (fun (c, s, _) => (c, s)) = m.start state := by
  simp only [Machine.startOut, Machine.start]
  cases m.conformState state <;> simp only [bind, Except.bind, Except.map]
  cases m.chart.start m.effects { state, event := .variant "" [] } <;> rfl

/-- Every configuration of chart `c`: each leaf, with each state with
history remembering nothing or each of its candidates. -/
def configs (c : Chart) : List Config :=
  let hs := historyStates c
  let mems := product (hs.map fun h => none :: (c.candidates h).map some)
  (leaves c).flatMap fun leaf => mems.map fun ms =>
    { leaf, memory := (hs.zip ms).filterMap fun (h, m) => m.map (h, ·) }

/-- The tokens of configuration `cfg` of chart `c`; `?` for a leaf, or a
remembered state, the chart's Rust has no variant of. -/
def configToks (c : Chart) (cfg : Config) : List String :=
  let pos (xs : List String) (x : String) : String :=
    match xs.idxOf? x with
    | some i => toString i
    | none => "?"
  pos (leaves c) cfg.leaf :: (historyStates c).flatMap fun h =>
    match cfg.memory.lookup h with
    | none => ["0"]
    | some v => ["1", pos (c.candidates h) v]

namespace Space

variable (s : Space)

/-- The inputs of a machine's `dispatch`: a configuration of `cs`, a
state's number in `pool`, whose first `edgeCount` are the state's edges,
and an event. Every input if there are at most `budget`; else every
configuration with the state's and the event's edges (all combined if at
most `budget`, else one part at a time), then `draws` inputs drawn from the
seed. -/
def dispatchInputs (cs : List Config) (pool : Array Val) (edgeCount : Nat) :
    G (List (Config × Nat × Val)) := do
  let ev := Ty.enum s.prog.event
  let total := satMul (satMul cs.length (s.size (.record s.prog.state))) (s.size ev)
  let triples (cs : List Config) (ids : List Nat) (evs : List Val) : List (Config × Nat × Val) :=
    cs.flatMap fun c => ids.flatMap fun i => evs.map fun e => (c, i, e)
  if total ≤ budget then
    return triples cs (List.range' edgeCount (pool.size - edgeCount)) (s.all ev)
  let ids := List.range edgeCount
  let evs := s.edges ev
  let edgeInputs :=
    if cs.length * ids.length * evs.length ≤ budget then triples cs ids evs
    else
      let bases := nub [(cs.head?, ids.head?, evs.head?), (cs.getLast?, ids.getLast?, evs.getLast?)]
      nub (bases.flatMap fun (c, i, e) =>
        let c := c.getD { leaf := "" }
        let i := i.getD 0
        let e := e.getD default
        (c, i, e) :: cs.map (·, i, e) ++ ids.map (c, ·, e) ++ evs.map (c, i, ·))
  let cfgs := cs.toArray
  let ds ← (List.range draws).mapM fun _ => do
    let c := (← pick cfgs).getD { leaf := "" }
    let i ← below pool.size
    pure (c, i, ← s.draw ev)
  pure (edgeInputs ++ ds)

end Space

/-- What the machine cases came to: how many `start` and `dispatch` lines,
and how many of them Lean faults on. -/
structure MachineTally where
  starts : Nat := 0
  dispatches : Nat := 0
  faults : Nat := 0
  deriving Repr

/-- Writes the `start` and `dispatch` cases of machine `m` to `out`, its
program replaced by `p`, the erased program the module of `name` is
printed from; the states are those of the function cases (`statePool`). -/
def writeMachineCases (name : String) (p : Prog) (m : Machine) (out : IO.FS.Stream) : IO MachineTally := do
  let s := Space.of p
  let m : Machine := { m with prog := p }
  let c := m.chart
  let stateTy := Ty.record p.state
  let pool := statePool name s
  let encoded := pool.map (s.enc stateTy)
  let edgeCount := (s.edges stateTy).length
  let outTy := Ty.seq (.enum p.output) p.outbox
  let after (i : Nat) (cfg : Config) (state : Val) (outs : List Val) : List String :=
    configToks c cfg ++ ["|"] ++ stateDiff encoded[i]! (s.enc stateTy state) ++ ["|"] ++
      s.enc outTy (.seq p.outbox outs)
  let mut tally : MachineTally := {}
  for i in [0:pool.size] do
    let given := s!"b {i}"
    match m.startOut pool[i]! with
    | .ok (cfg, state, outs) => out.putStrLn s!"{given} = {" ".intercalate (after i cfg state outs)}"
    | .error fault =>
      out.putStrLn s!"{given} = ! {Fault.tag fault}"
      tally := { tally with faults := tally.faults + 1 }
    tally := { tally with starts := tally.starts + 1 }
  let (inputs, _) := (s.dispatchInputs (configs c) pool edgeCount).run (Rng.of s!"{name}/dispatch")
  for (cfg, i, ev) in inputs do
    let given := s!"m {i} {" ".intercalate (configToks c cfg ++ s.enc (.enum p.event) ev)}"
    match m.step cfg pool[i]! ev with
    | .ok (tran, cfg', state, outs) =>
      let label := (tran.map Tran.label).getD "-"
      out.putStrLn s!"{given} = {" ".intercalate (label :: "|" :: after i cfg' state outs)}"
    | .error fault =>
      out.putStrLn s!"{given} = ! {Fault.tag fault}"
      tally := { tally with faults := tally.faults + 1 }
    tally := { tally with dispatches := tally.dispatches + 1 }
  pure tally

end UltrastateGraphTest.Printers
