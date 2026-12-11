-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Check
import UltrastateGraph.Chart.Flat
import UltrastateGraph.Core.Check
import UltrastateGraph.Core.Uses

/-!
A machine: a `Core` program and its chart. The chart's signals are the
variants of the program's event; its guards are functions of the program
that only read, take no argument and give a `bool`; its actions are actions
of the program that take no argument. A transition's action and a guard
read the event through `event`; an entry, exit or initial action reads no
event, neither itself nor through a call, since none is in hand when a
machine starts.
-/

namespace UltrastateGraph.Chart

open UltrastateGraph.Core

mutual
/-- The guards and actions an outcome names: whether a guard, and the
name. -/
def Outcome.uses : Outcome → List (Bool × String)
  | .go _ _ a | .stay a => a.toList.map (false, ·)
  | .pass => []
  | .choice a bs => a.toList.map (false, ·) ++ bs.uses

/-- The guards and actions a choice's branches name. -/
def Branches.uses : Branches → List (Bool × String)
  | .guard g o rest => (true, g) :: o.uses ++ rest.uses
  | .else_ o => o.uses
end

/-- A `Core` program and its chart. -/
structure Machine where
  prog : Prog
  chart : Chart

namespace Machine

variable (m : Machine)

/-- The signals of the machine: the names of its event's variants. -/
def signals : List String :=
  ((m.prog.enum? m.prog.event).map fun e => e.variants.map (·.name)).getD []

/-- Every guard and action of a chart, in declaration order: whether a
guard, and its name. -/
def named : List (Bool × String) :=
  let c := m.chart
  (c.initial.action.toList.map (false, ·)) ++ c.states.flatMap fun d =>
    ([d.entry, d.exit, d.initial.bind (·.action)].filterMap id).map (false, ·) ++
      d.handlers.flatMap fun h => h.outcome.uses

/-- The entry, exit and initial actions of the chart, its own initial
action among them. -/
def eventless : List String :=
  m.chart.initial.action.toList ++ m.chart.states.flatMap fun d =>
    [d.entry, d.exit, d.initial.bind (·.action)].filterMap id

/-- A name used as a guard or an action that is no such function of the
program, or an entry, exit or initial action that reads the event; or none. -/
def refusedFn : Option String :=
  (m.named.findSome? fun (guard, n) =>
    match m.prog.fn? n with
    | none => some s!"`{n}` is no function of the program"
    | some f =>
      if !f.params.isEmpty then some s!"`{n}` takes arguments"
      else if guard then
        if f.kind != .reads then some s!"guard `{n}` is an action"
        else if f.result.map (·.1) != some .bool then some s!"guard `{n}` gives no `bool`"
        else none
      else if f.kind != .action then some s!"action `{n}` only reads"
      else none).or
  (m.eventless.find? m.prog.readsEvent |>.map fun n =>
    s!"`{n}` is an entry, exit or initial action and reads the event")

/-- `Core.check` of the program, the chart's rules over its signals, and
its guards and actions: the first refusal. -/
def check : Except String Unit := do
  Core.check m.prog
  m.chart.check m.signals
  if let some why := m.refusedFn then .error why

/-- Whether the machine is refused for nothing. -/
def checks : Bool :=
  match m.check with
  | .ok () => true
  | .error _ => false

/-- The program's functions as the chart's guards and actions, over an
environment holding the state, the event and the outputs. -/
def effects : Effects Fault Env where
  guard g env :=
    match m.prog.table g with
    | some sem => do
      match ← sem env [] with
      | (_, some (.bool b)) => .ok b
      | _ => .error (.type_ g "a guard that gives no `bool`")
    | none => .error (.type_ g s!"no function `{g}`")
  act a env :=
    match m.prog.table a with
    | some sem => do .ok (← sem env []).1
    | none => .error (.type_ a s!"no function `{a}`")

/-- The signal of an event: its variant's name. -/
def signalOf : Val → String
  | .variant n _ => n
  | _ => ""

/-- What the machine's functions are evaluated in, as `Core.eval`'s are. -/
def ctx : Ctx := { prog := m.prog, fns := fun _ => none, fn := m.chart.name }

/-- `state` if it is a value of the state's record, or a fault. -/
def conformState (state : Val) : Except Fault Unit :=
  if m.ctx.conforms (.record m.prog.state) state then .ok ()
  else .error (.type_ m.chart.name s!"a state that is no value of `{m.prog.state}`")

/-- The machine started from `state`: its configuration and state. No
action of a checked machine's start reads the event, so the event given is
the empty variant. -/
def start (state : Val) : Except Fault (Config × Val) := do
  m.conformState state
  let (cfg, env) ← m.chart.start m.effects { state, event := .variant "" [] }
  .ok (cfg, env.state)

/-- What one event's run gives, from the run of the chart: the outcome that
ended it, if a state handled it; the configuration and state after; and
what it emitted. -/
def finish (cfg : Config) (state : Val) : Option (Tran × Config × Env) → Option Tran × Config × Val × List Val
  | some (t, cfg', env) => (some t, cfg', env.state, env.out)
  | none => (none, cfg, state, [])

/-- One event run to completion from `cfg` and `state`, on a state and an
event that are values of their types, as `Core.eval` requires. -/
def step (cfg : Config) (state event : Val) : Except Fault (Option Tran × Config × Val × List Val) := do
  m.conformState state
  if !m.ctx.conforms (.enum m.prog.event) event then
    .error (.type_ m.chart.name s!"an event that is no value of `{m.prog.event}`")
  else
    .ok (finish cfg state (← m.chart.dispatch m.effects cfg (signalOf event) { state, event }))

/-- One event run through the flat table of its leaf and signal, without
the chart. -/
def stepFlat (cfg : Config) (state event : Val) : Except Fault (Option Tran × Config × Val × List Val) := do
  m.conformState state
  if !m.ctx.conforms (.enum m.prog.event) event then
    .error (.type_ m.chart.name s!"an event that is no value of `{m.prog.event}`")
  else
    .ok (finish cfg state (← (m.chart.flatten cfg.leaf (signalOf event)).run m.effects cfg { state, event }))

/-- The flat dispatch steps the machine as its chart does. -/
theorem stepFlat_eq (cfg : Config) (state event : Val) : m.stepFlat cfg state event = m.step cfg state event := by
  simp only [stepFlat, step, Chart.flatten_dispatch]

/-- Whether a configuration is one the chart can be in: its leaf a state
without substates, and each remembered state one its history can hold. -/
def valid (cfg : Config) : Bool :=
  (m.chart.decl? cfg.leaf).isSome && m.chart.isLeaf cfg.leaf &&
    cfg.memory.all fun (t, v) => (m.chart.candidates t).contains v

/-- The machine is obliged (G3, for a step): from every state its record
admits, `start` ends without a fault; and from every configuration the
chart can be in, every such state and every event of the event's type, a
step ends without a fault. A step runs several actions on one outbox, so
this holds the outputs of the whole step to the outbox's capacity, which
the obligations of its functions, each run alone, do not. -/
def Obliged : Prop :=
  (∀ state, m.ctx.conforms (.record m.prog.state) state = true → ∃ r, m.start state = .ok r) ∧
  ∀ cfg state event, m.valid cfg = true → m.ctx.conforms (.record m.prog.state) state = true →
    m.ctx.conforms (.enum m.prog.event) event = true → ∃ r, m.step cfg state event = .ok r

end Machine

end UltrastateGraph.Chart
