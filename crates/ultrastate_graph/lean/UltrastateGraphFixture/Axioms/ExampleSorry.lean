-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0

/-! An `example` proved by `sorry`, which adds no declaration and so escapes
`lake exe axioms`: building it with warnings as errors must fail, and the
proof scan of scripts/test-lean.sh must name it. Built only by
`scripts/test-lean.sh`, never by `lake build`. -/

namespace UltrastateGraphFixture.Axioms.ExampleSorry

example : 2 + 2 = 4 := by sorry

end UltrastateGraphFixture.Axioms.ExampleSorry
