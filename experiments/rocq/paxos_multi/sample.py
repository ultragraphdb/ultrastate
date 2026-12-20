# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0

"""A seeded sample of typed nodes and events for N=3, MaxBallot=MaxDecree=MaxNumber=1.
Writes nodes.txt and events.txt for the Rust lister, and Sample.v for Rocq."""
import random
R = random.Random(20261220)
o = lambda: R.randint(-1, 1)
def node():
    return ([R.randint(0, 2), o(), o(), o(), o(), o(), o(), o(), o(), R.randint(0, 2), R.randint(0, 7),
             o(), o(), o(), o(), R.randint(0, 7), o(), o(), R.randint(0, 7), R.randint(0, 7)])
# me, outcome0..1, lastTried, nextBal, prevBal0..1, prevDec0..1, status, senders,
# maxVote0 (bal,dec), maxVote1 (bal,dec), quorum, decree0..1, voters0..1
nodes = [node() for _ in range(400)]
ev = [[0, b] for b in (0, 1)] + [[1, n, d] for n in (0, 1) for d in (0, 1)] + [[2]]
ev += [[9, t, b, n] for t in range(3) for b in (0, 1) for n in (-1, 0, 1)]
ev += [[10, R.randint(0, 2), R.randint(0, 1), R.randint(0, 2), o(), o(), o(), o(), o(), o()] for _ in range(60)]
ev += R.sample([[11, t, b, q, n, d] for t in range(3) for b in (0, 1) for q in range(8) for n in (0, 1) for d in (0, 1)], 64)
ev += [[12, t, b, n, p] for t in range(3) for b in (0, 1) for n in (0, 1) for p in range(3)]
ev += [[13, t, n, d] for t in range(3) for n in (0, 1) for d in (0, 1)]
open("nodes.txt", "w").write("".join(" ".join(map(str, v)) + "\n" for v in nodes))
open("events.txt", "w").write("".join(" ".join(map(str, v)) + "\n" for v in ev))
z = lambda x: f"({x})" if x < 0 else str(x)
fn = lambda a, b: f"(fun k => if k =? 0 then {z(a)} else {z(b)})"
vt = lambda b0, d0, b1, d1: f"(fun k => if k =? 0 then mkVote {z(b0)} {z(d0)} else mkVote {z(b1)} {z(d1)})"
mask = lambda m: f"(mask {m})"
def nterm(v):
    st = ["Idle", "Trying", "Polling"][v[9]]
    return (f"mkNode {v[0]} {fn(v[1], v[2])} {z(v[3])} {z(v[4])} {fn(v[5], v[6])} {fn(v[7], v[8])} {st} {mask(v[10])} "
            f"{vt(*v[11:15])} {mask(v[15])} {fn(v[16], v[17])} (fun k => if k =? 0 then mask {v[18]} else mask {v[19]})")
def eterm(e):
    c = e[0]
    if c == 0: return f"TryNewBallot {e[1]}"
    if c == 1: return f"Propose {e[1]} {e[2]}"
    if c == 2: return "Forget"
    if c == 9: return f"ENextBallot {e[1]} {e[2]} {z(e[3])}"
    if c == 10: return f"ELastVote {e[1]} {e[2]} {e[3]} {vt(*e[4:8])} {fn(e[8], e[9])}"
    if c == 11: return f"EBeginBallot {e[1]} {e[2]} {mask(e[3])} {e[4]} {e[5]}"
    if c == 12: return f"EVoted {e[1]} {e[2]} {e[3]} {e[4]}"
    if c == 13: return f"ESuccess {e[1]} {e[2]} {e[3]}"
with open("Sample.v", "w") as f:
    f.write("From Stdlib Require Import ZArith List Bool.\nRequire Import Parliament.\nImport ListNotations.\nOpen Scope Z_scope.\n")
    f.write("Definition mask (m : Z) : Z -> bool := fun q => Z.testbit m q && (0 <=? q).\n")
    f.write("Definition sample : list (Node) := [\n  " + ";\n  ".join(nterm(v) for v in nodes) + "].\n")
    f.write("Definition events : list (Event * list Z) := [\n  " +
            ";\n  ".join(f"({eterm(e)}, [{'; '.join(z(x) for x in e)}])" for e in ev) + "].\n")
print(len(nodes), "nodes,", len(ev), "events,", len(nodes) * len(ev), "rows")
