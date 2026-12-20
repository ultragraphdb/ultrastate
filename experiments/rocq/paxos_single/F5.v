From Stdlib Require Import ZArith List Bool.
Require Import Synod NodesSample.
Import ListNotations.
Open Scope Z_scope.
(* The model's size: N = 3, MaxBallot = MaxDecree = 1, Buggy = FALSE. *)
Definition r012 := [0; 1; 2].
Definition events : list (Event * list Z) :=
  map (fun b => (TryNewBallot b, [0; b])) [0; 1]
  ++ map (fun t => (SendNextBallot t, [1; t])) r012
  ++ map (fun t => (SendBeginBallot t, [2; t])) r012
  ++ map (fun t => (SendSuccess t, [3; t])) r012
  ++ flat_map (fun q => map (fun d => (StartPolling (mask q) d, [4; q; d])) [0; 1]) [0; 1; 2; 3; 4; 5; 6; 7]
  ++ [(SendLastVote, [5]); (SendVoted, [6]); (Succeed, [7]); (Forget, [8])]
  ++ flat_map (fun t => map (fun b => (ENextBallot t b, [9; t; b])) [0; 1]) r012
  ++ flat_map (fun t => flat_map (fun b => flat_map (fun p => flat_map (fun vb => map (fun vd =>
       (ELastVote t b p vb vd, [10; t; b; p; vb; vd])) [-1; 0; 1]) [-1; 0; 1]) r012) [0; 1]) r012
  ++ flat_map (fun t => flat_map (fun b => map (fun d => (EBeginBallot t b d, [11; t; b; d])) [0; 1]) [0; 1]) r012
  ++ flat_map (fun t => flat_map (fun b => map (fun p => (EVoted t b p, [12; t; b; p])) r012) [0; 1]) r012
  ++ flat_map (fun t => map (fun d => (ESuccess t d, [13; t; d])) [0; 1]) r012.
Definition b2z (b : bool) : Z := if b then 1 else 0.
Definition stz (s : Status) : Z := match s with Idle => 0 | Trying => 1 | Polling => 2 end.
Definition unmask (f : Z -> bool) : Z := fold_right (fun q acc => if f q then acc + Z.pow 2 q else acc) 0 r012.
Definition enc (s : Node) : list Z :=
  [me s; outcome s; lastTried s; prevBal s; prevDec s; nextBal s; stz (status s)]
  ++ flat_map (fun p => let v := prevVotes s p in [b2z (got v); bal v; dec v]) r012
  ++ [unmask (quorum s); unmask (voters s); decree s].
Definition enc_msg (m : Message) : list Z :=
  match m with
  | NextBallot t b => [9; t; b] | LastVote t b p vb vd => [10; t; b; p; vb; vd]
  | BeginBallot t b d => [11; t; b; d] | Voted t b p => [12; t; b; p] | Success t d => [13; t; d] end.
Definition part := firstn 50 (skipn 250 sample).
Definition table : list (list Z) :=
  flat_map (fun s => map (fun ec => let r := Step 3 1 false s (fst ec) in
     enc s ++ [-7] ++ snd ec ++ [-8] ++ enc (node r) ++ [-9] ++ flat_map enc_msg (out r)) events) part.
Compute (length table).
Compute table.
