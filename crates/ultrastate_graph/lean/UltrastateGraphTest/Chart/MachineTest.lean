-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Machine
import UltrastateGraph.Chart.Notation
import UltrastateGraph.Core.Notation
import UltrastateGraphTest.Utils.Counter

/-! Tests of a machine: the counter's program driven by a chart whose
guards and actions are the program's functions. -/

namespace UltrastateGraphTest.Chart.MachineTest

open UltrastateGraph.Chart
open UltrastateGraphTest.Utils.Counter

/-- The counter's chart: `idle` ticks; an `Add` handled by `handle`, and
moving to `busy` once the log's first value is 1; `busy` ticks back. -/
def chart : Chart := chart! {
  machine Ctr;
  initial -> idle;
  state idle {
    Tick / tick;
    Add {
      [firstIsOne] -> busy / handle;
      [else] / handle;
    }
    Vote / handle;
  }
  state busy {
    Tick -> idle / tick;
  }
}

/-- The counter's program and its chart. -/
def machine : Machine := { prog, chart }

#guard machine.signals == ["Tick", "Vote", "Add"]
#guard machine.checks

/-- What `step` gives, in short: the label, the leaf and the state. -/
def stepped (cfg : Config) (s ev : UltrastateGraph.Core.Val) : Option (Option String × String × UltrastateGraph.Core.Val) :=
  (machine.step cfg s ev).toOption.map fun (t, cfg', s', _) => (t.map Tran.label, cfg'.leaf, s')

-- Starting enters `idle` and changes no state.
#guard (machine.start (state 0)).toOption.map (fun (cfg, s) => (cfg.leaf, s)) == some ("idle", state 0)

-- A tick in `idle` is internal. An `Add` to an empty log is recorded by
-- `handle` and stays; one to a log that starts with 1 moves to `busy`.
#guard stepped { leaf := "idle" } (state 0) tick == some (some "idle.Tick", "idle", state 1)
#guard stepped { leaf := "idle" } (state 0) (add 1) == some (some "idle.Add[else]", "idle", state 0 (log := [1]))
#guard stepped { leaf := "idle" } (state 0 (log := [1])) (add 2) ==
  some (some "idle.Add[firstIsOne]", "busy", state 0 (log := [1, 2]))

-- A vote in `busy` is unhandled and changes nothing.
#guard stepped { leaf := "busy" } (state 0) (vote 1) == some (none, "busy", state 0)

-- A fault of an action is the step's: a tick at 9 overflows `Small`.
#guard (machine.step { leaf := "busy" } (state 9) tick).toOption.isNone

-- What a step emits: the third vote of three, by `handle`, emits `Quorum`
-- once, from `vote`, in the outbox of one.
#guard ((machine.step { leaf := "idle" } (state 0 [true, true, false]) (vote 2)).toOption.map
    fun (_, _, _, out) => out) == some [.variant "Quorum" []]

-- The flat dispatch steps the machine as the chart does.
#guard (machine.stepFlat { leaf := "idle" } (state 0 (log := [1])) (add 2)).toOption ==
  (machine.step { leaf := "idle" } (state 0 (log := [1])) (add 2)).toOption

-- A state or an event that is no value of its type is no input.
#guard (machine.step { leaf := "idle" } (state 0) (.variant "Add" [])).toOption.isNone
#guard (machine.step { leaf := "idle" } (.record "S" []) tick).toOption.isNone

/-- `prog` with a guard that faults: the log's first value, of an empty
log. -/
def faulty : Machine :=
  { prog := withFn { name := "firstIsTwo", result := some (.bool, .bin .eq (.index (st "log") (n8 0)) (n8 2)) }
    chart := chart! { machine F; initial -> a; state a { Tick { [firstIsTwo] / tick; [else]; } } } }

-- A guard's fault is the step's.
#guard faulty.checks
#guard (faulty.step { leaf := "a" } (state 0) tick).toOption.isNone

/-- A machine whose chart names functions the program does not have, or
has with the wrong shape. -/
def refusal (c : Chart) : Option String :=
  match ({ prog, chart := c } : Machine).check with
  | .error m => some m
  | .ok () => none

#guard refusal (chart! { machine M; initial -> a; state a { Tick / nope; } }) ==
  some "`nope` is no function of the program"
#guard refusal (chart! { machine M; initial -> a; state a { Tick / vote; } }) ==
  some "`vote` takes arguments"
#guard refusal (chart! { machine M; initial -> a; state a { Tick { [tick] ; [else] ; } } }) ==
  some "guard `tick` is an action"
#guard refusal (chart! { machine M; initial -> a; state a { Tick { [count] ; [else] ; } } }) ==
  some "guard `count` gives no `bool`"
#guard refusal (chart! { machine M; initial -> a; state a { Tick / firstIsOne; } }) ==
  some "action `firstIsOne` only reads"
#guard refusal (chart! { machine M; initial -> a; state a { Ping / tick; } }) ==
  some "state `a` handles `Ping`, which is no signal"

-- An entry, exit or initial action reads no event, neither itself nor
-- through a call; a transition's action may.
#guard refusal (chart! { machine M; initial -> a; state a { entry / handle; Tick / tick; } }) ==
  some "`handle` is an entry, exit or initial action and reads the event"
#guard refusal (chart! { machine M; initial -> a; state a { exit / tick; Tick / handle; } }) == none

/-! ### The obligation of a step -/

/-- A machine whose step's action and entry action each emit once, into an
outbox of one: each function alone ends without a fault, the step does
not. -/
def twoEmits : Machine where
  prog := core! {
    domain Small := 0 ..= 9
    record S { n : Small }
    enum Ev { Go }
    enum Out { X }
    state S
    event Ev
    output Out
    outbox 1
    action a() { emit Out::X }
    action b() { emit Out::X }
  }
  chart := chart! {
    machine Two;
    initial -> s1;
    state s1 { Go -> s2 / a; }
    state s2 { entry / b; }
  }

-- Each function, on every state, ends without a fault.
#guard (List.range 10).all fun n => ["a", "b"].all fun f =>
  (UltrastateGraph.Core.eval twoEmits.prog f (.record "S" [.int n .u8]) (.variant "Go" [])).toBool
-- The step from `s1` faults: two outputs into an outbox of one (G3.6).
#guard match twoEmits.step { leaf := "s1" } (.record "S" [.int 0 .u8]) (.variant "Go" []) with
  | .error f => f.obligation.startsWith "G3.6"
  | .ok _ => false
-- So the machine is not obliged, though each function is.
example : ¬ twoEmits.Obliged := by
  intro ⟨_, h⟩
  obtain ⟨r, hr⟩ := h { leaf := "s1" } (.record "S" [.int 0 .u8]) (.variant "Go" []) (by decide) (by decide) (by decide)
  have : (twoEmits.step { leaf := "s1" } (.record "S" [.int 0 .u8]) (.variant "Go" [])).toBool = false := by decide
  rw [hr] at this
  cases this

-- Valid configurations: a leaf, and memory a history can hold.
#guard machine.valid { leaf := "idle" }
#guard !machine.valid { leaf := "nowhere" }

end UltrastateGraphTest.Chart.MachineTest
