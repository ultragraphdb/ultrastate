-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Erase

/-!
A program the ghost tests share: a total kept durable, and a ghost field
that records the history of every value added, which only a ghost update
reads and assigns.
-/

namespace UltrastateGraphTest.Utils.History

open UltrastateGraph.Core

def small : Ty := .dom "Small"

/-- `state.f`. -/
def st (f : String) : Expr := .field .state f

/-- An integer constant held as a `u8`. -/
def n8 (x : Int) : Expr := .num x .u8

/-- The state's record: `n` durable, `sent` ghost. -/
def stateRec : RecDecl :=
  { name := "S", fields := [("n", small), ("sent", .seq small 2)], durable := ["n"], ghost := ["sent"] }

def prog : Prog := {
  domains := [{ name := "Small", lo := 0, hi := 9 }]
  records := [stateRec]
  enums := [{ name := "Ev", variants := [{ name := "Add", fields := [("v", small)] }] },
            { name := "Out", variants := [{ name := "Sum", fields := [("n", small)] }] }]
  state := "S", event := "Ev", output := "Out", outbox := 1
  fns := [
    -- The total set to `v`, its output emitted, and `v` recorded through a
    -- local of the ghost update's own.
    { name := "add", kind := .action, params := [("v", small)],
      body := [.assign (.field .state "n") (.var "v"),
               .ghost [.let_ "k" small true (.var "v"),
                       .assign (.var "k") (.var "v"),
                       .assign (.field .state "sent") (.push (st "sent") (.var "k"))],
               .emit (.variant "Out" "Sum" [st "n"])] },
    { name := "handle", kind := .action,
      body := [.match_ .event [.mk "Add" ["v"] [.call "add" [.var "v"]]]] }]
}

/-- The state with the total `n` and the history `sent`. -/
def state (n : Int) (sent : List Int := []) : Val :=
  .record "S" [.int n .u8, .seq 2 (sent.map (.int · .u8))]

def add (v : Int) : Val := .variant "Add" [.int v .u8]

/-- `prog` with one function more, at the end. -/
def withFn (f : Fn) : Prog := { prog with fns := prog.fns ++ [f] }

end UltrastateGraphTest.Utils.History
