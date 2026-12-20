(* SynodPriest.tla and SynodCluster.tla in Rocq, by the rules of the earlier
   translations and three more:
   R17 a string-valued field over a fixed set {"a", "b"} -> an inductive type
       with a boolean equality
   R18 CHOOSE x \in S : P(x), S a finite range and P decidable -> the first x
       of S in order with P(x); faithful wherever P has one solution
   R19 a record set with a distinguished element ({NoVote} \cup [...]) -> one
       record type; NoVote is a value of it *)
From Stdlib Require Import ZArith Lia List Bool FinFun Setoid.
Import ListNotations.
Open Scope Z_scope.

Section Spec.
Variable N MaxBallot MaxDecree : Z.
Variable Buggy : bool.

Definition zr (lo hi : Z) : list Z := map (fun k => lo + Z.of_nat k) (seq 0 (Z.to_nat (hi - lo + 1))).
Definition priests : list Z := zr 0 (N - 1).
Definition ballots : list Z := zr 0 MaxBallot.
Definition Priest (x : Z) : Prop := 0 <= x <= N - 1.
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
Definition card (f : Z -> bool) : Z := Z.of_nat (length (filter f priests)).
Definition majb (f : Z -> bool) : bool := N <? 2 * card f.
Definition subsetb (a b : Z -> bool) : bool := forallb (fun p => negb (a p) || b p) priests.
Definition Senders (s : Node) (p : Z) : bool := got (prevVotes s p).
Definition HasBal (s : Node) (p : Z) : bool := got (prevVotes s p) && negb (bal (prevVotes s p) =? NoBallot).
Definition choose (l : list Z) (P : Z -> bool) : Z := match find P l with Some x => x | None => 0 end.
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
Definition upd (f : Z -> Node) (p : Z) (v : Node) (q : Z) : Node := if q =? p then v else f q.

Definition Take (p : Z) (e : Event) (st st' : State) : Prop :=
  let s := nodes st p in
  let r := Step s e in
  (node r <> s \/ ~ (forall m, In m (out r) -> net st m)) /\
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ In m (out r)) /\
  (forall a x, votes st' a x <->
     if negb (prevBal (node r) =? prevBal s) && (a =? p)
     then votes st a x \/ x = (prevBal (node r), prevDec (node r)) else votes st a x).

Definition MajP (P : Z -> Prop) : Prop :=
  exists l, NoDup l /\ (forall q, In q l -> Priest q /\ P q) /\ N < 2 * Z.of_nat (length l).
Definition ChosenAt (st : State) (b v : Z) : Prop := MajP (fun a => votes st a (b, v)).
Definition Consistent (st : State) : Prop :=
  forall p q, Priest p -> Priest q -> outcome (nodes st p) <> NoDecree -> outcome (nodes st q) <> NoDecree ->
    outcome (nodes st p) = outcome (nodes st q).
Definition OutcomeChosen (st : State) : Prop :=
  forall p, Priest p -> outcome (nodes st p) <> NoDecree -> exists b, Ballot b /\ ChosenAt st b (outcome (nodes st p)).

(* The finite-set library: the majority lemmas of raft_reads, and the one
   every quorum proof rests on, that two majorities meet. *)
Lemma maj_mono : forall P Q : Z -> Prop,
  (forall q, Priest q -> P q -> Q q) -> MajP P -> MajP Q.
Proof.
  intros P Q H [l [Hd [Hm Hn]]]. exists l. split; [exact Hd|]. split; [|exact Hn].
  intros q Hq. destruct (Hm q Hq) as [Hs Hp]. split; [exact Hs| apply H; assumption].
Qed.
Lemma zr_in : forall k lo hi, In k (zr lo hi) <-> lo <= k <= hi.
Proof.
  intros k lo hi. unfold zr. rewrite in_map_iff. split.
  - intros [j [Hj Hin]]. apply in_seq in Hin. lia.
  - intros H. exists (Z.to_nat (k - lo)). split; [lia|]. apply in_seq. lia.
Qed.
Lemma priests_in : forall q, In q priests <-> Priest q.
Proof. intros q. unfold priests, Priest. rewrite zr_in. lia. Qed.
Lemma priests_nodup : NoDup priests.
Proof. unfold priests, zr. apply Injective_map_NoDup; [|apply seq_NoDup]. intros a b H. lia. Qed.
Lemma priests_length : 0 <= N -> Z.of_nat (length priests) = N.
Proof. intros. unfold priests, zr. rewrite length_map, length_seq. lia. Qed.
Lemma maj_b : forall f, majb f = true -> MajP (fun q => f q = true).
Proof.
  unfold majb, card. intros f H. apply Z.ltb_lt in H.
  exists (filter f priests). split; [apply NoDup_filter, priests_nodup|]. split; [|exact H].
  intros q Hq. apply filter_In in Hq. destruct Hq as [Hin Hf]. split; [apply priests_in; exact Hin|exact Hf].
Qed.
Lemma nodup_app_disjoint : forall (l1 l2 : list Z), NoDup l1 -> NoDup l2 ->
  (forall a, In a l1 -> ~ In a l2) -> NoDup (l1 ++ l2).
Proof.
  induction l1 as [|x l1 IH]; intros l2 H1 H2 Hd; simpl; [exact H2|].
  inversion H1; subst. constructor.
  - rewrite in_app_iff. intros [Hx|Hx]; [contradiction|]. exact (Hd x (or_introl eq_refl) Hx).
  - apply IH; auto. intros a Ha. apply Hd. right. exact Ha.
Qed.
Lemma majorities_meet : forall P Q : Z -> Prop, 0 <= N -> MajP P -> MajP Q ->
  exists a, Priest a /\ P a /\ Q a.
Proof.
  intros P Q HN [l1 [D1 [M1 N1]]] [l2 [D2 [M2 N2]]].
  destruct (existsb (fun x => if in_dec Z.eq_dec x l2 then true else false) l1) eqn:E.
  - apply existsb_exists in E. destruct E as [a [Ha Hb]]. destruct (in_dec Z.eq_dec a l2) as [Hi|]; [|discriminate].
    exists a. destruct (M1 a Ha), (M2 a Hi). auto.
  - exfalso. assert (Hd : forall a, In a l1 -> ~ In a l2).
    { intros a Ha Hi. assert (existsb (fun x => if in_dec Z.eq_dec x l2 then true else false) l1 = true).
      { apply existsb_exists. exists a. split; [exact Ha|]. destruct (in_dec Z.eq_dec a l2); [reflexivity|contradiction]. }
      congruence. }
    assert (Hi : incl (l1 ++ l2) priests).
    { intros a Ha. apply priests_in. apply in_app_iff in Ha. destruct Ha as [Ha|Ha]; [apply (M1 a Ha)|apply (M2 a Ha)]. }
    pose proof (NoDup_incl_length (nodup_app_disjoint l1 l2 D1 D2 Hd) Hi) as L. rewrite length_app in L. pose proof (priests_length HN). lia.
Qed.

Lemma st_eqb_eq : forall a b, st_eqb a b = true <-> a = b.
Proof. intros [] []; simpl; split; intro H; congruence. Qed.
Lemma subsetb_spec : forall a b, subsetb a b = true -> forall p, Priest p -> a p = true -> b p = true.
Proof.
  unfold subsetb. intros a b H p Hp Ha. rewrite forallb_forall in H.
  specialize (H p (proj2 (priests_in p) Hp)). rewrite Ha in H. simpl in H. exact H.
Qed.
Arguments subsetb : simpl never.
Arguments Owner : simpl never.
Arguments MaxVoteDec : simpl never.
Arguments MaxVoteBal : simpl never.
Arguments majb : simpl never.
Arguments zr : simpl never.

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
