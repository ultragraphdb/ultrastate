-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Check

/-!
A program the tests share: a counter with votes of three nodes, a log of
two, and a pair of bounds held in order, with an action for each event
and a function that only reads for each kind of value.
-/

namespace UltrastateGraphTest.Utils.Counter

open UltrastateGraph.Core

def small : Ty := .dom "Small"
def node : Ty := .dom "Node"

/-- `state.f`. -/
def st (f : String) : Expr := .field .state f

/-- An integer constant held as a `u8`. -/
def n8 (x : Int) : Expr := .num x .u8

def prog : Prog := {
  domains := [{ name := "Small", lo := 0, hi := 9 }, { name := "Node", lo := 0, hi := 2 }]
  records := [{ name := "S",
                fields := [("n", small), ("votes", .arr .bool 3), ("log", .seq small 2),
                           ("lo", small), ("hi", small)],
                rel := .cmp .le (.var "lo") (.var "hi") }]
  enums := [{ name := "Ev", variants := [{ name := "Tick" }, { name := "Vote", fields := [("who", node)] },
                                         { name := "Add", fields := [("v", small)] }] },
            { name := "Out", variants := [{ name := "Quorum" }, { name := "Done", fields := [("n", small)] }] }]
  state := "S", event := "Ev", output := "Out", outbox := 1
  fns := [
    -- How many nodes voted: a count kept in a local the loop assigns.
    { name := "count", result := some (.int .u8, .var "c"),
      body := [.let_ "c" (.int .u8) true (n8 0),
               .for_ "i" "Node" [.ite (.index (st "votes") (.var "i"))
                 [.assign (.var "c") (.bin .add (.var "c") (n8 1))] []]] },
    { name := "tick", kind := .action,
      body := [.assign (.field .state "n") (.bin .add (st "n") (n8 1))] },
    { name := "vote", kind := .action, params := [("who", node)],
      body := [.assign (.index (.field .state "votes") (.var "who")) (.bool true),
               .ite (.bin .ge (.call "count" []) (n8 2)) [.emit (.variant "Out" "Quorum" [])] []] },
    { name := "add", kind := .action, params := [("v", small)],
      body := [.assign (.field .state "log") (.push (st "log") (.var "v"))] },
    -- The relation may break between two assignments, and holds at the end.
    { name := "raise", kind := .action,
      body := [.assign (.field .state "lo") (n8 5), .assign (.field .state "hi") (n8 7)] },
    { name := "raiseLo", kind := .action, body := [.assign (.field .state "lo") (n8 5)] },
    -- The log's first entry is 1, read only if there is one.
    { name := "firstIsOne", result := some (.bool,
        .bin .and (.bin .gt (.len (st "log")) (n8 0)) (.bin .eq (.index (st "log") (n8 0)) (n8 1))) },
    { name := "handle", kind := .action,
      body := [.match_ .event [.mk "Tick" [] [.call "tick" []],
                               .mk "Vote" ["who"] [.call "vote" [.var "who"]],
                               .mk "Add" ["v"] [.call "add" [.var "v"]]]] }]
}

/-- The state with `n`, the votes, the log, and the bounds 0 and 3. -/
def state (n : Int) (votes : List Bool := [false, false, false]) (log : List Int := []) : Val :=
  .record "S" [.int n .u8, .arr (votes.map .bool), .seq 2 (log.map (.int · .u8)), .int 0 .u8, .int 3 .u8]

def tick : Val := .variant "Tick" []
def vote (who : Int) : Val := .variant "Vote" [.int who .u8]
def add (v : Int) : Val := .variant "Add" [.int v .u8]

/-- `prog` with one function more, at the end. -/
def withFn (f : Fn) : Prog := { prog with fns := prog.fns ++ [f] }

/-- The state after a call, or none. -/
def after (p : Prog) (fn : String) (s ev : Val) (args : List Val := []) : Option Val :=
  (eval p fn s ev args).toOption.map (·.state)

/-- The fault a call stops with, or none. -/
def fault (p : Prog) (fn : String) (s ev : Val) (args : List Val := []) : Option Fault :=
  match eval p fn s ev args with
  | .error f => some f
  | .ok _ => none

end UltrastateGraphTest.Utils.Counter
