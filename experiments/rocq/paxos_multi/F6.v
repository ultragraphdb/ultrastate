From Stdlib Require Import ZArith List Bool.
Require Import Parliament Sample.
Import ListNotations.
Open Scope Z_scope.
Definition b2z (b : bool) : Z := if b then 1 else 0.
Definition stz (s : Status) : Z := match s with Idle => 0 | Trying => 1 | Polling => 2 end.
Definition unmask (f : Z -> bool) : Z := fold_right (fun q acc => if f q then acc + Z.pow 2 q else acc) 0 [0; 1; 2].
Definition enc (s : Node) : list Z :=
  [me s; outcome s 0; outcome s 1; lastTried s; nextBal s; prevBal s 0; prevBal s 1; prevDec s 0; prevDec s 1;
   stz (status s); unmask (senders s); bal (maxVote s 0); dec (maxVote s 0); bal (maxVote s 1); dec (maxVote s 1);
   unmask (quorum s); decree s 0; decree s 1; unmask (voters s 0); unmask (voters s 1)].
Definition enc_msg (m : Message) : list Z :=
  match m with
  | NextBallot t b n => [9; t; b; n]
  | LastVote t b p v k => [10; t; b; p; bal (v 0); dec (v 0); bal (v 1); dec (v 1); k 0; k 1]
  | BeginBallot t b q n d => [11; t; b; unmask q; n; d]
  | Voted t b n p => [12; t; b; n; p]
  | Success t n d => [13; t; n; d] end.
Definition part := firstn 50 (skipn 300 sample).
Definition table : list (list Z) :=
  flat_map (fun s => map (fun ec => let r := Step 3 1 false s (fst ec) in
     enc s ++ [-7] ++ snd ec ++ [-8] ++ enc (node r) ++ [-9] ++ flat_map enc_msg (out r)) events) part.
Compute (length table).
Compute table.
