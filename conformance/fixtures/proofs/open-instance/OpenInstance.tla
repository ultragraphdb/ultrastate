---------------------------- MODULE OpenInstance ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
\* The gate must refuse this module: it cites a theorem of an instance whose
\* assumption does not hold there.
EXTENDS Naturals

B == INSTANCE Bounded WITH C <- 0

THEOREM Wrong == 0 # 0
BY B!NotZero
=============================================================================
