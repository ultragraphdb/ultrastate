-------------------------- MODULE UnprovedCitation --------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
\* The gate must refuse this module: it cites a theorem the specification only
\* states. tlapm proves every obligation.
EXTENDS Specification

THEOREM Zero == \A n \in Nat : n + 0 = n
BY Stated
=============================================================================
