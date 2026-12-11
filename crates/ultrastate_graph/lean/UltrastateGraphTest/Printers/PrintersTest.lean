-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraphTest.Printers.Cases
import UltrastateGraphTest.Printers.Driver
import UltrastateGraphTest.Printers.MachineCases
import UltrastateGraphTest.Utils.Counter
import UltrastateGraphTest.Utils.Every
import UltrastateGraphTest.Utils.Lamp
import UltrastateGraphTest.Utils.History
import UltrastateGraphTest.Utils.Wide

/-! Tests of the printers' check cases: the seeded generator, the values
offered of each type, their tokens, a machine's configurations and
`dispatch` inputs, and the driver. -/

namespace UltrastateGraphTest.Printers.PrintersTest

open UltrastateGraph.Core
open UltrastateGraphTest.Printers

-- SplitMix64 from the state 0 gives the reference generator's first word.
#guard (Rng.next ⟨0⟩).1 == 0xE220A8397B1DCDAF
-- FNV-1a's offset basis, and its hash of "a".
#guard fnv "" == 0xCBF29CE484222325
#guard fnv "a" == 0xAF63DC4C8601EC8C
-- The same item draws the same words; another item others.
def words (item : String) : List UInt64 := ((List.range 3).mapM (fun _ => word)).run' (Rng.of item)
#guard words "x" == words "x"
#guard words "x" != words "y"
-- `below` stays below its bound, and `between` within its bounds.
#guard ((List.range 200).mapM (fun _ => below 7)).run' (Rng.of "b") |>.all (· < 7)
#guard ((List.range 200).mapM (fun _ => between (-3) 3)).run' (Rng.of "b") |>.all fun x => -3 ≤ x ∧ x ≤ 3

-- A domain's edges: its bounds and their neighbours, its representation's
-- limits, `-1` to `1` and its predicate's constants and their neighbours,
-- within the representation.
def odd : Domain := { name := "Odd", lo := 1, hi := 7, pred := .cmp .eq (.rem (.var "x") 2) (.lit 1) }
#guard domainEdges odd .u8 == [0, 1, 2, 3, 6, 7, 8, 254, 255]
-- Of them, those in the domain, with its least and greatest value.
#guard domainMembers odd == [1, 3, 7]
-- `new` of a domain of up to 16 bits is checked over its whole
-- representation; of a wider one over its edges and `draws` values.
#guard ((domainInputs odd .u8).run' (Rng.of "d")).length == 256
#guard ((domainInputs odd .i16).run' (Rng.of "d")).length == 65536
def ticket : Domain := { name := "Ticket", lo := 0, hi := 100000, pred := .cmp .ne (.rem (.var "x") 7) (.lit 3) }
#guard ((domainInputs ticket .u32).run' (Rng.of "d")).length == (domainEdges ticket .u32).length + draws
#guard domainEdges ticket .u32 == [0, 1, 2, 3, 4, 6, 7, 8, 99999, 100000, 100001, 4294967294, 4294967295]

def counter := Space.of UltrastateGraphTest.Utils.Counter.prog

-- How many values a type has: a sequence of up to two of ten, 1 + 10 + 100.
#guard counter.size (.seq (.dom "Small") 2) == 111
#guard (counter.all (.seq (.dom "Small") 2)).length == 111
-- A record's size leaves its relation out; its values satisfy it.
#guard counter.size (.record "S") == budget + 1
-- An enumeration's values: `Tick`, three `Vote`s and ten `Add`s.
#guard (counter.all (.enum "Ev")).length == 14
-- The edges of a record satisfy its relation.
#guard (counter.edges (.record "S")).all (counter.conforms (.record "S"))
#guard !(counter.edges (.record "S")).isEmpty
-- A type of more than `budget` values is offered its edges and `draws`
-- values, each of the type.
#guard ((counter.offered (.record "S")).run' (Rng.of "s")).length == (counter.edges (.record "S")).length + draws
#guard ((counter.offered (.record "S")).run' (Rng.of "s")).all (counter.conforms (.record "S"))
-- The length domains of the program's sequences are its constructors too.
#guard counter.domains.map (·.name) == ["Small", "Node", "Len2", "Len1"]

-- Tokens: a record its fields, a sequence its length first, a variant its
-- position first, a boolean `0` or `1`.
#guard counter.enc (.record "S") (UltrastateGraphTest.Utils.Counter.state 4 [true, false, true] [7]) ==
  ["4", "1", "0", "1", "1", "7", "0", "3"]
#guard counter.enc (.enum "Ev") (UltrastateGraphTest.Utils.Counter.vote 2) == ["1", "2"]
#guard counter.enc (.opt (.dom "Small")) (.opt (some (.int 3 .u8))) == ["1", "3"]
-- A ghost field holds `Val.erased`, and writes no token.
def history := Space.of UltrastateGraphTest.Utils.History.prog.erase
#guard history.record "S" [.int 7 .u8] == .record "S" [.int 7 .u8, Val.erased]
#guard history.enc (.record "S") (.record "S" [.int 7 .u8, .seq 2 [.int 3 .u8]]) == ["7"]

-- The state after a call, against the state before.
#guard stateDiff ["1", "2"] ["1", "2"] == ["~"]
#guard stateDiff ["1", "2"] ["1", "5"] == ["*", "1:5"]
#guard stateDiff ["1", "2"] ["2"] == ["#", "2"]

-- A wide program's domains are offered beyond their representation's
-- 16 bits; its states satisfy `lo <= hi`.
def wide := Space.of UltrastateGraphTest.Utils.Wide.prog
#guard wide.size (.dom "Offset") == budget + 1
#guard ((wide.states).run' (Rng.of "w")).all (wide.conforms (.record "S"))

-- The driver calls each function by its `Core` name, with the event where
-- the function takes it, and passes the outbox to an action that emits.
#guard (driverText "wide" UltrastateGraphTest.Utils.Wide.prog).splitOn "\n" |>.contains
  "            \"take\" => s.take(event, &mut outbox).enc(&mut r),"
#guard (driverText "wide" UltrastateGraphTest.Utils.Wide.prog).splitOn "\n" |>.contains
  "            \"share\" => s.share(Codec::dec(t)?).enc(&mut r),"

-- A machine's configurations: each leaf, with each state with history
-- remembering nothing or each of its candidates; the lamp's three leaves by
-- its `on`'s nothing, `dim` and `bright`.
def lamp := UltrastateGraphTest.Utils.Lamp.machine
def every := UltrastateGraphTest.Utils.Every.machine
#guard (configs lamp.chart).length == 3 * 3
#guard (configs every.chart).length == 4 * (1 + 3) * (1 + 2)
#guard (configs lamp.chart).head? == some { leaf := "off" }
#guard (configs lamp.chart).contains { leaf := "dim", memory := [("on", "bright")] }
-- A configuration's tokens: its leaf's position, then for each state with
-- history `0`, or `1` and the position of what it remembers, whatever the
-- order of its memory; `?` for what the Rust has no variant of.
#guard configToks every.chart { leaf := "s21", memory := [("s1", "s12"), ("s", "s21")] } ==
  ["2", "1", "2", "1", "1"]
#guard configToks every.chart { leaf := "s21", memory := [("s", "s21"), ("s1", "s12")] } ==
  ["2", "1", "2", "1", "1"]
#guard configToks every.chart { leaf := "s", memory := [("s1", "s21")] } == ["?", "0", "1", "?"]
-- `startOut` starts as `Machine.start`, and gives what the start emitted.
#guard match lamp.startOut (UltrastateGraphTest.Utils.Lamp.state []), lamp.start (UltrastateGraphTest.Utils.Lamp.state []) with
  | .ok (c, s, _), .ok (c', s') => c == c' && s == s'
  | _, _ => false
-- The lamp's `dispatch` inputs exceed `budget`: every configuration with
-- the state's and the event's edges, then `draws` drawn inputs, each a
-- configuration of the chart and a state of the pool.
def lampSpace := Space.of lamp.prog
def lampPool := ((lampSpace.states).run' (Rng.of "l"))
def lampEdges := (lampSpace.edges (.record lamp.prog.state)).length
def lampInputs := (lampSpace.dispatchInputs (configs lamp.chart) lampPool lampEdges).run' (Rng.of "l")
#guard lampInputs.length == 9 * lampEdges * (lampSpace.edges (.enum lamp.prog.event)).length + draws
#guard lampInputs.all fun (c, i, _) => (configs lamp.chart).contains c && i < lampPool.size
-- A machine's driver starts and dispatches; a core's does neither.
#guard (driverText "every_machine" every.prog (some every)).splitOn "\n" |>.contains
  "        let tran = c.dispatch(s, event, &mut outbox);"
#guard (driverText "every_machine" every.prog (some every)).splitOn "\n" |>.contains
  "        let c = Every::start(s, &mut outbox);"
#guard !((driverText "wide" UltrastateGraphTest.Utils.Wide.prog).splitOn "\n" |>.contains
  "    fn dispatch(s: &mut Self::State, t: &mut Toks<'_>) -> Option<(String, Vec<String>, Vec<String>)> {")

end UltrastateGraphTest.Printers.PrintersTest
