# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

import re, sys
text = open(sys.argv[1]).read()
body = text[text.index("= [[") + 2:]
for row in re.findall(r"\[([-0-9;\s]+)\]", body):
    v = [int(x) for x in row.split(";")]
    n, e, r, k = v[0:7], v[7:12], v[12:19], v[19]
    ms = [v[20 + 5 * i: 25 + 5 * i] for i in range(k)]
    out = ";".join(",".join(map(str, m)) for m in ms)
    print(f"{','.join(map(str,n))} {','.join(map(str,e))} -> {','.join(map(str,r))} [{out}]")
