-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Family

/-! Tests of size parameters. -/

namespace UltrastateGraphTest.Core.FamilyTest

open UltrastateGraph.Core

/-- A cluster of `n` nodes, `n` odd from 1 to 7: a node's index lies
below `n`, and each node holds a vote. -/
def cluster : Family where
  size := { name := "ClusterSize", lo := 1, hi := 7, pred := .cmp .eq (.rem (.var "x") 2) (.lit 1) }
  prog n := {
    domains := [{ name := "Node", lo := 0, hi := n - 1 }]
    records := [{ name := "S", fields := [("votes", .arr .bool n.toNat)] }]
    enums := [{ name := "Ev", variants := [{ name := "Vote", fields := [("who", .dom "Node")] }] },
              { name := "Out", variants := [{ name := "Quorum" }] }]
    state := "S", event := "Ev", output := "Out", outbox := 1
    fns := [{ name := "vote", kind := .action,
              body := [.match_ .event [.mk "Vote" ["who"]
                [.assign (.index (.field .state "votes") (.var "who")) (.bool true)]]] }] }

-- Checked for every size, by the kernel.
example : cluster.checks = true := by decide
#guard (cluster.at? 4).isNone && (cluster.at? 5).isSome

/-- The votes after node `who` of a cluster of `n` votes. -/
def voted (n who : Int) : Option Val :=
  (cluster.at? n).bind fun p =>
    (eval p "vote" (.record "S" [.arr (List.replicate n.toNat (.bool false))])
      (.variant "Vote" [.int who .u8])).toOption.map (·.state)

#guard voted 3 2 == some (.record "S" [.arr [.bool false, .bool false, .bool true]])
-- Node 3 lies outside a cluster of 3: the event is no value of the
-- event's type, and no input.
#guard voted 3 3 == none
#guard (cluster.at? 3).map (fun p => eval p "vote" (.record "S" [.arr (List.replicate 3 (.bool false))])
  (.variant "Vote" [.int 3 .u8])) matches some (.error (.type_ "vote" _))

-- A family whose outer domain is refused, or admits no size, does not
-- check: no statement about every size holds of nothing.
#guard !({ cluster with size := { name := "N", lo := 5, hi := 1 } } : Family).checks
#guard !({ cluster with size := { name := "N", lo := 1, hi := 3, pred := .cmp .gt (.var "x") (.lit 3) } } : Family).checks

end UltrastateGraphTest.Core.FamilyTest
