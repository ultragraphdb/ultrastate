-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraphTest.Utils.History

/-! Tests of ghost state erased: from a program, a value, an outcome. -/

namespace UltrastateGraphTest.Core.EraseTest

open UltrastateGraph.Core
open UltrastateGraphTest.Utils

-- A program erased keeps its functions and records, without ghost updates.
#guard (History.prog.erase.fn? "add").map (·.body.length) == some 2
#guard History.prog.erase.records.length == History.prog.records.length

-- A value erased: each ghost field's value replaced, every other field
-- kept.
#guard (History.state 3 [3]).erase History.prog == .record "S" [.int 3 .u8, Val.erased]
#guard (Val.arr [History.state 3 [3]]).erase History.prog == .arr [.record "S" [.int 3 .u8, Val.erased]]
#guard (History.add 3).erase History.prog == History.add 3

-- The erased program on the erased state: the erased outcome.
#guard (eval History.prog.erase "handle" ((History.state 3 [3]).erase History.prog) (History.add 5)).toOption ==
  some ((⟨History.state 5 [3, 5], [.variant "Sum" [.int 5 .u8]], none⟩ : Outcome).erase History.prog)

-- Where the ghost program stops in a ghost update, the erased program runs
-- on.
#guard (eval History.prog "handle" (History.state 5 [3, 5]) (History.add 1)).toOption.isNone
#guard (eval History.prog.erase "handle" ((History.state 5 [3, 5]).erase History.prog) (History.add 1)).toOption ==
  some ⟨.record "S" [.int 1 .u8, Val.erased], [.variant "Sum" [.int 1 .u8]], none⟩

end UltrastateGraphTest.Core.EraseTest
