-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0

/-! An `example` proved by `native_decide`, which adds no declaration and
logs no warning, and so escapes both `lake exe axioms` and a build with
warnings as errors: the proof scan of scripts/test-lean.sh must name it.
Built only by `scripts/test-lean.sh`, never by `lake build`. -/

namespace UltrastateGraphFixture.Axioms.ExampleNativeDecide

example : 2 ^ 10 = 1024 := by native_decide

end UltrastateGraphFixture.Axioms.ExampleNativeDecide
