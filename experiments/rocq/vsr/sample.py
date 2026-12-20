# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

"""A seeded sample of typed nodes and events for the generated crate's model:
N=3, MaxView=1, MaxLog=1, MaxOp=1, MaxNonce=1, FirstFaulty=1, LastFaulty=2,
DiskView=TRUE, Buggy=FALSE. Writes nodes.txt, events.txt and Sample.v."""
import random
R = random.Random(20261220)
lg = lambda: R.choice([[], [0], [1]])
def node():
    return dict(me=R.randint(0, 2), nonce=R.randint(0, 1), view=R.randint(0, 1), status=R.randint(0, 2), log=lg(),
                commit=R.randint(0, 1), lastNormal=R.randint(0, 1), acked=[R.randint(0, 1) for _ in range(3)],
                svc=R.randint(0, 7), dvc=R.randint(0, 7), dvcLog=lg(), dvcNormal=R.randint(-1, 1),
                dvcCommit=R.randint(0, 1), rec=R.randint(0, 7), recView=R.randint(-1, 1), recLog=lg(),
                recCommit=R.randint(-1, 1))
nodes = [node() for _ in range(400)]
L = [[], [0], [1]]
ev = [[10, op] for op in (0, 1)] + [[11], [12], [13], [14]]
ev += [[20, t, v, op, 1, k] for t in range(3) for v in (0, 1) for op in (0, 1) for k in (0, 1)]
ev += [[21, t, v, 1, i] for t in range(3) for v in (0, 1) for i in range(3)]
ev += [[22, t, v, k] for t in range(3) for v in (0, 1) for k in (0, 1)]
ev += [[23, t, v, i] for t in range(3) for v in (0, 1) for i in range(3)]
ev += [[24, R.randint(0, 2), R.randint(0, 1), R.choice(L), R.randint(0, 1), R.randint(0, 1), R.randint(0, 2)] for _ in range(60)]
ev += [[25, t, v, l, k] for t in range(3) for v in (0, 1) for l in L for k in (0, 1)]
ev += [[26, t, i, 1] for t in range(3) for i in range(3)]
ev += [[27, R.randint(0, 2), R.randint(0, 1), 1, R.choice(L), R.randint(-1, 1), R.randint(0, 2)] for _ in range(60)]
flat = lambda xs: sum(([len(x)] + x if isinstance(x, list) else [x] for x in xs), [])
def nflat(n):
    return flat([n["me"], n["nonce"], n["view"], n["status"], n["log"], n["commit"], n["lastNormal"]]) + n["acked"] + \
           flat([n["svc"], n["dvc"], n["dvcLog"], n["dvcNormal"], n["dvcCommit"], n["rec"], n["recView"], n["recLog"], n["recCommit"]])
open("nodes.txt", "w").write("".join(" ".join(map(str, nflat(n))) + "\n" for n in nodes))
open("events.txt", "w").write("".join(" ".join(map(str, flat(e))) + "\n" for e in ev))
z = lambda x: f"({x})" if x < 0 else str(x)
lt = lambda l: "[" + "; ".join(map(str, l)) + "]"
mask = lambda m: f"(mask {m})"
def nterm(n):
    st = ["Normal", "ViewChange", "Recovering"][n["status"]]
    a = n["acked"]
    return (f"mkNode {n['me']} {n['nonce']} {n['view']} {st} {lt(n['log'])} {n['commit']} {n['lastNormal']} "
            f"(fun j => if j =? 0 then {a[0]} else if j =? 1 then {a[1]} else {a[2]}) {mask(n['svc'])} {mask(n['dvc'])} "
            f"{lt(n['dvcLog'])} {z(n['dvcNormal'])} {n['dvcCommit']} {mask(n['rec'])} {z(n['recView'])} {lt(n['recLog'])} {z(n['recCommit'])}")
def eterm(e):
    c = e[0]
    if c == 10: return f"ClientRequest {e[1]}"
    if c in (11, 12, 13, 14): return ["Timeout", "SendCommit", "SendDoViewChange", "Crash"][c - 11]
    m = {20: lambda: f"Prepare {e[1]} {e[2]} {e[3]} {e[4]} {e[5]}", 21: lambda: f"PrepareOk {e[1]} {e[2]} {e[3]} {e[4]}",
         22: lambda: f"Commit {e[1]} {e[2]} {e[3]}", 23: lambda: f"StartViewChange {e[1]} {e[2]} {e[3]}",
         24: lambda: f"DoViewChange {e[1]} {e[2]} {lt(e[3])} {e[4]} {e[5]} {e[6]}",
         25: lambda: f"StartView {e[1]} {e[2]} {lt(e[3])} {e[4]}", 26: lambda: f"Recovery {e[1]} {e[2]} {e[3]}",
         27: lambda: f"RecoveryResponse {e[1]} {e[2]} {e[3]} {lt(e[4])} {z(e[5])} {e[6]}"}[c]()
    return f"Msg ({m})"
with open("Sample.v", "w") as f:
    f.write("From Stdlib Require Import ZArith List Bool.\nRequire Import Vsr.\nImport ListNotations.\nOpen Scope Z_scope.\n")
    f.write("Definition mask (m : Z) : Z -> bool := fun q => Z.testbit m q && (0 <=? q).\n")
    f.write("Definition sample : list Node := [\n  " + ";\n  ".join(nterm(n) for n in nodes) + "].\n")
    f.write("Definition events : list (Event * list Z) := [\n  " +
            ";\n  ".join(f"({eterm(e)}, [{'; '.join(z(x) for x in flat(e))}])" for e in ev) + "].\n")
print(len(nodes), "nodes,", len(ev), "events,", len(nodes) * len(ev), "rows")
