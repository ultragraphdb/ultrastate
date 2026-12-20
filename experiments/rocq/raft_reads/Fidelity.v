From Stdlib Require Import ZArith List Bool.
Require Import RaftReads.
Import ListNotations.
Open Scope Z_scope.

(* The model's size: N = 3, MaxTerm = MaxIndex = MaxRead = 1, Buggy = FALSE. *)
Definition N := 3. Definition MT := 1. Definition MI := 1. Definition MR := 1.
Definition r01 := [0; 1]. Definition r012 := [0; 1; 2].
Definition mask (a : Z) : Z -> bool := fun q => (0 <=? q) && Z.testbit a q.
Definition unmask (f : Z -> bool) : Z :=
  fold_right (fun q acc => if f q then acc + Z.pow 2 q else acc) 0 r012.

Definition events : list (Event * list Z) :=
  flat_map (fun t => map (fun r => (Raft t r, [0; t; r; 0; 0])) r01) r01
  ++ [(Ask, [1; 0; 0; 0; 0]); (Restart, [2; 0; 0; 0; 0])]
  ++ flat_map (fun to => flat_map (fun fr => flat_map (fun t => flat_map (fun rd =>
       [(ECheck to fr t rd, [3; to; fr; t; rd]); (EAnswer to fr t rd, [4; to; fr; t; rd])])
       r01) r01) r012) r012.

Definition nodes_all : list Node :=
  flat_map (fun me => flat_map (fun tm => flat_map (fun rdy => flat_map (fun sn =>
    flat_map (fun dn => flat_map (fun ix => map (fun a => mkNode me tm rdy sn dn ix (mask a))
      [0; 1; 2; 3; 4; 5; 6; 7]) r01) r01) r01) r01) r01) r012.

Definition enc (s : Node) : list Z :=
  [me s; term s; ready s; sent s; done s; index s; unmask (answers s)].
Definition enc_msg (m : Message) : list Z :=
  match m with Check a b c d => [3; a; b; c; d] | Answer a b c d => [4; a; b; c; d] end.

Definition table : list (list Z) :=
  flat_map (fun s => map (fun ec => let r := Step N MR false s (fst ec) in
     enc s ++ snd ec ++ enc (node r) ++ [Z.of_nat (length (out r))] ++ flat_map enc_msg (out r))
     events) nodes_all.

Compute (length table).
Compute table.
