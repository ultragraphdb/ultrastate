------------------------ MODULE UndeclaredAssumption ------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
\* The gate must refuse this module: no assumptions.txt lists its assumption.
\* tlapm proves every obligation.
EXTENDS Naturals

ASSUME Wrong == 1 = 2

THEOREM Same == 1 = 2
BY Wrong
=============================================================================
