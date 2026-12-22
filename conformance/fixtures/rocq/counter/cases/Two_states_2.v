(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The cases of states at config/Two.cfg, part 2. *)
From Stdlib Require Import ZArith List Bool.
Import ListNotations.
Open Scope Z_scope.

(* A function on integers: its value at the keys of l, and d at any other. *)
Definition at' {A : Type} (l : list (Z * A)) (d : A) (x : Z) : A :=
  match find (fun c => Z.eqb (fst c) x) l with Some c => snd c | None => d end.
(* A set of integers. *)
Definition in' (l : list Z) (x : Z) : bool := existsb (Z.eqb x) l.
(* f with the value v at k. *)
Definition put' {A : Type} (f : Z -> A) (k : Z) (v : A) (x : Z) : A := if Z.eqb x k then v else f x.
Fixpoint every' {A : Type} (f : A -> bool) (l : list A) : bool :=
  match l with [] => true | a :: l => if f a then every' f l else false end.
Fixpoint some' {A : Type} (f : A -> bool) (l : list A) : bool :=
  match l with [] => false | a :: l => if f a then true else some' f l end.
(* Two lists hold the same elements, as eq tells them apart. *)
Definition within' {A : Type} (eq : A -> A -> bool) (k l : list A) : bool :=
  every' (fun a => some' (eq a) l) k.
Definition same_set' {A : Type} (eq : A -> A -> bool) (k l : list A) : bool :=
  if within' eq k l then within' eq l k else false.
Definition pair' {A B : Type} (f : A -> A -> bool) (g : B -> B -> bool) (x y : A * B) : bool :=
  if f (fst x) (fst y) then g (snd x) (snd y) else false.
Fixpoint seq' {A : Type} (f : A -> A -> bool) (x y : list A) : bool :=
  match x, y with
  | [], [] => true
  | a :: x, b :: y => if f a b then seq' f x y else false
  | _, _ => false
  end.
(* The cases that disagree, each as its list and its place in it, from 1. *)
Fixpoint wrong_in' (n : nat) (l : list bool) : list nat :=
  match l with [] => [] | b :: l => if b then wrong_in' (S n) l else n :: wrong_in' (S n) l end.
Fixpoint wrong' (k : nat) (lists : list (list bool)) : list (nat * nat) :=
  match lists with
  | [] => []
  | l :: rest => map (fun n => (k, n)) (wrong_in' 1 l) ++ wrong' (S k) rest
  end.

From UltraState Require Import Ranges Majority Update Finite Cluster.
From Proof Require Import Spec Exec.

#[local] Instance constants' : Constants := mkConstants 2 1.
Definition same_state' (a b : StateX) : bool :=
  if every' (fun q0' => Node_eqb ((nodesX a) q0') ((nodesX b) q0')) [0; 1] then (if same_set' Message_eqb (netX a) (netX b) then (same_set' Z.eqb (fullX a) (fullX b)) else false) else false.
Definition next_ok' (c : StateX * (StateX -> list StateX)) : bool :=
  let (x, f) := c in same_set' same_state' (nextX x) (f x).
Definition truths_ok' (c : StateX * list bool) : bool :=
  let (x, t) := c in seq' Bool.eqb [HeardOfFullX x; FullIsFullX x] t.

Definition n0' : Node := (mkNode 0 0 (-1)).
Definition n1' : Node := (mkNode 1 0 (-1)).
Definition n2' : Node := (mkNode 0 1 (-1)).
Definition n3' : Node := (mkNode 1 1 (-1)).
Definition n4' : Node := (mkNode 0 0 1).
Definition n5' : Node := (mkNode 0 1 1).
Definition n6' : Node := (mkNode 1 1 0).
Definition n7' : Node := (mkNode 1 1 1).
Definition n8' : Node := (mkNode 0 1 0).
Definition n9' : Node := (mkNode 1 0 0).
Definition n10' : Node := (mkNode 0 0 0).
Definition n11' : Node := (mkNode 1 0 1).
Definition x1352' : StateX := mkStateX (at' [(1, n3')] n4') [] [1].
Definition x1353' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 1)] [].
Definition x1354' : StateX := mkStateX (at' [(0, n1')] n2') [(Full 1 0); (Full 1 1)] [1].
Definition x1355' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1356' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 1 0)] [].
Definition x1357' : StateX := mkStateX (at' [(0, n11')] n2') [(Full 0 1)] [1].
Definition x1358' : StateX := mkStateX (fun _ : Z => n0') [(Full 1 0)] [].
Definition x1359' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 1 1)] [].
Definition x1360' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 1); (Full 1 1)] [1].
Definition x1361' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 0); (Full 0 1)] [].
Definition x1362' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 0 1)] [1].
Definition x1363' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1364' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1365' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 1 0)] [0].
Definition x1366' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 1 1)] [0].
Definition x1367' : StateX := mkStateX (fun _ : Z => n3') [] [1].
Definition x1368' : StateX := mkStateX (at' [(1, n2')] n7') [(Full 0 1)] [].
Definition x1369' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x1370' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x1371' : StateX := mkStateX (at' [(1, n0')] n2') [] [0].
Definition x1372' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 1)] [1].
Definition x1373' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 0); (Full 0 1)] [1].
Definition x1374' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 1)] [0].
Definition x1375' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 1)] [1].
Definition x1376' : StateX := mkStateX (at' [(1, n6')] n8') [] [0].
Definition x1377' : StateX := mkStateX (at' [(0, n3')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1378' : StateX := mkStateX (at' [(1, n2')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1379' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 0 1)] [].
Definition x1380' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 1 0)] [1].
Definition x1381' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 0 1); (Full 1 1)] [1].
Definition x1382' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 1 0)] [].
Definition x1383' : StateX := mkStateX (fun _ : Z => n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1384' : StateX := mkStateX (at' [(0, n1')] n2') [] [1].
Definition x1385' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 1 0); (Full 1 1)] [0].
Definition x1386' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1387' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [0].
Definition x1388' : StateX := mkStateX (at' [(1, n5')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1389' : StateX := mkStateX (at' [(0, n3')] n9') [(Full 0 0)] [0].
Definition x1390' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 1); (Full 1 1)] [].
Definition x1391' : StateX := mkStateX (at' [(0, n5')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1392' : StateX := mkStateX (fun _ : Z => n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1393' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x1394' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 0)] [1].
Definition x1395' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 1 0); (Full 1 1)] [0].
Definition x1396' : StateX := mkStateX (at' [(0, n1')] n3') [] [1].
Definition x1397' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x1398' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 0)] [0].
Definition x1399' : StateX := mkStateX (at' [(1, n5')] n8') [(Full 0 0)] [1].
Definition x1400' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 1)] [0; 1].
Definition x1401' : StateX := mkStateX (at' [(0, n2')] n5') [] [0; 1].
Definition x1402' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1403' : StateX := mkStateX (at' [(0, n6')] n7') [(Full 0 1)] [].
Definition x1404' : StateX := mkStateX (at' [(0, n0')] n5') [(Full 0 0)] [1].
Definition x1405' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 1); (Full 1 1)] [0].
Definition x1406' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [0].
Definition x1407' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1408' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x1409' : StateX := mkStateX (at' [(0, n6')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1410' : StateX := mkStateX (at' [(0, n3')] n7') [(Full 1 1)] [1].
Definition x1411' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x1412' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1413' : StateX := mkStateX (at' [(0, n3')] n8') [(Full 0 0)] [].
Definition x1414' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 0 1)] [1].
Definition x1415' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1416' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1417' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1418' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1419' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 0 0); (Full 1 0)] [].
Definition x1420' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x1421' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 1); (Full 1 1)] [].
Definition x1422' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 0)] [0].
Definition x1423' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0)] [0].
Definition x1424' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 0)] [0].
Definition x1425' : StateX := mkStateX (at' [(0, n3')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x1426' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0); (Full 0 1)] [0].
Definition x1427' : StateX := mkStateX (fun _ : Z => n2') [] [].
Definition x1428' : StateX := mkStateX (at' [(0, n1')] n3') [(Full 0 1)] [1].
Definition x1429' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1430' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0); (Full 0 1)] [1].
Definition x1431' : StateX := mkStateX (at' [(0, n5')] n8') [(Full 0 0)] [0].
Definition x1432' : StateX := mkStateX (fun _ : Z => n6') [(Full 0 1); (Full 1 1)] [1].
Definition x1433' : StateX := mkStateX (at' [(0, n3')] n9') [(Full 1 0)] [].
Definition x1434' : StateX := mkStateX (at' [(0, n3')] n6') [] [0].
Definition x1435' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 1 1)] [0; 1].
Definition x1436' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 1 0)] [].
Definition x1437' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 1 0)] [].
Definition x1438' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1439' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 1)] [1].
Definition x1440' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 1 0)] [0; 1].
Definition x1441' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [].
Definition x1442' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 1 0)] [].
Definition x1443' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 0 1)] [].
Definition x1444' : StateX := mkStateX (at' [(1, n10')] n2') [] [0].
Definition x1445' : StateX := mkStateX (at' [(0, n3')] n7') [(Full 0 1); (Full 1 1)] [].
Definition x1446' : StateX := mkStateX (at' [(1, n10')] n8') [(Full 0 0)] [0].
Definition x1447' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 1 1)] [0; 1].
Definition x1448' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x1449' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 1)] [].
Definition x1450' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 0); (Full 0 1)] [0].
Definition x1451' : StateX := mkStateX (at' [(1, n2')] n3') [(Full 1 0)] [].
Definition x1452' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x1453' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 1 1)] [0; 1].
Definition x1454' : StateX := mkStateX (at' [(1, n6')] n7') [(Full 0 1)] [1].
Definition x1455' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x1456' : StateX := mkStateX (at' [(1, n0')] n2') [(Full 0 0); (Full 1 0)] [0].
Definition x1457' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1458' : StateX := mkStateX (fun _ : Z => n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1459' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x1460' : StateX := mkStateX (at' [(1, n2')] n6') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1461' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x1462' : StateX := mkStateX (at' [(0, n6')] n9') [(Full 0 0)] [0].
Definition x1463' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [0].
Definition x1464' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 1)] [0].
Definition x1465' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x1466' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 0); (Full 0 1)] [0].
Definition x1467' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1468' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 1 1)] [0].
Definition x1469' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1470' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 1 1)] [].
Definition x1471' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 1 1)] [1].
Definition x1472' : StateX := mkStateX (fun _ : Z => n1') [(Full 0 0); (Full 0 1)] [].
Definition x1473' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 0 1); (Full 1 1)] [].
Definition x1474' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x1475' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1476' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0); (Full 1 1)] [0].
Definition x1477' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 0 1)] [0].
Definition x1478' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 1 1)] [1].
Definition x1479' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1480' : StateX := mkStateX (at' [(1, n1')] n3') [] [].
Definition x1481' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 0)] [].
Definition x1482' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 1 1)] [].
Definition x1483' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1484' : StateX := mkStateX (fun _ : Z => n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1485' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 1)] [0; 1].
Definition x1486' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x1487' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 1 0)] [].
Definition x1488' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x1489' : StateX := mkStateX (fun _ : Z => n2') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1490' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0)] [1].
Definition x1491' : StateX := mkStateX (at' [(0, n6')] n7') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1492' : StateX := mkStateX (at' [(0, n2')] n8') [] [0].
Definition x1493' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 1 0)] [0].
Definition x1494' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x1495' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1496' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 1)] [0; 1].
Definition x1497' : StateX := mkStateX (at' [(1, n2')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1498' : StateX := mkStateX (at' [(1, n3')] n5') [] [0].
Definition x1499' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 1 1)] [1].
Definition x1500' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 0)] [1].
Definition x1501' : StateX := mkStateX (at' [(1, n5')] n8') [(Full 1 1)] [].
Definition x1502' : StateX := mkStateX (fun _ : Z => n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1503' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1504' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 0); (Full 1 1)] [0].
Definition x1505' : StateX := mkStateX (at' [(0, n11')] n3') [(Full 0 1)] [1].
Definition x1506' : StateX := mkStateX (at' [(0, n3')] n9') [] [0].
Definition x1507' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 1)] [1].
Definition x1508' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 1 1)] [1].
Definition x1509' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 0 0)] [].
Definition x1510' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 0); (Full 0 1)] [].
Definition x1511' : StateX := mkStateX (at' [(1, n0')] n8') [(Full 0 1)] [].
Definition x1512' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1513' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1514' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0)] [1].
Definition x1515' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 1)] [1].
Definition x1516' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 1 0)] [1].
Definition x1517' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1518' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 0)] [].
Definition x1519' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 1 0)] [0].
Definition x1520' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1521' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 0 1)] [0].
Definition x1522' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x1523' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 1); (Full 1 1)] [0].
Definition x1524' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1525' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x1526' : StateX := mkStateX (at' [(0, n3')] n5') [(Full 0 0); (Full 1 0)] [0].
Definition x1527' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 0)] [1].
Definition x1528' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1529' : StateX := mkStateX (at' [(0, n0')] n2') [] [1].
Definition x1530' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [0].
Definition x1531' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1532' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0)] [0].
Definition x1533' : StateX := mkStateX (at' [(1, n2')] n4') [(Full 0 0); (Full 0 1)] [1].
Definition x1534' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x1535' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 1 1)] [].
Definition x1536' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1537' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 1 1)] [].
Definition x1538' : StateX := mkStateX (at' [(0, n3')] n8') [(Full 0 0); (Full 1 0)] [0].
Definition x1539' : StateX := mkStateX (at' [(1, n5')] n7') [(Full 0 0)] [0; 1].
Definition x1540' : StateX := mkStateX (fun _ : Z => n5') [] [1].
Definition x1541' : StateX := mkStateX (at' [(1, n5')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1542' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0)] [0].
Definition x1543' : StateX := mkStateX (fun _ : Z => n2') [(Full 1 1)] [1].
Definition x1544' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x1545' : StateX := mkStateX (at' [(0, n3')] n8') [(Full 0 0); (Full 1 0)] [].
Definition x1546' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 0); (Full 1 1)] [0].
Definition x1547' : StateX := mkStateX (at' [(1, n6')] n8') [] [].
Definition x1548' : StateX := mkStateX (at' [(1, n2')] n7') [(Full 1 1)] [0].
Definition x1549' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x1550' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x1551' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0)] [1].
Definition x1552' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 0 1)] [1].
Definition x1553' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 0 1)] [1].
Definition x1554' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1555' : StateX := mkStateX (at' [(0, n1')] n3') [(Full 0 1); (Full 1 1)] [1].
Definition x1556' : StateX := mkStateX (at' [(1, n0')] n6') [(Full 0 0)] [0].
Definition x1557' : StateX := mkStateX (at' [(1, n0')] n8') [] [0].
Definition x1558' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 1 1)] [1].
Definition x1559' : StateX := mkStateX (at' [(0, n1')] n3') [(Full 1 1)] [1].
Definition x1560' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1561' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 0)] [].
Definition x1562' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 0 1)] [0].
Definition x1563' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 1); (Full 1 1)] [].
Definition x1564' : StateX := mkStateX (at' [(1, n5')] n8') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x1565' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1566' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 0 1)] [0].
Definition x1567' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1568' : StateX := mkStateX (at' [(0, n3')] n5') [(Full 0 0)] [0].
Definition x1569' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0)] [1].
Definition x1570' : StateX := mkStateX (at' [(1, n3')] n8') [] [].
Definition x1571' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 0 0)] [0; 1].
Definition x1572' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 1 0); (Full 0 1)] [0].
Definition x1573' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 0)] [0; 1].
Definition x1574' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 1)] [1].
Definition x1575' : StateX := mkStateX (at' [(0, n2')] n5') [] [1].
Definition x1576' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x1577' : StateX := mkStateX (at' [(0, n4')] n5') [(Full 0 0); (Full 1 0)] [1].
Definition x1578' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 1)] [1].
Definition x1579' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 1 0); (Full 1 1)] [0].
Definition x1580' : StateX := mkStateX (at' [(0, n5')] n8') [(Full 1 0); (Full 0 1)] [1].
Definition x1581' : StateX := mkStateX (fun _ : Z => n2') [(Full 1 0)] [0].
Definition x1582' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1583' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1584' : StateX := mkStateX (at' [(1, n2')] n3') [(Full 0 0)] [0; 1].
Definition x1585' : StateX := mkStateX (fun _ : Z => n7') [(Full 0 1); (Full 1 1)] [1].
Definition x1586' : StateX := mkStateX (at' [(1, n5')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1587' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0); (Full 1 1)] [0].
Definition x1588' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0)] [].
Definition x1589' : StateX := mkStateX (at' [(1, n5')] n7') [(Full 0 0); (Full 0 1)] [].
Definition x1590' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 1)] [].
Definition x1591' : StateX := mkStateX (fun _ : Z => n3') [] [].
Definition x1592' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1593' : StateX := mkStateX (fun _ : Z => n5') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1594' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 0); (Full 1 1)] [0].
Definition x1595' : StateX := mkStateX (at' [(0, n6')] n7') [(Full 1 0)] [1].
Definition x1596' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1597' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 1)] [0].
Definition x1598' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 1 0); (Full 1 1)] [].
Definition x1599' : StateX := mkStateX (fun _ : Z => n6') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x1600' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1601' : StateX := mkStateX (at' [(0, n5')] n8') [(Full 0 1)] [0; 1].
Definition x1602' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 0 1)] [1].
Definition x1603' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 1); (Full 1 1)] [].
Definition x1604' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 0)] [].
Definition x1605' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1606' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1607' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x1608' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 1); (Full 1 1)] [0].
Definition x1609' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x1610' : StateX := mkStateX (at' [(0, n0')] n3') [] [1].
Definition x1611' : StateX := mkStateX (at' [(1, n2')] n3') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1612' : StateX := mkStateX (at' [(1, n3')] n5') [] [0; 1].
Definition x1613' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 1 0); (Full 0 1)] [0].
Definition x1614' : StateX := mkStateX (at' [(1, n5')] n8') [(Full 0 0); (Full 0 1)] [1].
Definition x1615' : StateX := mkStateX (at' [(0, n0')] n7') [] [].
Definition x1616' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 1)] [0].
Definition x1617' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1618' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1619' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0); (Full 1 1)] [0].
Definition x1620' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1621' : StateX := mkStateX (at' [(0, n3')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1622' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 1)] [].
Definition x1623' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 1 0)] [0; 1].
Definition x1624' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1625' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1626' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 0 0); (Full 1 0)] [0].
Definition x1627' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x1628' : StateX := mkStateX (at' [(1, n3')] n8') [] [1].
Definition x1629' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0); (Full 0 1)] [0].
Definition x1630' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 1 0); (Full 0 1)] [].
Definition x1631' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 1 0); (Full 0 1)] [1].
Definition x1632' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0); (Full 0 1)] [].
Definition x1633' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 0 1)] [1].
Definition x1634' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0)] [0].
Definition x1635' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1636' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 1 1)] [1].
Definition x1637' : StateX := mkStateX (at' [(0, n11')] n3') [(Full 1 1)] [1].
Definition x1638' : StateX := mkStateX (at' [(0, n1')] n2') [(Full 1 0); (Full 1 1)] [].
Definition x1639' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 1 0); (Full 0 1)] [1].
Definition x1640' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1641' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 1)] [1].
Definition x1642' : StateX := mkStateX (fun _ : Z => n2') [] [0; 1].
Definition x1643' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x1644' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1645' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x1646' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 1)] [1].
Definition x1647' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 1)] [1].
Definition x1648' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 1); (Full 1 1)] [1].
Definition x1649' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 1)] [0].
Definition x1650' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 0)] [].
Definition x1651' : StateX := mkStateX (at' [(0, n3')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1652' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1653' : StateX := mkStateX (at' [(1, n5')] n8') [] [].
Definition x1654' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 1)] [].
Definition x1655' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 1)] [0; 1].
Definition x1656' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0); (Full 0 1)] [].
Definition x1657' : StateX := mkStateX (fun _ : Z => n6') [(Full 1 0); (Full 1 1)] [0].
Definition x1658' : StateX := mkStateX (at' [(0, n2')] n7') [] [0; 1].
Definition x1659' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1660' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1661' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 1); (Full 1 1)] [1].
Definition x1662' : StateX := mkStateX (at' [(0, n2')] n3') [] [1].
Definition x1663' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0)] [1].
Definition x1664' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 1)] [0].
Definition x1665' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 1)] [0].
Definition x1666' : StateX := mkStateX (at' [(1, n5')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1667' : StateX := mkStateX (at' [(0, n5')] n8') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1668' : StateX := mkStateX (at' [(0, n3')] n7') [(Full 0 1); (Full 1 1)] [0].
Definition x1669' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x1670' : StateX := mkStateX (at' [(1, n7')] n8') [] [0; 1].
Definition x1671' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 1); (Full 1 1)] [1].
Definition x1672' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1673' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 1)] [].
Definition x1674' : StateX := mkStateX (at' [(0, n3')] n8') [(Full 1 1)] [0].
Definition x1675' : StateX := mkStateX (at' [(0, n5')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1676' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 0)] [0; 1].
Definition x1677' : StateX := mkStateX (at' [(0, n11')] n3') [] [1].
Definition x1678' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 1); (Full 1 1)] [].
Definition x1679' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 1)] [1].
Definition x1680' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 0); (Full 0 1)] [1].
Definition x1681' : StateX := mkStateX (at' [(1, n3')] n8') [] [0].
Definition x1682' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 0); (Full 1 1)] [1].
Definition x1683' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 0)] [].
Definition x1684' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 0)] [1].
Definition x1685' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0); (Full 1 0)] [].
Definition x1686' : StateX := mkStateX (at' [(1, n2')] n3') [(Full 1 1)] [0; 1].
Definition x1687' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 1); (Full 1 1)] [1].
Definition x1688' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [0].
Definition x1689' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 0 0)] [0].
Definition x1690' : StateX := mkStateX (fun _ : Z => n5') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1691' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 0 1)] [0].
Definition x1692' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1693' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 0)] [0].
Definition x1694' : StateX := mkStateX (at' [(0, n2')] n6') [] [0].
Definition x1695' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 1)] [].
Definition x1696' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x1697' : StateX := mkStateX (at' [(0, n5')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1698' : StateX := mkStateX (fun _ : Z => n0') [(Full 0 0); (Full 1 0)] [].
Definition x1699' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x1700' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x1701' : StateX := mkStateX (fun _ : Z => n3') [] [0; 1].
Definition x1702' : StateX := mkStateX (at' [(1, n5')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1703' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 0)] [0].
Definition x1704' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 0)] [1].
Definition x1705' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 1); (Full 1 1)] [0].
Definition x1706' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 1 0)] [0].
Definition x1707' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 1); (Full 1 1)] [].
Definition x1708' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 1 1)] [0].
Definition x1709' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1710' : StateX := mkStateX (at' [(0, n3')] n7') [(Full 1 0)] [0; 1].
Definition x1711' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1712' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 1 0); (Full 1 1)] [1].
Definition x1713' : StateX := mkStateX (at' [(0, n5')] n8') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1714' : StateX := mkStateX (at' [(1, n1')] n8') [] [0].
Definition x1715' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x1716' : StateX := mkStateX (fun _ : Z => n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1717' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 1); (Full 1 1)] [0].
Definition x1718' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0)] [0].
Definition x1719' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x1720' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 1)] [].
Definition x1721' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1722' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 0 0); (Full 0 1)] [1].
Definition x1723' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1724' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 0 1); (Full 1 1)] [0].
Definition x1725' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x1726' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0); (Full 1 0)] [1].
Definition x1727' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 1 1)] [1].
Definition x1728' : StateX := mkStateX (at' [(1, n2')] n7') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1729' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1730' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 0 1)] [0].
Definition x1731' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1732' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 0)] [1].
Definition x1733' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0)] [0; 1].
Definition x1734' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 1 1)] [1].
Definition x1735' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 1); (Full 1 1)] [1].
Definition x1736' : StateX := mkStateX (at' [(1, n0')] n8') [(Full 0 0)] [0].
Definition x1737' : StateX := mkStateX (at' [(0, n6')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1738' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 0)] [1].
Definition x1739' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 1); (Full 1 1)] [1].
Definition x1740' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 0); (Full 1 0)] [].
Definition x1741' : StateX := mkStateX (at' [(1, n0')] n2') [(Full 0 0)] [].
Definition x1742' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 1 1)] [].
Definition x1743' : StateX := mkStateX (at' [(1, n2')] n3') [(Full 1 0)] [0].
Definition x1744' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 0 0)] [].
Definition x1745' : StateX := mkStateX (at' [(1, n2')] n6') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1746' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 0 0)] [].
Definition x1747' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1748' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0)] [0].
Definition x1749' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0); (Full 1 1)] [1].
Definition x1750' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 1)] [0].
Definition x1751' : StateX := mkStateX (at' [(0, n11')] n3') [(Full 0 1); (Full 1 1)] [1].
Definition x1752' : StateX := mkStateX (at' [(1, n1')] n3') [(Full 1 0)] [0].
Definition x1753' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 1 1)] [].
Definition x1754' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1755' : StateX := mkStateX (at' [(0, n2')] n3') [] [0; 1].
Definition x1756' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 1 0)] [0].
Definition x1757' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0)] [0; 1].
Definition x1758' : StateX := mkStateX (at' [(1, n2')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1759' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x1760' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 1); (Full 1 1)] [].
Definition x1761' : StateX := mkStateX (at' [(1, n5')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1762' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 0); (Full 1 1)] [0].
Definition x1763' : StateX := mkStateX (at' [(0, n0')] n1') [(Full 0 1)] [].
Definition x1764' : StateX := mkStateX (fun _ : Z => n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1765' : StateX := mkStateX (at' [(0, n4')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1766' : StateX := mkStateX (fun _ : Z => n2') [] [0].
Definition x1767' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1768' : StateX := mkStateX (at' [(0, n6')] n9') [(Full 0 0); (Full 1 0)] [].
Definition x1769' : StateX := mkStateX (at' [(0, n3')] n7') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x1770' : StateX := mkStateX (at' [(0, n1')] n3') [(Full 1 0)] [1].
Definition x1771' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x1772' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x1773' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 1 1)] [0; 1].
Definition x1774' : StateX := mkStateX (at' [(1, n5')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1775' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 0); (Full 0 1)] [1].
Definition x1776' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 0); (Full 1 1)] [].
Definition x1777' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 1 0)] [0].
Definition x1778' : StateX := mkStateX (at' [(1, n0')] n8') [(Full 0 0); (Full 1 0)] [0].
Definition x1779' : StateX := mkStateX (at' [(1, n3')] n7') [] [0; 1].
Definition x1780' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 0 1)] [1].
Definition x1781' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x1782' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1783' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1784' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0)] [0].
Definition x1785' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1786' : StateX := mkStateX (fun _ : Z => n7') [(Full 0 1)] [].
Definition x1787' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 0 1); (Full 1 1)] [].
Definition x1788' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0)] [].
Definition x1789' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0); (Full 1 0)] [0].
Definition x1790' : StateX := mkStateX (fun _ : Z => n1') [(Full 0 0)] [].
Definition x1791' : StateX := mkStateX (at' [(1, n1')] n8') [(Full 1 1)] [].
Definition x1792' : StateX := mkStateX (at' [(1, n1')] n2') [(Full 1 0); (Full 1 1)] [].
Definition x1793' : StateX := mkStateX (at' [(1, n2')] n6') [] [1].
Definition x1794' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 0)] [1].
Definition x1795' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x1796' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1797' : StateX := mkStateX (at' [(1, n2')] n3') [] [1].
Definition x1798' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1799' : StateX := mkStateX (at' [(1, n5')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1800' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [].
Definition x1801' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x1802' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 1 0); (Full 0 1)] [1].
Definition x1803' : StateX := mkStateX (at' [(1, n2')] n4') [(Full 0 1); (Full 1 1)] [1].
Definition x1804' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 1)] [].
Definition x1805' : StateX := mkStateX (fun _ : Z => n6') [(Full 1 0); (Full 1 1)] [1].
Definition x1806' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1807' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 1)] [0].
Definition x1808' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 0); (Full 1 0)] [].
Definition x1809' : StateX := mkStateX (at' [(0, n1')] n5') [(Full 1 0); (Full 1 1)] [1].
Definition x1810' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 1)] [].
Definition x1811' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0)] [0; 1].
Definition x1812' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0); (Full 0 1)] [].
Definition x1813' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1814' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 1 1)] [1].
Definition x1815' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0); (Full 1 0)] [1].
Definition x1816' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 0)] [].
Definition x1817' : StateX := mkStateX (fun _ : Z => n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1818' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 1 1)] [1].
Definition x1819' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1820' : StateX := mkStateX (at' [(1, n3')] n8') [] [0; 1].
Definition x1821' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 1 0); (Full 1 1)] [1].
Definition x1822' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1823' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1824' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1825' : StateX := mkStateX (fun _ : Z => n2') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1826' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 1)] [0; 1].
Definition x1827' : StateX := mkStateX (at' [(1, n5')] n7') [(Full 0 1); (Full 1 1)] [1].
Definition x1828' : StateX := mkStateX (fun _ : Z => n1') [(Full 0 1)] [].
Definition x1829' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 1)] [1].
Definition x1830' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1831' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 1)] [].
Definition x1832' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1833' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 0)] [0].
Definition x1834' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 1)] [0].
Definition x1835' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1836' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 0); (Full 1 1)] [1].
Definition x1837' : StateX := mkStateX (at' [(0, n4')] n5') [(Full 0 1); (Full 1 1)] [1].
Definition x1838' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 0 1)] [0].
Definition x1839' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 1)] [].
Definition x1840' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1841' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 0); (Full 0 1)] [0].
Definition x1842' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1843' : StateX := mkStateX (at' [(0, n1')] n2') [] [].
Definition x1844' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1845' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0); (Full 1 1)] [1].
Definition x1846' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 0); (Full 1 1)] [1].
Definition x1847' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 1)] [0].
Definition x1848' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 0 1)] [1].
Definition x1849' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1850' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x1851' : StateX := mkStateX (fun _ : Z => n7') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1852' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 1 1)] [1].
Definition x1853' : StateX := mkStateX (fun _ : Z => n2') [(Full 1 1)] [].
Definition x1854' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1855' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x1856' : StateX := mkStateX (at' [(1, n3')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1857' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0)] [0; 1].
Definition x1858' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0)] [0].
Definition x1859' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1860' : StateX := mkStateX (at' [(1, n10')] n2') [] [].
Definition x1861' : StateX := mkStateX (at' [(0, n3')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1862' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 0 0); (Full 1 0); (Full 0 1)] [].
Definition x1863' : StateX := mkStateX (at' [(0, n1')] n2') [(Full 1 1)] [].
Definition x1864' : StateX := mkStateX (at' [(1, n0')] n2') [(Full 0 0)] [0].
Definition x1865' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x1866' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1867' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0)] [0; 1].
Definition x1868' : StateX := mkStateX (at' [(0, n11')] n3') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1869' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 1); (Full 1 1)] [].
Definition x1870' : StateX := mkStateX (at' [(1, n6')] n7') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1871' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x1872' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x1873' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1874' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x1875' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0)] [0].
Definition x1876' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 0)] [].
Definition x1877' : StateX := mkStateX (at' [(0, n7')] n8') [(Full 0 0); (Full 1 0)] [0].
Definition x1878' : StateX := mkStateX (fun _ : Z => n2') [(Full 1 0)] [].
Definition x1879' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1880' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 0 1); (Full 1 1)] [1].
Definition x1881' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x1882' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 1)] [].
Definition x1883' : StateX := mkStateX (fun _ : Z => n5') [(Full 0 0); (Full 0 1); (Full 1 1)] [0].
Definition x1884' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1885' : StateX := mkStateX (at' [(0, n3')] n6') [] [1].
Definition x1886' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 1)] [0; 1].
Definition x1887' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [0].
Definition x1888' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 1 0)] [1].
Definition x1889' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1890' : StateX := mkStateX (fun _ : Z => n2') [] [1].
Definition x1891' : StateX := mkStateX (at' [(0, n3')] n6') [] [].
Definition x1892' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1893' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1894' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 0 0); (Full 0 1)] [1].
Definition x1895' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1896' : StateX := mkStateX (fun _ : Z => n6') [] [0; 1].
Definition x1897' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1898' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 0); (Full 0 1)] [1].
Definition x1899' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 1)] [0].
Definition x1900' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x1901' : StateX := mkStateX (at' [(0, n8')] n9') [(Full 0 0); (Full 0 1)] [].
Definition x1902' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 1 0)] [0].
Definition x1903' : StateX := mkStateX (at' [(1, n6')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1904' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 1)] [0].
Definition x1905' : StateX := mkStateX (at' [(1, n3')] n4') [(Full 0 0); (Full 0 1); (Full 1 1)] [1].
Definition x1906' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 1 0)] [].
Definition x1907' : StateX := mkStateX (at' [(0, n4')] n5') [(Full 1 0)] [1].
Definition x1908' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 1 0)] [0; 1].
Definition x1909' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1910' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 0 1)] [1].
Definition x1911' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 0); (Full 1 1)] [1].
Definition x1912' : StateX := mkStateX (at' [(0, n0')] n2') [(Full 0 0)] [1].
Definition x1913' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1914' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 0)] [1].
Definition x1915' : StateX := mkStateX (fun _ : Z => n6') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1916' : StateX := mkStateX (fun _ : Z => n1') [(Full 1 1)] [].
Definition x1917' : StateX := mkStateX (at' [(0, n3')] n7') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x1918' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x1919' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1920' : StateX := mkStateX (at' [(0, n6')] n9') [(Full 0 0); (Full 1 0)] [0].
Definition x1921' : StateX := mkStateX (at' [(0, n1')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1922' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 0)] [0].
Definition x1923' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 0 0)] [0].
Definition x1924' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 1)] [1].
Definition x1925' : StateX := mkStateX (at' [(0, n1')] n2') [(Full 0 0); (Full 0 1)] [1].
Definition x1926' : StateX := mkStateX (fun _ : Z => n7') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1927' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 0 1)] [].
Definition x1928' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 0); (Full 0 1)] [0].
Definition x1929' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1930' : StateX := mkStateX (at' [(0, n2')] n5') [] [0].
Definition x1931' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1932' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1933' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1934' : StateX := mkStateX (at' [(1, n2')] n3') [(Full 1 0)] [0; 1].
Definition x1935' : StateX := mkStateX (at' [(0, n5')] n7') [(Full 0 0)] [0; 1].
Definition x1936' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 0); (Full 0 1)] [0].
Definition x1937' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 1 0)] [0; 1].
Definition x1938' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [0; 1].
Definition x1939' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1940' : StateX := mkStateX (at' [(0, n0')] n5') [] [].
Definition x1941' : StateX := mkStateX (at' [(0, n3')] n9') [(Full 1 0)] [0].
Definition x1942' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 0 0); (Full 1 1)] [1].
Definition x1943' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0); (Full 1 1)] [0; 1].
Definition x1944' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 1 0); (Full 0 1); (Full 1 1)] [].
Definition x1945' : StateX := mkStateX (fun _ : Z => n3') [(Full 1 0); (Full 1 1)] [].
Definition x1946' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 0); (Full 0 1)] [1].
Definition x1947' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 1 1)] [].
Definition x1948' : StateX := mkStateX (at' [(1, n7')] n8') [] [1].
Definition x1949' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1950' : StateX := mkStateX (at' [(0, n3')] n9') [(Full 0 0); (Full 1 0)] [0].
Definition x1951' : StateX := mkStateX (at' [(1, n6')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1952' : StateX := mkStateX (at' [(0, n2')] n6') [(Full 1 0); (Full 1 1)] [].
Definition x1953' : StateX := mkStateX (at' [(1, n5')] n8') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1954' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 1)] [1].
Definition x1955' : StateX := mkStateX (at' [(0, n6')] n7') [(Full 0 1); (Full 1 1)] [].
Definition x1956' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 1); (Full 1 1)] [0; 1].
Definition x1957' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 1 0)] [1].
Definition x1958' : StateX := mkStateX (at' [(0, n1')] n7') [] [1].
Definition x1959' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 1 0)] [1].
Definition x1960' : StateX := mkStateX (at' [(1, n6')] n8') [(Full 0 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1961' : StateX := mkStateX (fun _ : Z => n8') [(Full 1 1)] [1].
Definition x1962' : StateX := mkStateX (fun _ : Z => n2') [(Full 0 0); (Full 1 1)] [].
Definition x1963' : StateX := mkStateX (at' [(1, n10')] n8') [(Full 0 0); (Full 1 0)] [].
Definition x1964' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 0 0); (Full 1 0)] [0].
Definition x1965' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x1966' : StateX := mkStateX (at' [(1, n0')] n8') [(Full 1 0)] [0].
Definition x1967' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1968' : StateX := mkStateX (at' [(1, n2')] n5') [(Full 0 0); (Full 0 1)] [1].
Definition x1969' : StateX := mkStateX (at' [(1, n3')] n8') [(Full 0 0); (Full 1 0)] [0; 1].
Definition x1970' : StateX := mkStateX (at' [(1, n3')] n7') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1971' : StateX := mkStateX (at' [(0, n2')] n5') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1972' : StateX := mkStateX (at' [(0, n6')] n7') [(Full 0 1); (Full 1 1)] [1].
Definition x1973' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0)] [1].
Definition x1974' : StateX := mkStateX (fun _ : Z => n3') [] [0].
Definition x1975' : StateX := mkStateX (at' [(0, n5')] n6') [(Full 0 1)] [1].
Definition x1976' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 1 0); (Full 0 1); (Full 1 1)] [0; 1].
Definition x1977' : StateX := mkStateX (at' [(0, n2')] n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1978' : StateX := mkStateX (at' [(0, n0')] n2') [] [].
Definition x1979' : StateX := mkStateX (fun _ : Z => n8') [(Full 0 0); (Full 0 1)] [0; 1].
Definition x1980' : StateX := mkStateX (fun _ : Z => n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1981' : StateX := mkStateX (at' [(0, n1')] n2') [(Full 0 0)] [1].
Definition x1982' : StateX := mkStateX (at' [(1, n5')] n8') [(Full 0 0); (Full 0 1)] [0].
Definition x1983' : StateX := mkStateX (at' [(1, n6')] n7') [(Full 0 0); (Full 1 0)] [].
Definition x1984' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 0); (Full 0 1)] [0; 1].
Definition x1985' : StateX := mkStateX (at' [(1, n7')] n8') [(Full 1 1)] [1].
Definition x1986' : StateX := mkStateX (at' [(1, n2')] n7') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1987' : StateX := mkStateX (at' [(1, n2')] n8') [(Full 0 0); (Full 1 0); (Full 0 1)] [0; 1].
Definition x1988' : StateX := mkStateX (at' [(1, n3')] n5') [(Full 0 0); (Full 1 1)] [0].
Definition x1989' : StateX := mkStateX (at' [(0, n2')] n9') [(Full 1 0); (Full 0 1)] [0].
Definition x1990' : StateX := mkStateX (at' [(0, n3')] n7') [(Full 0 1); (Full 1 1)] [1].
Definition x1991' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 1 0); (Full 0 1); (Full 1 1)] [0].
Definition x1992' : StateX := mkStateX (at' [(1, n1')] n6') [(Full 0 0); (Full 1 0)] [0].
Definition x1993' : StateX := mkStateX (at' [(0, n2')] n8') [(Full 1 0); (Full 1 1)] [0; 1].
Definition x1994' : StateX := mkStateX (at' [(0, n0')] n3') [(Full 0 0); (Full 1 0); (Full 1 1)] [1].
Definition x1995' : StateX := mkStateX (at' [(0, n3')] n6') [(Full 0 0); (Full 1 0); (Full 0 1); (Full 1 1)] [1].
Definition x1996' : StateX := mkStateX (at' [(0, n0')] n7') [(Full 0 0); (Full 1 1)] [].
Definition x1997' : StateX := mkStateX (at' [(0, n2')] n7') [(Full 0 1); (Full 1 1)] [].
Definition x1998' : StateX := mkStateX (at' [(0, n5')] n8') [(Full 0 0); (Full 1 0); (Full 1 1)] [0].
Definition x1999' : StateX := mkStateX (at' [(1, n0')] n2') [(Full 1 0)] [0].

(* List 1: the successors of a state under Next *)
Definition next1' : list (StateX * (StateX -> list StateX)) := [
  (x1352', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1353', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1354', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1355', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1356', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1357', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1358', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x1359', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1360', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0])]);
  (x1361', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1362', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1363', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1364', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1365', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1366', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1367', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1368', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1369', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1370', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1371', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1372', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1373', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1374', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1375', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1376', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1377', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x1378', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1379', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1380', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1381', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1382', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1383', fun s' : StateX => [
    ]);
  (x1384', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1385', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1386', fun s' : StateX => [
    ]);
  (x1387', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1388', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1389', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1390', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1391', fun s' : StateX => [
    ]);
  (x1392', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1393', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1394', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1395', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1396', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1397', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1398', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1399', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1400', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1401', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1402', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x1403', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1404', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1405', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1406', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1407', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0])]);
  (x1408', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1409', fun s' : StateX => [
    ]);
  (x1410', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1411', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1412', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1413', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1414', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1415', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1416', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1417', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s')]);
  (x1418', fun s' : StateX => [
    ]);
  (x1419', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1420', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1421', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1422', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1423', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1424', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1425', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1426', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1427', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1428', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1429', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1430', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1431', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1432', fun s' : StateX => [
    ]);
  (x1433', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1434', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1435', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1436', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1])]);
  (x1437', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1438', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1439', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1440', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1441', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1442', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1443', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1444', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1445', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x1446', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1447', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1448', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1449', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1450', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1451', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')])].

(* List 2: the successors of a state under Next *)
Definition next2' : list (StateX * (StateX -> list StateX)) := [
  (x1452', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1453', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1454', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1455', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1456', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x1457', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1458', fun s' : StateX => [
    ]);
  (x1459', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1460', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1461', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1462', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1463', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1464', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1465', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1466', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1467', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1468', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1469', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1470', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1471', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1472', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1473', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1474', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1475', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1476', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1477', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1478', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1479', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1480', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1481', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1482', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1483', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1484', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1485', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1486', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1487', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1488', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1489', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1490', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1491', fun s' : StateX => [
    ]);
  (x1492', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1493', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1494', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1495', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1496', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1497', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1498', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1499', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1500', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1501', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1502', fun s' : StateX => [
    ]);
  (x1503', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1504', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1505', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1506', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1507', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1508', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1509', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1510', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1511', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1512', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1513', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1514', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1515', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1516', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1517', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1518', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1519', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1])]);
  (x1520', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1521', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1522', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1523', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1524', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1525', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1526', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s')]);
  (x1527', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1528', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1529', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1530', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1531', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x1532', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1533', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1534', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1535', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1536', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1537', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1538', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s')]);
  (x1539', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1540', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1541', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1542', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1543', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1544', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1545', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s')]);
  (x1546', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1547', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1548', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1549', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0])]);
  (x1550', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1551', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')])].

(* List 3: the successors of a state under Next *)
Definition next3' : list (StateX * (StateX -> list StateX)) := [
  (x1552', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1553', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1554', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1555', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1556', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1557', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1558', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1559', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1560', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1561', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1562', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1563', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1564', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1565', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1566', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1567', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1568', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1569', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1570', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1571', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1572', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1573', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1574', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1575', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1576', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1577', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1578', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1579', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1580', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1581', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1582', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1583', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1584', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1585', fun s' : StateX => [
    ]);
  (x1586', fun s' : StateX => [
    ]);
  (x1587', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1588', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1589', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1590', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1591', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1592', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1593', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1594', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1595', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1596', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1597', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1598', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1599', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1600', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1601', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1602', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1603', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1604', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1605', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1606', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x1607', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1608', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1609', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1610', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1611', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1612', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1613', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1614', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1615', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1616', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1617', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x1618', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1619', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1620', fun s' : StateX => [
    ]);
  (x1621', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s')]);
  (x1622', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1623', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1624', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1625', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1626', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1627', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x1628', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1629', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1630', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1631', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1632', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1633', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1634', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1635', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1636', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1637', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1638', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1639', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1640', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x1641', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1642', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1643', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1644', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1645', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1646', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1647', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1648', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1649', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1650', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1651', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')])].

(* List 4: the successors of a state under Next *)
Definition next4' : list (StateX * (StateX -> list StateX)) := [
  (x1652', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1653', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1654', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1655', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1656', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1657', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1658', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1659', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1660', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1661', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1662', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1663', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1664', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1665', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1666', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1667', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1668', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x1669', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x1670', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1671', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1672', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1673', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1674', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1675', fun s' : StateX => [
    ]);
  (x1676', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1677', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1678', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1679', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1680', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1681', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1682', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1683', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1684', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1685', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1686', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1687', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1688', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1689', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1690', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1691', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1692', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1693', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1694', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1695', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1696', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1697', fun s' : StateX => [
    ]);
  (x1698', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x1699', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1700', fun s' : StateX => [
    ]);
  (x1701', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1702', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1])]);
  (x1703', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1704', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1705', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1706', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1707', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1708', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1709', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1710', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1711', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1712', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1713', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1714', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1715', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1716', fun s' : StateX => [
    ]);
  (x1717', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1718', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1719', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1720', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1721', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1722', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1723', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1724', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1725', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1726', fun s' : StateX => [
    ]);
  (x1727', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1728', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1729', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1730', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1731', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x1732', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1733', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1734', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1735', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1736', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1737', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1738', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1739', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1740', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1741', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1742', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1743', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1744', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1745', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1746', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1747', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1748', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1749', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1750', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1751', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')])].

(* List 5: the successors of a state under Next *)
Definition next5' : list (StateX * (StateX -> list StateX)) := [
  (x1752', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1753', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1754', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1755', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1756', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1757', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1758', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1759', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s')]);
  (x1760', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0])]);
  (x1761', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1762', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1763', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1764', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1765', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1766', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1767', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1768', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1769', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1770', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1771', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1772', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1773', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1774', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1775', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1776', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1777', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1778', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x1779', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1780', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1781', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1782', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1783', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1784', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1785', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1786', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1787', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1788', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1789', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1790', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1791', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1792', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1793', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1794', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x1795', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1796', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1797', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1798', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1799', fun s' : StateX => [
    ]);
  (x1800', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1801', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1802', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1803', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1804', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1805', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1806', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1807', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1808', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1809', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1810', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1811', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1812', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1813', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1814', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1815', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1816', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1817', fun s' : StateX => [
    ]);
  (x1818', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1819', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1820', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1821', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1822', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1823', fun s' : StateX => [
    ]);
  (x1824', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1825', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1826', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1827', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1828', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s')]);
  (x1829', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1830', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1831', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1832', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1833', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x1834', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1835', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1836', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1837', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1838', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1839', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1840', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1841', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1842', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1843', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1844', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1845', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1846', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1847', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1848', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1849', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1850', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1851', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')])].

(* List 6: the successors of a state under Next *)
Definition next6' : list (StateX * (StateX -> list StateX)) := [
  (x1852', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1853', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1854', fun s' : StateX => [
    ]);
  (x1855', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1856', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1857', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1858', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1859', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s')]);
  (x1860', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1861', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x1862', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1863', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1864', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s')]);
  (x1865', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1866', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1867', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1868', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1869', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0])]);
  (x1870', fun s' : StateX => [
    ]);
  (x1871', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1872', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1873', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1874', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1875', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1876', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1877', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1878', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1879', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1880', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1881', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1882', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1883', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1884', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0])]);
  (x1885', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1886', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1887', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1888', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1889', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1890', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1891', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1892', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0])]);
  (x1893', fun s' : StateX => [
    ]);
  (x1894', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1895', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s')]);
  (x1896', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1897', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1898', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1899', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1900', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n4') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1901', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1902', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1903', fun s' : StateX => [
    ]);
  (x1904', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1905', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1906', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1907', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1908', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1909', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1910', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1911', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1912', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1913', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s')]);
  (x1914', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1915', fun s' : StateX => [
    ]);
  (x1916', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n11') (netX s') (fullX s')]);
  (x1917', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s')]);
  (x1918', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1919', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1920', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1921', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s')]);
  (x1922', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1923', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1924', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1925', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n11') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1926', fun s' : StateX => [
    ]);
  (x1927', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1928', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1929', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0])]);
  (x1930', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1931', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1932', fun s' : StateX => [
    ]);
  (x1933', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1934', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1935', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1936', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1937', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1938', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1939', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1940', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1941', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1942', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1943', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1944', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1945', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1946', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1947', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1948', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1949', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1950', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1951', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')])].

(* List 7: the successors of a state under Next *)
Definition next7' : list (StateX * (StateX -> list StateX)) := [
  (x1952', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1953', fun s' : StateX => [
    ]);
  (x1954', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1955', fun s' : StateX => [
    ]);
  (x1956', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1957', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1958', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1959', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1960', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1961', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1962', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n5') (netX s') (fullX s')]);
  (x1963', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1964', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1965', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1966', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')]);
  (x1967', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1968', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1969', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1970', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1971', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1972', fun s' : StateX => [
    ]);
  (x1973', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1974', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1975', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1976', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1977', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n8') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1978', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1979', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1980', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1981', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n9') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s')]);
  (x1982', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [1])]);
  (x1983', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) ((fullX s') ++ [1])]);
  (x1984', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s')]);
  (x1985', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s')]);
  (x1986', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1987', fun s' : StateX => [
    mkStateX (put' (nodesX s') 1 n8') (netX s') (fullX s')]);
  (x1988', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1]);
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1989', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s')]);
  (x1990', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x1991', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1992', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n3') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n9') (netX s') (fullX s')]);
  (x1993', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s')]);
  (x1994', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n7') (netX s') (fullX s')]);
  (x1995', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n6') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n7') (netX s') (fullX s')]);
  (x1996', fun s' : StateX => [
    mkStateX (put' (nodesX s') 0 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 0 n10') (netX s') (fullX s');
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 1)]) ((fullX s') ++ [1])]);
  (x1997', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) ((fullX s') ++ [0]);
    mkStateX (nodesX s') ((netX s') ++ [(Full 1 0)]) ((fullX s') ++ [0]);
    mkStateX (put' (nodesX s') 0 n5') (netX s') (fullX s')]);
  (x1998', fun s' : StateX => [
    ]);
  (x1999', fun s' : StateX => [
    mkStateX (nodesX s') ((netX s') ++ [(Full 0 0)]) (fullX s');
    mkStateX (put' (nodesX s') 1 n2') (netX s') (fullX s');
    mkStateX (put' (nodesX s') 1 n10') (netX s') (fullX s')])].

(* List 8: the truth of the properties in a state *)
Definition truths1' : list (StateX * list bool) := [
  (x1352', [true; true]);
  (x1353', [true; true]);
  (x1354', [true; true]);
  (x1355', [true; true]);
  (x1356', [true; true]);
  (x1357', [true; true]);
  (x1358', [true; true]);
  (x1359', [true; true]);
  (x1360', [true; true]);
  (x1361', [true; true]);
  (x1362', [true; true]);
  (x1363', [true; true]);
  (x1364', [true; true]);
  (x1365', [true; true]);
  (x1366', [true; true]);
  (x1367', [true; true]);
  (x1368', [true; true]);
  (x1369', [true; true]);
  (x1370', [true; true]);
  (x1371', [true; true]);
  (x1372', [true; true]);
  (x1373', [true; true]);
  (x1374', [true; true]);
  (x1375', [true; true]);
  (x1376', [true; true]);
  (x1377', [true; true]);
  (x1378', [true; true]);
  (x1379', [true; true]);
  (x1380', [true; true]);
  (x1381', [true; true]);
  (x1382', [true; true]);
  (x1383', [true; true]);
  (x1384', [true; true]);
  (x1385', [true; true]);
  (x1386', [true; true]);
  (x1387', [true; true]);
  (x1388', [true; true]);
  (x1389', [true; true]);
  (x1390', [true; true]);
  (x1391', [true; true]);
  (x1392', [true; true]);
  (x1393', [true; true]);
  (x1394', [true; true]);
  (x1395', [true; true]);
  (x1396', [true; true]);
  (x1397', [true; true]);
  (x1398', [true; true]);
  (x1399', [true; true]);
  (x1400', [true; true]);
  (x1401', [true; true]);
  (x1402', [true; true]);
  (x1403', [true; true]);
  (x1404', [true; true]);
  (x1405', [true; true]);
  (x1406', [true; true]);
  (x1407', [true; true]);
  (x1408', [true; true]);
  (x1409', [true; true]);
  (x1410', [true; true]);
  (x1411', [true; true]);
  (x1412', [true; true]);
  (x1413', [true; true]);
  (x1414', [true; true]);
  (x1415', [true; true]);
  (x1416', [true; true]);
  (x1417', [true; true]);
  (x1418', [true; true]);
  (x1419', [true; true]);
  (x1420', [true; true]);
  (x1421', [true; true]);
  (x1422', [true; true]);
  (x1423', [true; true]);
  (x1424', [true; true]);
  (x1425', [true; true]);
  (x1426', [true; true]);
  (x1427', [true; true]);
  (x1428', [true; true]);
  (x1429', [true; true]);
  (x1430', [true; true]);
  (x1431', [true; true]);
  (x1432', [true; true]);
  (x1433', [true; true]);
  (x1434', [true; true]);
  (x1435', [true; true]);
  (x1436', [true; true]);
  (x1437', [true; true]);
  (x1438', [true; true]);
  (x1439', [true; true]);
  (x1440', [true; true]);
  (x1441', [true; true]);
  (x1442', [true; true]);
  (x1443', [true; true]);
  (x1444', [true; true]);
  (x1445', [true; true]);
  (x1446', [true; true]);
  (x1447', [true; true]);
  (x1448', [true; true]);
  (x1449', [true; true]);
  (x1450', [true; true]);
  (x1451', [true; true])].

(* List 9: the truth of the properties in a state *)
Definition truths2' : list (StateX * list bool) := [
  (x1452', [true; true]);
  (x1453', [true; true]);
  (x1454', [true; true]);
  (x1455', [true; true]);
  (x1456', [true; true]);
  (x1457', [true; true]);
  (x1458', [true; true]);
  (x1459', [true; true]);
  (x1460', [true; true]);
  (x1461', [true; true]);
  (x1462', [true; true]);
  (x1463', [true; true]);
  (x1464', [true; true]);
  (x1465', [true; true]);
  (x1466', [true; true]);
  (x1467', [true; true]);
  (x1468', [true; true]);
  (x1469', [true; true]);
  (x1470', [true; true]);
  (x1471', [true; true]);
  (x1472', [true; true]);
  (x1473', [true; true]);
  (x1474', [true; true]);
  (x1475', [true; true]);
  (x1476', [true; true]);
  (x1477', [true; true]);
  (x1478', [true; true]);
  (x1479', [true; true]);
  (x1480', [true; true]);
  (x1481', [true; true]);
  (x1482', [true; true]);
  (x1483', [true; true]);
  (x1484', [true; true]);
  (x1485', [true; true]);
  (x1486', [true; true]);
  (x1487', [true; true]);
  (x1488', [true; true]);
  (x1489', [true; true]);
  (x1490', [true; true]);
  (x1491', [true; true]);
  (x1492', [true; true]);
  (x1493', [true; true]);
  (x1494', [true; true]);
  (x1495', [true; true]);
  (x1496', [true; true]);
  (x1497', [true; true]);
  (x1498', [true; true]);
  (x1499', [true; true]);
  (x1500', [true; true]);
  (x1501', [true; true]);
  (x1502', [true; true]);
  (x1503', [true; true]);
  (x1504', [true; true]);
  (x1505', [true; true]);
  (x1506', [true; true]);
  (x1507', [true; true]);
  (x1508', [true; true]);
  (x1509', [true; true]);
  (x1510', [true; true]);
  (x1511', [true; true]);
  (x1512', [true; true]);
  (x1513', [true; true]);
  (x1514', [true; true]);
  (x1515', [true; true]);
  (x1516', [true; true]);
  (x1517', [true; true]);
  (x1518', [true; true]);
  (x1519', [true; true]);
  (x1520', [true; true]);
  (x1521', [true; true]);
  (x1522', [true; true]);
  (x1523', [true; true]);
  (x1524', [true; true]);
  (x1525', [true; true]);
  (x1526', [true; true]);
  (x1527', [true; true]);
  (x1528', [true; true]);
  (x1529', [true; true]);
  (x1530', [true; true]);
  (x1531', [true; true]);
  (x1532', [true; true]);
  (x1533', [true; true]);
  (x1534', [true; true]);
  (x1535', [true; true]);
  (x1536', [true; true]);
  (x1537', [true; true]);
  (x1538', [true; true]);
  (x1539', [true; true]);
  (x1540', [true; true]);
  (x1541', [true; true]);
  (x1542', [true; true]);
  (x1543', [true; true]);
  (x1544', [true; true]);
  (x1545', [true; true]);
  (x1546', [true; true]);
  (x1547', [true; true]);
  (x1548', [true; true]);
  (x1549', [true; true]);
  (x1550', [true; true]);
  (x1551', [true; true])].

(* List 10: the truth of the properties in a state *)
Definition truths3' : list (StateX * list bool) := [
  (x1552', [true; true]);
  (x1553', [true; true]);
  (x1554', [true; true]);
  (x1555', [true; true]);
  (x1556', [true; true]);
  (x1557', [true; true]);
  (x1558', [true; true]);
  (x1559', [true; true]);
  (x1560', [true; true]);
  (x1561', [true; true]);
  (x1562', [true; true]);
  (x1563', [true; true]);
  (x1564', [true; true]);
  (x1565', [true; true]);
  (x1566', [true; true]);
  (x1567', [true; true]);
  (x1568', [true; true]);
  (x1569', [true; true]);
  (x1570', [true; true]);
  (x1571', [true; true]);
  (x1572', [true; true]);
  (x1573', [true; true]);
  (x1574', [true; true]);
  (x1575', [true; true]);
  (x1576', [true; true]);
  (x1577', [true; true]);
  (x1578', [true; true]);
  (x1579', [true; true]);
  (x1580', [true; true]);
  (x1581', [true; true]);
  (x1582', [true; true]);
  (x1583', [true; true]);
  (x1584', [true; true]);
  (x1585', [true; true]);
  (x1586', [true; true]);
  (x1587', [true; true]);
  (x1588', [true; true]);
  (x1589', [true; true]);
  (x1590', [true; true]);
  (x1591', [true; true]);
  (x1592', [true; true]);
  (x1593', [true; true]);
  (x1594', [true; true]);
  (x1595', [true; true]);
  (x1596', [true; true]);
  (x1597', [true; true]);
  (x1598', [true; true]);
  (x1599', [true; true]);
  (x1600', [true; true]);
  (x1601', [true; true]);
  (x1602', [true; true]);
  (x1603', [true; true]);
  (x1604', [true; true]);
  (x1605', [true; true]);
  (x1606', [true; true]);
  (x1607', [true; true]);
  (x1608', [true; true]);
  (x1609', [true; true]);
  (x1610', [true; true]);
  (x1611', [true; true]);
  (x1612', [true; true]);
  (x1613', [true; true]);
  (x1614', [true; true]);
  (x1615', [true; true]);
  (x1616', [true; true]);
  (x1617', [true; true]);
  (x1618', [true; true]);
  (x1619', [true; true]);
  (x1620', [true; true]);
  (x1621', [true; true]);
  (x1622', [true; true]);
  (x1623', [true; true]);
  (x1624', [true; true]);
  (x1625', [true; true]);
  (x1626', [true; true]);
  (x1627', [true; true]);
  (x1628', [true; true]);
  (x1629', [true; true]);
  (x1630', [true; true]);
  (x1631', [true; true]);
  (x1632', [true; true]);
  (x1633', [true; true]);
  (x1634', [true; true]);
  (x1635', [true; true]);
  (x1636', [true; true]);
  (x1637', [true; true]);
  (x1638', [true; true]);
  (x1639', [true; true]);
  (x1640', [true; true]);
  (x1641', [true; true]);
  (x1642', [true; true]);
  (x1643', [true; true]);
  (x1644', [true; true]);
  (x1645', [true; true]);
  (x1646', [true; true]);
  (x1647', [true; true]);
  (x1648', [true; true]);
  (x1649', [true; true]);
  (x1650', [true; true]);
  (x1651', [true; true])].

(* List 11: the truth of the properties in a state *)
Definition truths4' : list (StateX * list bool) := [
  (x1652', [true; true]);
  (x1653', [true; true]);
  (x1654', [true; true]);
  (x1655', [true; true]);
  (x1656', [true; true]);
  (x1657', [true; true]);
  (x1658', [true; true]);
  (x1659', [true; true]);
  (x1660', [true; true]);
  (x1661', [true; true]);
  (x1662', [true; true]);
  (x1663', [true; true]);
  (x1664', [true; true]);
  (x1665', [true; true]);
  (x1666', [true; true]);
  (x1667', [true; true]);
  (x1668', [true; true]);
  (x1669', [true; true]);
  (x1670', [true; true]);
  (x1671', [true; true]);
  (x1672', [true; true]);
  (x1673', [true; true]);
  (x1674', [true; true]);
  (x1675', [true; true]);
  (x1676', [true; true]);
  (x1677', [true; true]);
  (x1678', [true; true]);
  (x1679', [true; true]);
  (x1680', [true; true]);
  (x1681', [true; true]);
  (x1682', [true; true]);
  (x1683', [true; true]);
  (x1684', [true; true]);
  (x1685', [true; true]);
  (x1686', [true; true]);
  (x1687', [true; true]);
  (x1688', [true; true]);
  (x1689', [true; true]);
  (x1690', [true; true]);
  (x1691', [true; true]);
  (x1692', [true; true]);
  (x1693', [true; true]);
  (x1694', [true; true]);
  (x1695', [true; true]);
  (x1696', [true; true]);
  (x1697', [true; true]);
  (x1698', [true; true]);
  (x1699', [true; true]);
  (x1700', [true; true]);
  (x1701', [true; true]);
  (x1702', [true; true]);
  (x1703', [true; true]);
  (x1704', [true; true]);
  (x1705', [true; true]);
  (x1706', [true; true]);
  (x1707', [true; true]);
  (x1708', [true; true]);
  (x1709', [true; true]);
  (x1710', [true; true]);
  (x1711', [true; true]);
  (x1712', [true; true]);
  (x1713', [true; true]);
  (x1714', [true; true]);
  (x1715', [true; true]);
  (x1716', [true; true]);
  (x1717', [true; true]);
  (x1718', [true; true]);
  (x1719', [true; true]);
  (x1720', [true; true]);
  (x1721', [true; true]);
  (x1722', [true; true]);
  (x1723', [true; true]);
  (x1724', [true; true]);
  (x1725', [true; true]);
  (x1726', [true; true]);
  (x1727', [true; true]);
  (x1728', [true; true]);
  (x1729', [true; true]);
  (x1730', [true; true]);
  (x1731', [true; true]);
  (x1732', [true; true]);
  (x1733', [true; true]);
  (x1734', [true; true]);
  (x1735', [true; true]);
  (x1736', [true; true]);
  (x1737', [true; true]);
  (x1738', [true; true]);
  (x1739', [true; true]);
  (x1740', [true; true]);
  (x1741', [true; true]);
  (x1742', [true; true]);
  (x1743', [true; true]);
  (x1744', [true; true]);
  (x1745', [true; true]);
  (x1746', [true; true]);
  (x1747', [true; true]);
  (x1748', [true; true]);
  (x1749', [true; true]);
  (x1750', [true; true]);
  (x1751', [true; true])].

(* List 12: the truth of the properties in a state *)
Definition truths5' : list (StateX * list bool) := [
  (x1752', [true; true]);
  (x1753', [true; true]);
  (x1754', [true; true]);
  (x1755', [true; true]);
  (x1756', [true; true]);
  (x1757', [true; true]);
  (x1758', [true; true]);
  (x1759', [true; true]);
  (x1760', [true; true]);
  (x1761', [true; true]);
  (x1762', [true; true]);
  (x1763', [true; true]);
  (x1764', [true; true]);
  (x1765', [true; true]);
  (x1766', [true; true]);
  (x1767', [true; true]);
  (x1768', [true; true]);
  (x1769', [true; true]);
  (x1770', [true; true]);
  (x1771', [true; true]);
  (x1772', [true; true]);
  (x1773', [true; true]);
  (x1774', [true; true]);
  (x1775', [true; true]);
  (x1776', [true; true]);
  (x1777', [true; true]);
  (x1778', [true; true]);
  (x1779', [true; true]);
  (x1780', [true; true]);
  (x1781', [true; true]);
  (x1782', [true; true]);
  (x1783', [true; true]);
  (x1784', [true; true]);
  (x1785', [true; true]);
  (x1786', [true; true]);
  (x1787', [true; true]);
  (x1788', [true; true]);
  (x1789', [true; true]);
  (x1790', [true; true]);
  (x1791', [true; true]);
  (x1792', [true; true]);
  (x1793', [true; true]);
  (x1794', [true; true]);
  (x1795', [true; true]);
  (x1796', [true; true]);
  (x1797', [true; true]);
  (x1798', [true; true]);
  (x1799', [true; true]);
  (x1800', [true; true]);
  (x1801', [true; true]);
  (x1802', [true; true]);
  (x1803', [true; true]);
  (x1804', [true; true]);
  (x1805', [true; true]);
  (x1806', [true; true]);
  (x1807', [true; true]);
  (x1808', [true; true]);
  (x1809', [true; true]);
  (x1810', [true; true]);
  (x1811', [true; true]);
  (x1812', [true; true]);
  (x1813', [true; true]);
  (x1814', [true; true]);
  (x1815', [true; true]);
  (x1816', [true; true]);
  (x1817', [true; true]);
  (x1818', [true; true]);
  (x1819', [true; true]);
  (x1820', [true; true]);
  (x1821', [true; true]);
  (x1822', [true; true]);
  (x1823', [true; true]);
  (x1824', [true; true]);
  (x1825', [true; true]);
  (x1826', [true; true]);
  (x1827', [true; true]);
  (x1828', [true; true]);
  (x1829', [true; true]);
  (x1830', [true; true]);
  (x1831', [true; true]);
  (x1832', [true; true]);
  (x1833', [true; true]);
  (x1834', [true; true]);
  (x1835', [true; true]);
  (x1836', [true; true]);
  (x1837', [true; true]);
  (x1838', [true; true]);
  (x1839', [true; true]);
  (x1840', [true; true]);
  (x1841', [true; true]);
  (x1842', [true; true]);
  (x1843', [true; true]);
  (x1844', [true; true]);
  (x1845', [true; true]);
  (x1846', [true; true]);
  (x1847', [true; true]);
  (x1848', [true; true]);
  (x1849', [true; true]);
  (x1850', [true; true]);
  (x1851', [true; true])].

(* List 13: the truth of the properties in a state *)
Definition truths6' : list (StateX * list bool) := [
  (x1852', [true; true]);
  (x1853', [true; true]);
  (x1854', [true; true]);
  (x1855', [true; true]);
  (x1856', [true; true]);
  (x1857', [true; true]);
  (x1858', [true; true]);
  (x1859', [true; true]);
  (x1860', [true; true]);
  (x1861', [true; true]);
  (x1862', [true; true]);
  (x1863', [true; true]);
  (x1864', [true; true]);
  (x1865', [true; true]);
  (x1866', [true; true]);
  (x1867', [true; true]);
  (x1868', [true; true]);
  (x1869', [true; true]);
  (x1870', [true; true]);
  (x1871', [true; true]);
  (x1872', [true; true]);
  (x1873', [true; true]);
  (x1874', [true; true]);
  (x1875', [true; true]);
  (x1876', [true; true]);
  (x1877', [true; true]);
  (x1878', [true; true]);
  (x1879', [true; true]);
  (x1880', [true; true]);
  (x1881', [true; true]);
  (x1882', [true; true]);
  (x1883', [true; true]);
  (x1884', [true; true]);
  (x1885', [true; true]);
  (x1886', [true; true]);
  (x1887', [true; true]);
  (x1888', [true; true]);
  (x1889', [true; true]);
  (x1890', [true; true]);
  (x1891', [true; true]);
  (x1892', [true; true]);
  (x1893', [true; true]);
  (x1894', [true; true]);
  (x1895', [true; true]);
  (x1896', [true; true]);
  (x1897', [true; true]);
  (x1898', [true; true]);
  (x1899', [true; true]);
  (x1900', [true; true]);
  (x1901', [true; true]);
  (x1902', [true; true]);
  (x1903', [true; true]);
  (x1904', [true; true]);
  (x1905', [true; true]);
  (x1906', [true; true]);
  (x1907', [true; true]);
  (x1908', [true; true]);
  (x1909', [true; true]);
  (x1910', [true; true]);
  (x1911', [true; true]);
  (x1912', [true; true]);
  (x1913', [true; true]);
  (x1914', [true; true]);
  (x1915', [true; true]);
  (x1916', [true; true]);
  (x1917', [true; true]);
  (x1918', [true; true]);
  (x1919', [true; true]);
  (x1920', [true; true]);
  (x1921', [true; true]);
  (x1922', [true; true]);
  (x1923', [true; true]);
  (x1924', [true; true]);
  (x1925', [true; true]);
  (x1926', [true; true]);
  (x1927', [true; true]);
  (x1928', [true; true]);
  (x1929', [true; true]);
  (x1930', [true; true]);
  (x1931', [true; true]);
  (x1932', [true; true]);
  (x1933', [true; true]);
  (x1934', [true; true]);
  (x1935', [true; true]);
  (x1936', [true; true]);
  (x1937', [true; true]);
  (x1938', [true; true]);
  (x1939', [true; true]);
  (x1940', [true; true]);
  (x1941', [true; true]);
  (x1942', [true; true]);
  (x1943', [true; true]);
  (x1944', [true; true]);
  (x1945', [true; true]);
  (x1946', [true; true]);
  (x1947', [true; true]);
  (x1948', [true; true]);
  (x1949', [true; true]);
  (x1950', [true; true]);
  (x1951', [true; true])].

(* List 14: the truth of the properties in a state *)
Definition truths7' : list (StateX * list bool) := [
  (x1952', [true; true]);
  (x1953', [true; true]);
  (x1954', [true; true]);
  (x1955', [true; true]);
  (x1956', [true; true]);
  (x1957', [true; true]);
  (x1958', [true; true]);
  (x1959', [true; true]);
  (x1960', [true; true]);
  (x1961', [true; true]);
  (x1962', [true; true]);
  (x1963', [true; true]);
  (x1964', [true; true]);
  (x1965', [true; true]);
  (x1966', [true; true]);
  (x1967', [true; true]);
  (x1968', [true; true]);
  (x1969', [true; true]);
  (x1970', [true; true]);
  (x1971', [true; true]);
  (x1972', [true; true]);
  (x1973', [true; true]);
  (x1974', [true; true]);
  (x1975', [true; true]);
  (x1976', [true; true]);
  (x1977', [true; true]);
  (x1978', [true; true]);
  (x1979', [true; true]);
  (x1980', [true; true]);
  (x1981', [true; true]);
  (x1982', [true; true]);
  (x1983', [true; true]);
  (x1984', [true; true]);
  (x1985', [true; true]);
  (x1986', [true; true]);
  (x1987', [true; true]);
  (x1988', [true; true]);
  (x1989', [true; true]);
  (x1990', [true; true]);
  (x1991', [true; true]);
  (x1992', [true; true]);
  (x1993', [true; true]);
  (x1994', [true; true]);
  (x1995', [true; true]);
  (x1996', [true; true]);
  (x1997', [true; true]);
  (x1998', [true; true]);
  (x1999', [true; true])].

Definition checked' : list (list bool) := [
  map next_ok' next1';
  map next_ok' next2';
  map next_ok' next3';
  map next_ok' next4';
  map next_ok' next5';
  map next_ok' next6';
  map next_ok' next7';
  map truths_ok' truths1';
  map truths_ok' truths2';
  map truths_ok' truths3';
  map truths_ok' truths4';
  map truths_ok' truths5';
  map truths_ok' truths6';
  map truths_ok' truths7'].

Definition all_cases : bool := every' (every' (fun b : bool => b)) checked'.

Theorem agree : all_cases = true.
Proof.
  first
    [ vm_compute; reflexivity
    | let w := eval vm_compute in (wrong' 1 checked') in
      fail 1 "These cases disagree, each as (list, case):" w ].
Qed.
