(* ParliamentLegislator.tla and ParliamentCluster.tla in Rocq, by the rules
   of the earlier translations (R1-R19); one more:
   R20 a function over a finite index set, [k \in Number |-> e(k)], as a
       Rocq function Z -> T; EXCEPT ![k] = v as an update at k. Equality is
       only ever taken on the index set, by the check and by the proofs. *)
From Stdlib Require Import ZArith Lia List Bool FinFun Setoid.
Import ListNotations.
Open Scope Z_scope.

Section Spec.
Variable N MaxBallot MaxDecree MaxNumber : Z.
Variable Buggy : bool.

Definition zr (lo hi : Z) : list Z := map (fun k => lo + Z.of_nat k) (seq 0 (Z.to_nat (hi - lo + 1))).
Definition legislators : list Z := zr 0 (N - 1).
Definition numbers : list Z := zr 0 MaxNumber.
Definition Legislator (x : Z) : Prop := 0 <= x <= N - 1.
Definition Ballot (x : Z) : Prop := 0 <= x <= MaxBallot.
Definition Decree (x : Z) : Prop := 0 <= x <= MaxDecree.
Definition Number (x : Z) : Prop := 0 <= x <= MaxNumber.
Definition OliveDay : Z := 0.

Inductive Status := Idle | Trying | Polling.
Definition st_eqb (a b : Status) : bool :=
  match a, b with Idle, Idle | Trying, Trying | Polling, Polling => true | _, _ => false end.

Record Vote := mkVote { bal : Z; dec : Z }.
Definition NoVote : Vote := mkVote (-1) (-1).
Definition updf {A : Type} (f : Z -> A) (k : Z) (v : A) : Z -> A := fun x => if x =? k then v else f x.

Record Node := mkNode {
  me : Z; outcome : Z -> Z; lastTried : Z; nextBal : Z; prevBal : Z -> Z; prevDec : Z -> Z;
  status : Status; senders : Z -> bool; maxVote : Z -> Vote; quorum : Z -> bool;
  decree : Z -> Z; voters : Z -> Z -> bool }.

Inductive Message :=
| NextBallot (to b n : Z)
| LastVote (to b pst : Z) (vote : Z -> Vote) (known : Z -> Z)
| BeginBallot (to b : Z) (q : Z -> bool) (num d : Z)
| Voted (to b num pst : Z)
| Success (to num d : Z).
Definition to_of (m : Message) : Z :=
  match m with NextBallot t _ _ | LastVote t _ _ _ _ | BeginBallot t _ _ _ _ | Voted t _ _ _ | Success t _ _ => t end.

Inductive Event :=
| TryNewBallot (b : Z) | Propose (num d : Z) | Forget
| ENextBallot (to b n : Z) | ELastVote (to b pst : Z) (vote : Z -> Vote) (known : Z -> Z)
| EBeginBallot (to b : Z) (q : Z -> bool) (num d : Z) | EVoted (to b num pst : Z) | ESuccess (to num d : Z).
Definition of_message (m : Message) : Event :=
  match m with
  | NextBallot t b n => ENextBallot t b n | LastVote t b p v k => ELastVote t b p v k
  | BeginBallot t b q n d => EBeginBallot t b q n d | Voted t b n p => EVoted t b n p
  | Success t n d => ESuccess t n d end.

Definition InitNode (p : Z) : Node :=
  mkNode p (fun _ => -1) (-1) (-1) (fun _ => -1) (fun _ => -1) Idle (fun _ => false) (fun _ => NoVote)
         (fun _ => false) (fun _ => -1) (fun _ _ => false).
Definition Owner (b : Z) : Z := b mod N.
Definition card (f : Z -> bool) : Z := Z.of_nat (length (filter f legislators)).
Definition majb (f : Z -> bool) : bool := N <? 2 * card f.
Definition subsetb (a b : Z -> bool) : bool := forallb (fun p => negb (a p) || b p) legislators.
Definition choose (l : list Z) (P : Z -> bool) : Z := match find P l with Some x => x | None => 0 end.
Definition Prefix (s : Node) : Z :=
  if forallb (fun k => negb (outcome s k =? -1)) numbers then MaxNumber
  else choose numbers (fun k => (outcome s k =? -1) && forallb (fun j => negb (outcome s j =? -1)) (zr 0 (k - 1))) - 1.
Definition Taken (s : Node) (k : Z) : bool :=
  negb (dec (maxVote s k) =? -1) || negb (outcome s k =? -1) || negb (decree s k =? -1).
Definition Reported (s : Node) (n k : Z) : Vote :=
  if (k <=? n) || negb (outcome s k =? -1) then NoVote else mkVote (prevBal s k) (prevDec s k).
Definition Known (s : Node) (n k : Z) : Z := if Buggy || (k <=? n) then -1 else outcome s k.

Record Out := mkOut { node : Node; out : list Message }.
Definition Quiet (s : Node) : Out := mkOut s [].
Definition Send (s : Node) (m : Message) : Out := mkOut s [m].
Definition Blank (s : Node) : Node :=
  mkNode (me s) (outcome s) (lastTried s) (nextBal s) (prevBal s) (prevDec s) Idle (fun _ => false)
         (fun _ => NoVote) (fun _ => false) (fun _ => -1) (fun _ _ => false).

Definition Step (s : Node) (e : Event) : Out :=
  match e with
  | TryNewBallot b =>
      if (lastTried s <? b) && (Owner b =? me s)
      then let t := Blank s in
           mkOut (mkNode (me t) (outcome t) b (nextBal t) (prevBal t) (prevDec t) Trying (senders t) (maxVote t)
                         (quorum t) (decree t) (voters t))
                 (map (fun k => NextBallot k b (Prefix s)) legislators)
      else Quiet s
  | ENextBallot _ b n =>
      if nextBal s <? b
      then Send (mkNode (me s) (outcome s) (lastTried s) b (prevBal s) (prevDec s) (status s) (senders s)
                        (maxVote s) (quorum s) (decree s) (voters s))
                (LastVote (Owner b) b (me s) (fun k => Reported s n k) (fun k => Known s n k))
      else Quiet s
  | ELastVote _ b pst vote known =>
      let snd := fun x => senders s x || (x =? pst) in
      let mv := fun k => if bal (maxVote s k) <? bal (vote k) then vote k else maxVote s k in
      let oc := fun k => if outcome s k =? -1 then known k else outcome s k in
      if st_eqb (status s) Trying && (b =? lastTried s)
      then if majb snd
           then Quiet (mkNode (me s) oc (lastTried s) (nextBal s) (prevBal s) (prevDec s) Polling snd mv snd (decree s) (voters s))
           else Quiet (mkNode (me s) oc (lastTried s) (nextBal s) (prevBal s) (prevDec s) (status s) snd mv (quorum s) (decree s) (voters s))
      else Quiet s
  | Propose num d =>
      let dc := if negb (dec (maxVote s num) =? -1) then dec (maxVote s num)
                else if existsb (fun k => (num <? k) && Taken s k) numbers then OliveDay
                else if negb (d =? OliveDay) && forallb (fun k => negb (k <? num) || Taken s k) numbers then d
                else -1 in
      if st_eqb (status s) Polling && negb (lastTried s =? -1) && (decree s num =? -1) && (outcome s num =? -1) && negb (dc =? -1)
      then mkOut (mkNode (me s) (outcome s) (lastTried s) (nextBal s) (prevBal s) (prevDec s) (status s) (senders s)
                         (maxVote s) (quorum s) (updf (decree s) num dc) (voters s))
                 (map (fun k => BeginBallot k (lastTried s) (quorum s) num dc) legislators)
      else Quiet s
  | EBeginBallot _ b q num d =>
      if q (me s) && (b =? nextBal s) && (prevBal s num <? b)
      then Send (mkNode (me s) (outcome s) (lastTried s) (nextBal s) (updf (prevBal s) num b) (updf (prevDec s) num d)
                        (status s) (senders s) (maxVote s) (quorum s) (decree s) (voters s))
                (Voted (Owner b) b num (me s))
      else Quiet s
  | EVoted _ b num pst =>
      let vt := updf (voters s) num (fun x => voters s num x || (x =? pst)) in
      if st_eqb (status s) Polling && (b =? lastTried s)
      then if (outcome s num =? -1) && negb (decree s num =? -1) && subsetb (quorum s) (vt num)
           then mkOut (mkNode (me s) (updf (outcome s) num (decree s num)) (lastTried s) (nextBal s) (prevBal s)
                              (prevDec s) (status s) (senders s) (maxVote s) (quorum s) (decree s) vt)
                      (map (fun k => Success k num (decree s num)) legislators)
           else Quiet (mkNode (me s) (outcome s) (lastTried s) (nextBal s) (prevBal s) (prevDec s) (status s)
                              (senders s) (maxVote s) (quorum s) (decree s) vt)
      else Quiet s
  | ESuccess _ num d =>
      if outcome s num =? -1
      then Quiet (mkNode (me s) (updf (outcome s) num d) (lastTried s) (nextBal s) (prevBal s) (prevDec s) (status s)
                         (senders s) (maxVote s) (quorum s) (decree s) (voters s))
      else Quiet s
  | Forget => Quiet (Blank s)
  end.
(* ParliamentCluster: the state, Take and Init (rules R1 to R20). votes[p][k]
   is a set of pairs per legislator and decree number. *)
Record State := mkState { nodes : Z -> Node; net : Message -> Prop; votes : Z -> Z -> Z * Z -> Prop }.
Definition upd (f : Z -> Node) (p : Z) (v : Node) (q : Z) : Node := if q =? p then v else f q.
Definition Moved (r s : Node) (k : Z) : bool :=
  negb (prevBal r k =? prevBal s k) || negb (prevDec r k =? prevDec s k).

Definition Take (p : Z) (e : Event) (st st' : State) : Prop :=
  let s := nodes st p in
  let r := Step s e in
  (node r <> s \/ ~ (forall m, In m (out r) -> net st m)) /\
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ In m (out r)) /\
  (forall a k x, votes st' a k x <->
     if (a =? p) && Moved (node r) s k
     then votes st a k x \/ x = (prevBal (node r) k, prevDec (node r) k) else votes st a k x).

Definition MajP (P : Z -> Prop) : Prop :=
  exists l, NoDup l /\ (forall q, In q l -> Legislator q /\ P q) /\ N < 2 * Z.of_nat (length l).

(* The finite-set library, as for the Synod. *)
Lemma maj_mono : forall P Q : Z -> Prop,
  (forall q, Legislator q -> P q -> Q q) -> MajP P -> MajP Q.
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
Lemma legislators_in : forall q, In q legislators <-> Legislator q.
Proof. intros q. unfold legislators, Legislator. rewrite zr_in. lia. Qed.
Lemma numbers_in : forall k, In k numbers <-> Number k.
Proof. intros k. unfold numbers, Number. rewrite zr_in. lia. Qed.
Lemma legislators_nodup : NoDup legislators.
Proof. unfold legislators, zr. apply Injective_map_NoDup; [|apply seq_NoDup]. intros a b H. lia. Qed.
Lemma legislators_length : 0 <= N -> Z.of_nat (length legislators) = N.
Proof. intros. unfold legislators, zr. rewrite length_map, length_seq. lia. Qed.
Lemma maj_b : forall f, majb f = true -> MajP (fun q => f q = true).
Proof.
  unfold majb, card. intros f H. apply Z.ltb_lt in H.
  exists (filter f legislators). split; [apply NoDup_filter, legislators_nodup|]. split; [|exact H].
  intros q Hq. apply filter_In in Hq. destruct Hq as [Hin Hf]. split; [apply legislators_in; exact Hin|exact Hf].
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
  exists a, Legislator a /\ P a /\ Q a.
Proof.
  intros P Q HN [l1 [D1 [M1 N1]]] [l2 [D2 [M2 N2]]].
  destruct (existsb (fun x => if in_dec Z.eq_dec x l2 then true else false) l1) eqn:E.
  - apply existsb_exists in E. destruct E as [a [Ha Hb]]. destruct (in_dec Z.eq_dec a l2) as [Hi|]; [|discriminate].
    exists a. destruct (M1 a Ha), (M2 a Hi). auto.
  - exfalso. assert (Hd : forall a, In a l1 -> ~ In a l2).
    { intros a Ha Hi. assert (existsb (fun x => if in_dec Z.eq_dec x l2 then true else false) l1 = true).
      { apply existsb_exists. exists a. split; [exact Ha|]. destruct (in_dec Z.eq_dec a l2); [reflexivity|contradiction]. }
      congruence. }
    assert (Hi : incl (l1 ++ l2) legislators).
    { intros a Ha. apply legislators_in. apply in_app_iff in Ha. destruct Ha as [Ha|Ha]; [apply (M1 a Ha)|apply (M2 a Ha)]. }
    pose proof (NoDup_incl_length (nodup_app_disjoint l1 l2 D1 D2 Hd) Hi) as L. rewrite length_app in L. pose proof (legislators_length HN). lia.
Qed.
Lemma st_eqb_eq : forall a b, st_eqb a b = true <-> a = b.
Proof. intros [] []; simpl; split; intro H; congruence. Qed.
Lemma subsetb_spec : forall a b, subsetb a b = true -> forall p, Legislator p -> a p = true -> b p = true.
Proof.
  unfold subsetb. intros a b H p Hp Ha. rewrite forallb_forall in H.
  specialize (H p (proj2 (legislators_in p) Hp)). rewrite Ha in H. simpl in H. exact H.
Qed.
Lemma choose_in : forall l P, In (choose l P) l \/ choose l P = 0.
Proof. intros l P. unfold choose. destruct (find P l) eqn:E; [left; apply find_some in E; tauto | right; reflexivity]. Qed.
Lemma in_map_send : forall (f : Z -> Message) m, In m (map f legislators) <-> exists k, Legislator k /\ m = f k.
Proof.
  intros f m. rewrite in_map_iff. split.
  - intros [k [Hk Hin]]. exists k. split; [apply legislators_in; exact Hin|congruence].
  - intros [k [Hk ->]]. exists k. split; [reflexivity|apply legislators_in; exact Hk].
Qed.
Arguments subsetb : simpl never.
Arguments Owner : simpl never.
Arguments majb : simpl never.
Arguments zr : simpl never.
Arguments Prefix : simpl never.

Definition TakeEq (p : Z) (e : Event) (st st' : State) : Prop :=
  (forall q, nodes st' q = upd (nodes st) p (node (Step (nodes st p) e)) q) /\
  (forall m, net st' m <-> net st m \/ In m (out (Step (nodes st p) e))) /\
  (forall a k x, votes st' a k x <->
     if (a =? p) && Moved (node (Step (nodes st p) e)) (nodes st p) k
     then votes st a k x \/ x = (prevBal (node (Step (nodes st p) e)) k, prevDec (node (Step (nodes st p) e)) k)
     else votes st a k x).
Lemma take_eq : forall p e st st', Take p e st st' -> TakeEq p e st st'.
Proof. unfold Take, TakeEq. intros p e st st' [_ [H1 [H2 H3]]]. auto. Qed.
Definition Init (st : State) : Prop :=
  (forall p, Legislator p -> nodes st p = InitNode p) /\ (forall m, ~ net st m) /\ (forall a k x, ~ votes st a k x).
End Spec.
