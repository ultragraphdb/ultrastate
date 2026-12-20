From Stdlib Require Import ZArith List Bool.
Require Import RaftTransfer.
Import ListNotations.
Open Scope Z_scope.

Definition b2z (b : bool) : Z := if b then 1 else 0.
Definition zs (lo hi : Z) : list Z := map Z.of_nat (seq (Z.to_nat lo) (S (Z.to_nat (hi - lo)))).
Definition zr (lo hi : Z) : list Z := map (fun k => k + lo) (zs 0 (hi - lo)).

(* The model's size: N = 2, MaxTerm = 2, Buggy = FALSE. *)
Definition events : list (Event * list Z) :=
  flat_map (fun t => map (fun l => (Raft t l, [0; t; b2z l])) [false; true]) (zr 0 2)
  ++ map (fun s => (Transfer s, [1; s; 0])) (zr 0 1)
  ++ map (fun s => (Holds s, [2; s; 0])) (zr 0 1)
  ++ [(Abort, [3; 0; 0]); (Restart, [4; 0; 0])]
  ++ flat_map (fun to => map (fun t => (ETimeoutNow to t, [5; to; t])) (zr 0 2)) (zr 0 1).

Definition nodes_all : list Node :=
  flat_map (fun me => flat_map (fun tm => flat_map (fun l => flat_map (fun tg =>
    map (fun st => mkNode me tm l tg st) [false; true]) (zr (-1) 1)) [false; true]) (zr 0 2)) (zr 0 1).

Definition enc (s : Node) : list Z := [me s; term s; b2z (leads s); target s; b2z (stand s)].
Definition enc_out (o : list Message) : list Z :=
  match o with [] => [-9; -9] | TimeoutNow to t :: _ => [to; t] end.

Definition table : list (list Z) :=
  flat_map (fun s => map (fun ec => let r := Step false s (fst ec) in
     enc s ++ snd ec ++ enc (node r) ++ enc_out (out r)) events) nodes_all.

Compute (length table).
Compute table.
