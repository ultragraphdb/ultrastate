-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Label
import UltrastateGraph.Emit.Machine
import UltrastateGraphTest.Emit.Registry

/-! Tests of the machine printer: `GRAPH`'s rows, each printed form of the
chart, and its refusals. -/

namespace UltrastateGraphTest.Emit.MachineEmitTest

open UltrastateGraph.Core
open UltrastateGraph.Chart
open UltrastateGraph.Emit
open UltrastateGraphTest.Emit.Registry

def counter : Machine := UltrastateGraphTest.Chart.MachineTest.machine
def every : Machine := UltrastateGraphTest.Utils.Every.machine
def lamp : Machine := UltrastateGraphTest.Utils.Lamp.machine

/-- A machine's module, or the refusal. -/
def text (m : Machine) : String :=
  match machineText "m" m with
  | .ok t => t
  | .error why => s!"refused: {why}"

/-- Lines of text. -/
def lines (ls : List String) : String := "\n".intercalate ls

/-- Whether `s` contains `part`. -/
def has (s part : String) : Bool := (s.splitOn part).length > 1

/-! ### `GRAPH` -/

-- As many rows as `Chart.rowCount` says Rust's `GRAPH` has.
#guard machines.all fun (_, m) => m.chart.graphRows.length == m.chart.rowCount

-- Every outcome has a row, and no two outcomes share one.
#guard machines.all fun (_, m) =>
  let keys := m.chart.graphRows.map (·.2)
  let rows := m.chart.outcomes.map fun t => keys.findIdx? (· == .outcome t)
  rows.all Option.isSome && (rows.filterMap id).Nodup

-- Each row's builder call, in the order `statechart!` builds them.
#guard has (text counter) (lines [
  "pub const GRAPH: ultrastate_graph::Graph<ROWS> = ultrastate_graph::Graph::new()",
  "    .top(\"idle\", \"\")",
  "    .place(\"idle\", \"\")",
  "    .on(&[\"Tick\"], ultrastate_graph::Outcome::Internal, \"\", \"tick\")",
  "    .on(&[\"Add\"], ultrastate_graph::Outcome::Choice, \"\", \"\")",
  "    .branch(\"firstIsOne\", ultrastate_graph::Outcome::Target, \"busy\", \"handle\", 1)",
  "    .branch(\"else\", ultrastate_graph::Outcome::Internal, \"\", \"handle\", 1)",
  "    .on(&[\"Vote\"], ultrastate_graph::Outcome::Internal, \"\", \"handle\")",
  "    .place(\"busy\", \"\")",
  "    .on(&[\"Tick\"], ultrastate_graph::Outcome::Target, \"idle\", \"tick\")",
  "    .checked();"])
#guard has (text counter) "pub const ROWS: usize = 9;"
-- Entry, exit, initial and history rows; an item of two signals; a nested choice.
#guard has (text lamp) (lines [
  "    .place(\"on\", \"\")",
  "    .edge(ultrastate_graph::Kind::Entry, \"lit\")",
  "    .edge(ultrastate_graph::Kind::Exit, \"dark\")",
  "    .begin(\"dim\", \"\")",
  "    .recall(ultrastate_graph::Memory::Shallow, \"bright\")"])
#guard has (text lamp) ".on(&[\"Switch\"], ultrastate_graph::Outcome::History, \"on\", \"\")"
#guard has (text lamp) ".on(&[\"Turn\", \"Tap\"], ultrastate_graph::Outcome::Target, \"dim\", \"\")"
#guard has (text every) (lines [
  "    .on(&[\"F\"], ultrastate_graph::Outcome::Choice, \"\", \"first\")",
  "    .branch(\"never\", ultrastate_graph::Outcome::Target, \"t\", \"\", 1)",
  "    .branch(\"holds\", ultrastate_graph::Outcome::Choice, \"\", \"\", 1)",
  "    .branch(\"never\", ultrastate_graph::Outcome::Internal, \"\", \"\", 2)",
  "    .branch(\"else\", ultrastate_graph::Outcome::Target, \"s12\", \"act\", 2)",
  "    .branch(\"else\", ultrastate_graph::Outcome::Internal, \"\", \"\", 1)"])
#guard has (text every) "    .on(&[\"H\"], ultrastate_graph::Outcome::Choice, \"\", \"\")\n    .branch(\"never\", ultrastate_graph::Outcome::Pass, \"\", \"\", 1)"

/-! ### Leaves, memories and the configuration -/

#guard has (text every) (lines [
  "pub enum Leaf {",
  "    /// State `s11`.",
  "    S11,",
  "    /// State `s12`.",
  "    S12,",
  "    /// State `s21`.",
  "    S21,",
  "    /// State `t`.",
  "    T,",
  "}"])
-- Deep history remembers a leaf below; shallow a direct substate.
#guard has (text every) "/// What state `s` remembers: the leaf below it last entered (deep history).\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum SMemory {"
#guard has (text every) "pub enum S1Memory {\n    /// State `s11`.\n    S11,\n    /// State `s12`.\n    S12,\n}"
#guard has (text every) (lines [
  "pub struct Every {",
  "    leaf: Leaf,",
  "    s_memory: Option<SMemory>,",
  "    s1_memory: Option<S1Memory>,",
  "}"])
#guard has (text every) "    pub const fn s1_memory(self) -> Option<S1Memory> {\n        self.s1_memory\n    }"

/-! ### `start` -/

-- The chart's initial transition counted, its action, each state entered
-- counted with its entry action, each initial transition counted with its
-- action; what each history comes to remember. No start action emits.
#guard has (text every) (lines [
  "    pub fn start(state: &mut S, _outbox: &mut Outbox) -> Self {",
  "        COVER.hit(0);",
  "        state.begin();",
  "        COVER.hit(1);",
  "        state.s_in();",
  "        COVER.hit(4);",
  "        state.s_init();",
  "        COVER.hit(8);",
  "        state.s1_in();",
  "        COVER.hit(17);",
  "        state.s11_in();",
  "        Self {",
  "            leaf: Leaf::S11,",
  "            s_memory: Some(SMemory::S11),",
  "            s1_memory: Some(S1Memory::S11),",
  "        }",
  "    }"])
-- A history not entered at the start remembers nothing; a chart that runs
-- no action at its start reads no state.
#guard has (text lamp) "    pub fn start(_state: &mut S, _outbox: &mut Outbox) -> Self {\n        COVER.hit(0);\n        COVER.hit(1);\n        Self {\n            leaf: Leaf::Off,\n            on_memory: None,\n        }\n    }"

/-! ### `dispatch` -/

-- A guard as an `if`; the event and the outbox passed to the action that
-- takes them; the row counted, the target entered, the leaf set, and the
-- outcome's row returned.
#guard has (text counter) (lines [
  "            (Leaf::Idle, Ev::Add { .. }) => {",
  "                if state.first_is_one() {",
  "                    COVER.hit(4);",
  "                    state.handle(event, outbox);",
  "                    COVER.hit(7);",
  "                    self.leaf = Leaf::Busy;",
  "                    Some(Tran::at(4))",
  "                } else {",
  "                    COVER.hit(5);",
  "                    state.handle(event, outbox);",
  "                    Some(Tran::at(5))",
  "                }",
  "            }"])
-- A signal no state handles: its pair counted, and no outcome.
#guard has (text counter) "            (Leaf::Busy, Ev::Vote { .. }) => missed(1, 1),"
-- A landing through history: one arm for each state it can remember, and
-- for nothing the history's row counted and its default followed.
#guard has (text lamp) (lines [
  "            (Leaf::Off, Ev::Switch) => {",
  "                COVER.hit(2);",
  "                COVER.hit(3);",
  "                state.lit();",
  "                match self.on_memory {",
  "                    Some(OnMemory::Dim) => {",
  "                        COVER.hit(9);",
  "                        state.dimmed();",
  "                        self.on_memory = Some(OnMemory::Dim);",
  "                        self.leaf = Leaf::Dim;",
  "                    }",
  "                    Some(OnMemory::Bright) => {",
  "                        COVER.hit(12);",
  "                        state.full();",
  "                        self.on_memory = Some(OnMemory::Bright);",
  "                        self.leaf = Leaf::Bright;",
  "                    }",
  "                    None => {",
  "                        COVER.hit(7);",
  "                        COVER.hit(12);",
  "                        state.full();",
  "                        self.on_memory = Some(OnMemory::Bright);",
  "                        self.leaf = Leaf::Bright;",
  "                    }",
  "                }",
  "                Some(Tran::at(2))",
  "            }"])
-- An action before a choice, guards chained by `else if`, a nested choice,
-- exits before the transition's action.
#guard has (text every) (lines [
  "            (Leaf::S11, Ev::F) => {",
  "                state.first(outbox);",
  "                if state.never() {",
  "                    COVER.hit(21);",
  "                    state.s11_out();",
  "                    state.s1_out();",
  "                    state.s_out();",
  "                    COVER.hit(45);",
  "                    state.t_in();",
  "                    self.leaf = Leaf::T;",
  "                    Some(Tran::at(21))",
  "                } else if state.holds() {",
  "                    if state.never() {",
  "                        COVER.hit(23);",
  "                        Some(Tran::at(23))",
  "                    } else {"])
-- A `pass` counted, then what the parents do: here nothing.
#guard has (text every) (lines [
  "            (Leaf::S11, Ev::H) => {",
  "                if state.never() {",
  "                    COVER.hit(28);",
  "                    missed(2, 7)",
  "                } else if state.holds() {",
  "                    COVER.hit(29);",
  "                    state.act(outbox);",
  "                    Some(Tran::at(29))",
  "                } else {",
  "                    COVER.hit(30);",
  "                    missed(2, 7)",
  "                }",
  "            }"])
-- An event no guard or action reads is still matched, and the outbox
-- unused is named `_outbox`.
#guard has (text lamp) "        event: Ev,\n        outbox: &mut Outbox,\n    ) -> Option<Tran> {"
#guard has (text every) "    #[expect(clippy::too_many_lines, reason = \"one arm for each leaf and signal of the chart\")]\n    pub fn dispatch("
#guard !has (text counter) "too_many_lines"

-- The flat tree marks a `pass`, then continues with the parent's handling.
#guard match every.chart.flatten "s11" "H" with
  | .test _ (.pass t .unhandled) _ => t.label == "s11.H[never]"
  | _ => false

/-! ### Refusals -/

-- A machine its checks refuse.
#guard text { counter with chart := { counter.chart with initial := { target := "nowhere" } } } |>.startsWith "refused: the machine `m` is refused"
-- A chart named as a type of its program.
#guard text { counter with chart := { counter.chart with name := "S" } } ==
  "refused: record `S` and chart `S` are both printed as `S`"
-- A state with history named so that its enum is a type of the program.
#guard text { lamp with prog := { lamp.prog with enums := lamp.prog.enums ++ [{ name := "OnMemory", variants := [{ name := "X" }] }] } } ==
  "refused: enumeration `OnMemory` and what state `on` remembers are both printed as `OnMemory`"
-- A domain printed as a constant of the machine's module, whose tuple
-- constructor would clash with it; a chart printed as a name of the prelude.
#guard ["ROWS", "STATES", "SIGNALS", "GRAPH", "COVER"].all fun n =>
  text { counter with prog := { counter.prog with domains := counter.prog.domains ++ [{ name := n, lo := 0, hi := 1 }] } } ==
    s!"refused: domain `{n}` is printed as `{n}`, a name the printer reserves"
#guard text { counter with chart := { counter.chart with name := "option" } } ==
  "refused: chart `option` is printed as `Option`, a name the printer reserves"

/-! ### The module -/

-- `#![forbid(unsafe_code)]` after the module's doc comment, before its first item.
#guard machines.all fun (_, m) =>
  has (text m) "//! as one `match` on the leaf and the event.\n\n#![forbid(unsafe_code)]\n\n/// From `Core` "

end UltrastateGraphTest.Emit.MachineEmitTest
