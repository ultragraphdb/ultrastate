# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

import re, sys
text = open(sys.argv[1]).read()
body = text[text.index("= [[") + 2:]
for row in re.findall(r"\[([-0-9; ]+)\]", body):
    v = [int(x) for x in row.split(";")]
    n, e, r, o = v[0:5], v[5:8], v[8:13], v[13:15]
    out = "-" if o == [-9, -9] else f"{o[0]},{o[1]}"
    print(f"{','.join(map(str,n))} {','.join(map(str,e))} -> {','.join(map(str,r))} {out}")
