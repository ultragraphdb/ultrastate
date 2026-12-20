# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

import re, sys
text = open(sys.argv[1]).read()
body = text[text.index("= [[") + 2:]
for row in re.findall(r"\[([-0-9;\s]+)\]", body):
    v = [int(x) for x in row.split(";")]
    a, b, c = v.index(-7), v.index(-8), v.index(-9)
    j = lambda xs: ",".join(map(str, xs))
    print(f"{j(v[:a])} {j(v[a+1:b])} -> {j(v[b+1:c])} [{j(v[c+1:])}]")
