# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

import re, sys
text = open(sys.argv[1]).read()
body = text[text.index("= [[") + 2:]
for row in re.findall(r"\[([-0-9;\s]+)\]", body):
    v = [int(x) for x in row.split(";")]
    n, e, r, k = v[0:5], v[5:10], v[10:15], v[15]
    ms = [v[16 + 5 * i: 21 + 5 * i] for i in range(k)]
    print(f"{','.join(map(str,n))} {','.join(map(str,e))} -> {','.join(map(str,r))} [{';'.join(','.join(map(str,m)) for m in ms)}]")
