From Stdlib Require Import ZArith List Bool.
Require Import RaftSessions.
Import ListNotations.
Open Scope Z_scope.
(* The model's size: N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE. *)
Definition tab (a b : Z) : Z -> Z := fun x => if x =? 0 then a else b.
Definition tabs : list (Z * Z) := [(0,0); (0,1); (1,0); (1,1)].
Definition events : list (Event * list Z) :=
  map (fun c => (Apply c 1, [0; c; 1; 0; 0])) [0; 1]
  ++ map (fun t => (Ship t, [1; t; 0; 0; 0])) [0; 1]
  ++ [(Restart, [2; 0; 0; 0; 0])]
  ++ flat_map (fun t => flat_map (fun a => map (fun ab =>
       (ESnapshot t a (tab (fst ab) (snd ab)), [3; t; a; fst ab; snd ab])) tabs) [0; 1; 2]) [0; 1].
Definition nodes_all : list Node :=
  flat_map (fun me => flat_map (fun pos => flat_map (fun ab => map (fun r =>
    mkNode me pos (tab (fst ab) (snd ab)) r) [false; true]) tabs) [0; 1; 2]) [0; 1].
Definition b2z (b : bool) : Z := if b then 1 else 0.
Definition enc (s : Node) : list Z := [me s; pos s; last s 0; last s 1; b2z (run s)].
Definition enc_msg (m : Message) : list Z := match m with Snapshot t a l => [3; t; a; l 0; l 1] end.
Definition table : list (list Z) :=
  flat_map (fun s => map (fun ec => let r := Step 2 false s (fst ec) in
     enc s ++ snd ec ++ enc (node r) ++ [Z.of_nat (length (out r))] ++ flat_map enc_msg (out r))
     events) nodes_all.
Compute (length table).
Compute table.
