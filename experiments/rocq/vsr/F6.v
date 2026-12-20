From Stdlib Require Import ZArith List Bool.
Require Import Vsr Sample.
Import ListNotations.
Open Scope Z_scope.
Definition stz (s : Status) : Z := match s with Normal => 0 | ViewChange => 1 | Recovering => 2 end.
Definition unmask (f : Z -> bool) : Z := fold_right (fun q acc => if f q then acc + Z.pow 2 q else acc) 0 [0; 1; 2].
Definition lg (l : list Z) : list Z := Z.of_nat (length l) :: l.
Definition enc (s : Node) : list Z :=
  [me s; nonce s; view s; stz (status s)] ++ lg (log s) ++ [commit s; lastNormal s; acked s 0; acked s 1; acked s 2;
   unmask (svcFrom s); unmask (dvcFrom s)] ++ lg (dvcLog s) ++ [dvcNormal s; dvcCommit s; unmask (recFrom s); recView s]
  ++ lg (recLog s) ++ [recCommit s].
Definition enc_msg (m : Message) : list Z :=
  match m with
  | Prepare t v op n k => [20; t; v; op; n; k] | PrepareOk t v n i => [21; t; v; n; i]
  | Commit t v k => [22; t; v; k] | StartViewChange t v i => [23; t; v; i]
  | DoViewChange t v l vn k i => [24; t; v] ++ lg l ++ [vn; k; i]
  | StartView t v l k => [25; t; v] ++ lg l ++ [k] | Recovery t i x => [26; t; i; x]
  | RecoveryResponse t v x l k j => [27; t; v; x] ++ lg l ++ [k; j] end.
Definition part := firstn 50 (skipn 300 sample).
Definition table : list (list Z) :=
  flat_map (fun s => map (fun ec => let r := Step 3 1 1 1 1 2 true false s (fst ec) in
     enc s ++ [-7] ++ snd ec ++ [-8] ++ enc (node r) ++ [-9] ++ flat_map enc_msg (out r)) events) part.
Compute (length table).
Compute table.
