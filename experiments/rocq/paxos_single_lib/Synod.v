(* SynodPriest.tla and SynodCluster.tla in Rocq, by the rules of the earlier
   translations and three more:
   R17 a string-valued field over a fixed set {"a", "b"} -> an inductive type
       with a boolean equality
   R18 CHOOSE x \in S : P(x), S a finite range and P decidable -> the first x
       of S in order with P(x); faithful wherever P has one solution
   R19 a record set with a distinguished element ({NoVote} \cup [...]) -> one
       record type; NoVote is a value of it *)
From Stdlib Require Import ZArith Lia List Bool FinFun Setoid.
From UltraState Require Import Ranges Majority Update Tactic.
Import ListNotations.
Open Scope Z_scope.

Section Spec.
Variable N MaxBallot MaxDecree : Z.
Variable Buggy : bool.

Definition ballots : list Z := zr 0 MaxBallot.
(* The members and majorities come from the shared library, over N. *)
Local Abbreviation priests := (members N).
Local Abbreviation Priest := (Member N).
Local Abbreviation card := (Majority.card N).
Local Abbreviation majb := (Majority.majb N).
Local Abbreviation subsetb := (Majority.subsetb N).
Local Abbreviation MajP := (Majority.MajP N).
Local Abbreviation priests_in := (members_in N).
Local Abbreviation priests_nodup := (members_nodup N).
Local Abbreviation maj_mono := (Majority.maj_mono N).
Local Abbreviation maj_b := (Majority.maj_b N).
Local Abbreviation majorities_meet := (Majority.majorities_meet N).
Local Abbreviation subsetb_spec := (Majority.subsetb_spec N).
Local Abbreviation maj_subset := (Majority.maj_subset N).
Definition Ballot (x : Z) : Prop := 0 <= x <= MaxBallot.
Definition Decree (x : Z) : Prop := 0 <= x <= MaxDecree.
Definition NoBallot : Z := -1.
Definition NoDecree : Z := -1.

Inductive Status := Idle | Trying | Polling.
Definition st_eqb (a b : Status) : bool :=
  match a, b with Idle, Idle | Trying, Trying | Polling, Polling => true | _, _ => false end.

Record Slot := mkSlot { got : bool; bal : Z; dec : Z }.
Definition NoVote : Slot := mkSlot false NoBallot NoDecree.

Record Node := mkNode {
  me : Z; outcome : Z; lastTried : Z; prevBal : Z; prevDec : Z; nextBal : Z;
  status : Status; prevVotes : Z -> Slot; quorum : Z -> bool; voters : Z -> bool; decree : Z }.

Inductive Message :=
| NextBallot (to b : Z) | LastVote (to b pst vbal vdec : Z) | BeginBallot (to b d : Z)
| Voted (to b pst : Z) | Success (to d : Z).
Definition to_of (m : Message) : Z :=
  match m with NextBallot t _ | LastVote t _ _ _ _ | BeginBallot t _ _ | Voted t _ _ | Success t _ => t end.

Inductive Event :=
| TryNewBallot (b : Z) | SendNextBallot (to : Z) | SendBeginBallot (to : Z) | SendSuccess (to : Z)
| StartPolling (q : Z -> bool) (d : Z) | SendLastVote | SendVoted | Succeed | Forget
| ENextBallot (to b : Z) | ELastVote (to b pst vbal vdec : Z) | EBeginBallot (to b d : Z)
| EVoted (to b pst : Z) | ESuccess (to d : Z).
Definition of_message (m : Message) : Event :=
  match m with
  | NextBallot t b => ENextBallot t b | LastVote t b p vb vd => ELastVote t b p vb vd
  | BeginBallot t b d => EBeginBallot t b d | Voted t b p => EVoted t b p | Success t d => ESuccess t d end.

Definition InitNode (p : Z) : Node :=
  mkNode p NoDecree NoBallot NoBallot NoDecree NoBallot Idle (fun _ => NoVote) (fun _ => false) (fun _ => false) NoDecree.
Definition Owner (b : Z) : Z := b mod N.
Definition Senders (s : Node) (p : Z) : bool := got (prevVotes s p).
Definition HasBal (s : Node) (p : Z) : bool := got (prevVotes s p) && negb (bal (prevVotes s p) =? NoBallot).
Definition MaxVoteBal (s : Node) : Z :=
  if existsb (HasBal s) priests
  then choose ballots (fun x =>
         existsb (fun p => HasBal s p && (bal (prevVotes s p) =? x)) priests &&
         forallb (fun p => negb (HasBal s p) || (bal (prevVotes s p) <=? x)) priests)
  else NoBallot.
Definition MaxVoteDec (s : Node) : Z :=
  let mb := MaxVoteBal s in
  let top p := HasBal s p && (bal (prevVotes s p) =? mb) in
  if mb =? NoBallot then NoDecree
  else dec (prevVotes s (choose priests (fun p => top p && forallb (fun x => negb (top x)) (zr 0 (p - 1))))).

Record Out := mkOut { node : Node; out : list Message }.
Definition Quiet (s : Node) : Out := mkOut s [].
Definition Send (s : Node) (m : Message) : Out := mkOut s [m].
Definition Blank (s : Node) : Node :=
  mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) Idle (fun _ => NoVote)
         (fun _ => false) (fun _ => false) NoDecree.

Definition Step (s : Node) (e : Event) : Out :=
  match e with
  | TryNewBallot b =>
      if (lastTried s <? b) && (Owner b =? me s)
      then let t := Blank s in
           Quiet (mkNode (me t) (outcome t) b (prevBal t) (prevDec t) (nextBal t) Trying (prevVotes t) (quorum t) (voters t) (decree t))
      else Quiet s
  | SendNextBallot t =>
      if st_eqb (status s) Trying && negb (lastTried s =? NoBallot)
      then Send s (NextBallot t (lastTried s)) else Quiet s
  | ENextBallot _ b =>
      if nextBal s <=? b
      then Quiet (mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) b (status s) (prevVotes s) (quorum s) (voters s) (decree s))
      else Quiet s
  | SendLastVote =>
      if prevBal s <? nextBal s
      then Send s (LastVote (Owner (nextBal s)) (nextBal s) (me s) (prevBal s) (prevDec s)) else Quiet s
  | ELastVote _ b pst vb vd =>
      if st_eqb (status s) Trying && (b =? lastTried s)
      then Quiet (mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) (status s)
                         (fun x => if x =? pst then mkSlot true vb vd else prevVotes s x) (quorum s) (voters s) (decree s))
      else Quiet s
  | StartPolling q d =>
      if st_eqb (status s) Trying && majb q && subsetb q (Senders s)
      then Quiet (mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) Polling (prevVotes s)
                         q (fun _ => false) (if MaxVoteDec s =? NoDecree then d else MaxVoteDec s))
      else Quiet s
  | SendBeginBallot t =>
      if st_eqb (status s) Polling && quorum s t && negb (lastTried s =? NoBallot) && negb (decree s =? NoDecree)
      then Send s (BeginBallot t (lastTried s) (decree s)) else Quiet s
  | EBeginBallot _ b d =>
      if (Buggy || (b =? nextBal s)) && (prevBal s <? b)
      then Quiet (mkNode (me s) (outcome s) (lastTried s) b d (nextBal s) (status s) (prevVotes s) (quorum s) (voters s) (decree s))
      else Quiet s
  | SendVoted =>
      if negb (prevBal s =? NoBallot) then Send s (Voted (Owner (prevBal s)) (prevBal s) (me s)) else Quiet s
  | EVoted _ b pst =>
      if st_eqb (status s) Polling && (b =? lastTried s)
      then Quiet (mkNode (me s) (outcome s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) (status s) (prevVotes s)
                         (quorum s) (fun x => voters s x || (x =? pst)) (decree s))
      else Quiet s
  | Succeed =>
      if st_eqb (status s) Polling && (outcome s =? NoDecree) && subsetb (quorum s) (voters s) && negb (decree s =? NoDecree)
      then Quiet (mkNode (me s) (decree s) (lastTried s) (prevBal s) (prevDec s) (nextBal s) (status s) (prevVotes s) (quorum s) (voters s) (decree s))
      else Quiet s
  | SendSuccess t =>
      if negb (outcome s =? NoDecree) then Send s (Success t (outcome s)) else Quiet s
  | ESuccess _ d =>
      if outcome s =? NoDecree
      then Quiet (mkNode (me s) d (lastTried s) (prevBal s) (prevDec s) (nextBal s) (status s) (prevVotes s) (quorum s) (voters s) (decree s))
      else Quiet s
  | Forget => Quiet (Blank s)
  end.

Record State := mkState { nodes : Z -> Node; net : Message -> Prop; votes : Z -> Z * Z -> Prop }.

Definition Take (p : Z) (e : Event) (st st' : State) : Prop :=
  let s := nodes st p in
  let r := Step s e in
  (node r <> s \/ ~ (forall m, In m (out r) -> net st m)) /\
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ In m (out r)) /\
  (forall a x, votes st' a x <->
     if negb (prevBal (node r) =? prevBal s) && (a =? p)
     then votes st a x \/ x = (prevBal (node r), prevDec (node r)) else votes st a x).

Definition ChosenAt (st : State) (b v : Z) : Prop := MajP (fun a => votes st a (b, v)).
Definition Consistent (st : State) : Prop :=
  forall p q, Priest p -> Priest q -> outcome (nodes st p) <> NoDecree -> outcome (nodes st q) <> NoDecree ->
    outcome (nodes st p) = outcome (nodes st q).
Definition OutcomeChosen (st : State) : Prop :=
  forall p, Priest p -> outcome (nodes st p) <> NoDecree -> exists b, Ballot b /\ ChosenAt st b (outcome (nodes st p)).

Lemma st_eqb_eq : forall a b, st_eqb a b = true <-> a = b.
Proof. intros [] []; simpl; split; intro H; congruence. Qed.
Arguments Owner : simpl never.
Arguments MaxVoteDec : simpl never.
Arguments MaxVoteBal : simpl never.

(* Take without its stuttering guard: the per-event lemmas assume only the
   next-state equations, which Take implies. *)
Definition TakeEq (p : Z) (e : Event) (st st' : State) : Prop :=
  (forall q, nodes st' q = upd (nodes st) p (node (Step (nodes st p) e)) q) /\
  (forall m, net st' m <-> net st m \/ In m (out (Step (nodes st p) e))) /\
  (forall a x, votes st' a x <->
     if negb (prevBal (node (Step (nodes st p) e)) =? prevBal (nodes st p)) && (a =? p)
     then votes st a x \/ x = (prevBal (node (Step (nodes st p) e)), prevDec (node (Step (nodes st p) e)))
     else votes st a x).
Lemma take_eq : forall p e st st', Take p e st st' -> TakeEq p e st st'.
Proof. unfold Take, TakeEq. intros p e st st' [_ [H1 [H2 H3]]]. auto. Qed.
Definition Init (st : State) : Prop :=
  (forall p, Priest p -> nodes st p = InitNode p) /\ (forall m, ~ net st m) /\ (forall a x, ~ votes st a x).
End Spec.
