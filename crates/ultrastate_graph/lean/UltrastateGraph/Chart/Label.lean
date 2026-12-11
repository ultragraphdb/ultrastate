-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Check
import UltrastateGraph.Chart.Semantics

/-!
Labels identify a chart's outcomes. `Chart.outcomes` lists the identity of
every outcome of every item, `pass` among them; `labels_unique` proves that
a well-formed chart lists none twice, from the notation's rules alone: no
state declared twice, no signal named twice in a state, every item naming
a signal, no guard twice in a choice, and `else` no guard. Since every name
is an identifier, a label as `GRAPH.label` prints it reads back to its
identity, and `labels_printed_unique` proves no printed label repeats.
-/

namespace UltrastateGraph.Chart

mutual
/-- The identities of an outcome's ways through, for state `s` and the
item's first signal `sig`, after guards `gs`. -/
def Outcome.trans (s sig : String) (gs : List String) : Outcome → List Tran
  | .choice _ bs => bs.trans s sig gs
  | _ => [⟨s, sig, gs⟩]

/-- The identities of a choice's branches. -/
def Branches.trans (s sig : String) (gs : List String) : Branches → List Tran
  | .guard g o rest => o.trans s sig (gs ++ [g]) ++ rest.trans s sig gs
  | .else_ o => o.trans s sig (gs ++ ["else"])
end

/-- The identities of every outcome of a chart, in declaration order. -/
def Chart.outcomes (c : Chart) : List Tran :=
  c.states.flatMap fun d => d.handlers.flatMap fun h => h.outcome.trans d.name (h.signals.headD "") []

section Lemmas

theorem firstDup_cons {x : String} {xs : List String} (h : firstDup (x :: xs) = none) :
    x ∉ xs ∧ firstDup xs = none := by
  simp only [firstDup] at h
  split at h
  · cases h
  · rename_i hx
    exact ⟨fun hm => hx (List.elem_eq_true_of_mem hm), h⟩

theorem firstDup_nodup : ∀ {xs : List String}, firstDup xs = none → xs.Nodup
  | [], _ => List.nodup_nil
  | _ :: _, h => List.nodup_cons.mpr ⟨(firstDup_cons h).1, firstDup_nodup (firstDup_cons h).2⟩

theorem firstSome_none : ∀ {xs : List (Option String)}, firstSome xs = none → ∀ x ∈ xs, x = none
  | [], _, _, hx => nomatch hx
  | some _ :: _, h, _, _ => by simp [firstSome] at h
  | none :: xs, h, x, hx => by
    simp only [firstSome] at h
    rcases List.mem_cons.mp hx with rfl | hx
    · rfl
    · exact firstSome_none h x hx

variable {s sig : String}

mutual
/-- An outcome's identities name its state and signal, and extend `gs`. -/
theorem Outcome.trans_shape {gs : List String} : ∀ {o : Outcome} {t : Tran}, t ∈ o.trans s sig gs →
    t.state = s ∧ t.signal = sig ∧ ∃ r, t.guards = gs ++ r
  | .choice _ bs, t, h => by
    obtain ⟨h1, h2, g, r, _, h3⟩ := Branches.trans_shape (bs := bs) h
    exact ⟨h1, h2, g :: r, h3⟩
  | .go .., t, h | .stay _, t, h | .pass, t, h => by
    simp only [Outcome.trans, List.mem_singleton] at h
    subst h
    exact ⟨rfl, rfl, [], by simp⟩

/-- A branch's identities extend `gs` by one of its guards or `else`. -/
theorem Branches.trans_shape {gs : List String} : ∀ {bs : Branches} {t : Tran}, t ∈ bs.trans s sig gs →
    t.state = s ∧ t.signal = sig ∧ ∃ g r, g ∈ bs.guards ++ ["else"] ∧ t.guards = gs ++ g :: r
  | .guard g o rest, t, h => by
    simp only [Branches.trans, List.mem_append] at h
    rcases h with h | h
    · obtain ⟨h1, h2, r, h3⟩ := Outcome.trans_shape (o := o) h
      exact ⟨h1, h2, g, r, by simp [Branches.guards], by simp [h3]⟩
    · obtain ⟨h1, h2, g', r, hg, h3⟩ := Branches.trans_shape (bs := rest) h
      refine ⟨h1, h2, g', r, ?_, h3⟩
      simp only [Branches.guards, List.cons_append, List.mem_cons]
      exact Or.inr hg
  | .else_ o, t, h => by
    obtain ⟨h1, h2, r, h3⟩ := Outcome.trans_shape (o := o) h
    exact ⟨h1, h2, "else", r, by simp [Branches.guards], by simp [h3]⟩
end

mutual
/-- An outcome whose choices name no guard twice lists no identity twice. -/
theorem Outcome.trans_nodup {gs : List String} : ∀ {o : Outcome}, o.twice = none → (o.trans s sig gs).Nodup
  | .choice _ bs, h => by
    simp only [Outcome.twice, Option.or_eq_none_iff] at h
    exact Branches.trans_nodup h.1 h.2
  | .go .., _ | .stay _, _ | .pass, _ => by simp [Outcome.trans]

/-- Branches whose guards, `else` among them, are distinct, and whose
nested choices name no guard twice, list no identity twice. -/
theorem Branches.trans_nodup {gs : List String} : ∀ {bs : Branches},
    firstDup (bs.guards ++ ["else"]) = none → bs.twice = none → (bs.trans s sig gs).Nodup
  | .guard g o rest, hd, ht => by
    simp only [Branches.guards, List.cons_append] at hd
    obtain ⟨hg, hd⟩ := firstDup_cons hd
    simp only [Branches.twice, Option.or_eq_none_iff] at ht
    simp only [Branches.trans]
    refine List.nodup_append.mpr ⟨Outcome.trans_nodup ht.1, Branches.trans_nodup hd ht.2, ?_⟩
    intro a ha b hb hab
    subst hab
    obtain ⟨_, _, r, hr⟩ := Outcome.trans_shape (o := o) ha
    obtain ⟨_, _, g', r', hg', hr'⟩ := Branches.trans_shape (bs := rest) hb
    rw [hr, List.append_assoc] at hr'
    have := List.append_cancel_left hr'
    simp only [List.cons_append, List.nil_append, List.cons.injEq] at this
    exact hg (this.1 ▸ hg')
  | .else_ o, _, ht => by
    simp only [Branches.twice] at ht
    exact Outcome.trans_nodup ht
end

end Lemmas

/-- A list whose groups' elements carry a key, distinct between groups,
and repeat nothing within a group, repeats nothing. -/
theorem nodup_flatMap_keyed {α β κ : Type} (f : α → List β) (key : α → κ) (k : β → κ) :
    ∀ {xs : List α}, (xs.map key).Nodup → (∀ x ∈ xs, (f x).Nodup) → (∀ x ∈ xs, ∀ y ∈ f x, k y = key x) →
      (xs.flatMap f).Nodup
  | [], _, _, _ => List.nodup_nil
  | x :: xs, hk, hn, hy => by
    simp only [List.map_cons, List.nodup_cons, List.mem_map] at hk
    simp only [List.flatMap_cons]
    refine List.nodup_append.mpr ⟨hn x (List.mem_cons_self ..),
      nodup_flatMap_keyed f key k hk.2 (fun z hz => hn z (List.mem_cons_of_mem _ hz))
        (fun z hz => hy z (List.mem_cons_of_mem _ hz)), ?_⟩
    intro a ha b hb hab
    subst hab
    obtain ⟨z, hz, hb⟩ := List.mem_flatMap.mp hb
    have h1 := hy x (List.mem_cons_self ..) a ha
    have h2 := hy z (List.mem_cons_of_mem _ hz) a hb
    exact hk.1 ⟨z, hz, h2.symm.trans h1⟩

namespace Chart

variable {c : Chart} {signals : List String}

/-- A well-formed chart breaks none of its rules. -/
theorem WellFormed.rule (h : WellFormed c signals) : ∀ r ∈ c.rules signals, r = none := by
  unfold WellFormed checks at h
  exact firstSome_none (Option.isNone_iff_eq_none.mp h)

/-- The items of a state name distinct signals, each at least one: their
first signals are distinct. -/
theorem heads_nodup : ∀ {hs : List Handler}, (hs.flatMap (·.signals)).Nodup → (∀ h ∈ hs, h.signals ≠ []) →
    (hs.map fun h => h.signals.headD "").Nodup
  | [], _, _ => List.nodup_nil
  | h :: hs, hn, hne => by
    simp only [List.flatMap_cons] at hn
    obtain ⟨_, hn2, hdis⟩ := List.nodup_append.mp hn
    simp only [List.map_cons, List.nodup_cons, List.mem_map, not_exists, not_and]
    refine ⟨fun h' hh' heq => ?_, heads_nodup hn2 (fun h' hh' => hne h' (List.mem_cons_of_mem _ hh'))⟩
    obtain ⟨x, xs, hx⟩ := List.exists_cons_of_ne_nil (hne h (List.mem_cons_self ..))
    obtain ⟨y, ys, hy⟩ := List.exists_cons_of_ne_nil (hne h' (List.mem_cons_of_mem _ hh'))
    rw [hx, hy] at heq
    simp only [List.headD_cons] at heq
    exact hdis x (by simp [hx]) y (List.mem_flatMap.mpr ⟨h', hh', by simp [hy]⟩) heq.symm

/-- Labels identify outcomes: a well-formed chart lists no outcome's
identity twice. -/
theorem labels_unique (hw : WellFormed c signals) : c.outcomes.Nodup := by
  have rule := WellFormed.rule hw
  have hTwice := rule c.ruleTwice (by simp [rules])
  have hSig := rule (c.ruleSignals signals) (by simp [rules])
  have hHandled := rule _ (by simp [rules] : c.ruleHandled ∈ c.rules signals)
  have hGuards := rule _ (by simp [rules] : c.ruleGuards ∈ c.rules signals)
  simp only [ruleTwice, names, Option.map_eq_none_iff] at hTwice
  simp only [ruleSignals, ruleHandled, ruleGuards, List.findSome?_eq_none_iff] at hSig hHandled hGuards
  unfold outcomes
  refine nodup_flatMap_keyed _ StateDecl.name Tran.state (firstDup_nodup hTwice) (fun d hd => ?_) (fun d _ t ht => ?_)
  · refine nodup_flatMap_keyed _ (fun h => h.signals.headD "") (·.signal) ?_ (fun h hh => ?_) (fun h _ t ht => ?_)
    · refine heads_nodup (firstDup_nodup ?_) (fun h hh => ?_)
      · simpa [Option.map_eq_none_iff] using hHandled d hd
      · have := hSig d hd h hh
        intro he
        simp [he] at this
    · have := hGuards d hd h hh
      simp only [Option.map_eq_none_iff] at this
      exact Outcome.trans_nodup this
    · exact (Outcome.trans_shape ht).2.1
  · obtain ⟨h, _, ht⟩ := List.mem_flatMap.mp ht
    exact (Outcome.trans_shape ht).1

end Chart

section Printed

/-- Two lists split at their first `sep`, absent before it, split alike. -/
theorem split_at {sep : Char} : ∀ {a b x y : List Char}, sep ∉ a → sep ∉ b →
    a ++ sep :: x = b ++ sep :: y → a = b ∧ x = y
  | [], [], _, _, _, _, h => by simpa using h
  | [], d :: b, _, _, _, hb, h => by
    simp only [List.nil_append, List.cons_append, List.cons.injEq] at h
    exact absurd (h.1 ▸ List.mem_cons_self ..) hb
  | d :: a, [], _, _, ha, _, h => by
    simp only [List.nil_append, List.cons_append, List.cons.injEq] at h
    exact absurd (h.1 ▸ List.mem_cons_self ..) ha
  | d :: a, e :: b, x, y, ha, hb, h => by
    simp only [List.cons_append, List.cons.injEq] at h
    obtain ⟨rfl, h⟩ := h
    have := split_at (fun hm => ha (List.mem_cons_of_mem _ hm)) (fun hm => hb (List.mem_cons_of_mem _ hm)) h
    exact ⟨by rw [this.1], this.2⟩

/-- Whether a list is empty or starts with `c`. -/
def startsOr (c : Char) (x : List Char) : Prop := x = [] ∨ x.head? = some c

/-- Two lists that each end in a part starting with `sep`, or in nothing,
and hold no `sep` before it, split alike. -/
theorem split_before {sep : Char} : ∀ {a b x y : List Char}, sep ∉ a → sep ∉ b →
    startsOr sep x → startsOr sep y → a ++ x = b ++ y → a = b ∧ x = y
  | [], [], _, _, _, _, _, _, h => by simpa using h
  | [], d :: b, x, _, _, hb, hx, _, h => by
    simp only [List.nil_append, List.cons_append] at h
    subst h
    rcases hx with hx | hx
    · cases hx
    · simp only [List.head?_cons, Option.some.injEq] at hx
      exact absurd (hx ▸ List.mem_cons_self ..) hb
  | d :: a, [], _, y, ha, _, _, hy, h => by
    simp only [List.nil_append, List.cons_append] at h
    subst h
    rcases hy with hy | hy
    · cases hy
    · simp only [List.head?_cons, Option.some.injEq] at hy
      exact absurd (hy ▸ List.mem_cons_self ..) ha
  | d :: a, e :: b, x, y, ha, hb, hx, hy, h => by
    simp only [List.cons_append, List.cons.injEq] at h
    obtain ⟨rfl, h⟩ := h
    have := split_before (fun hm => ha (List.mem_cons_of_mem _ hm)) (fun hm => hb (List.mem_cons_of_mem _ hm)) hx hy h
    exact ⟨by rw [this.1], this.2⟩

/-- The guards of a label: each in brackets. -/
def bracketed (gs : List String) : List Char :=
  gs.flatMap fun g => '[' :: g.toList ++ [']']

theorem bracketed_starts (gs : List String) : startsOr '[' (bracketed gs) := by
  cases gs with
  | nil => exact Or.inl rfl
  | cons g gs => exact Or.inr (by simp [bracketed])

/-- Guards with no `]` in them are read back from their brackets. -/
theorem bracketed_inj : ∀ {gs hs : List String}, (∀ g ∈ gs, ']' ∉ g.toList) → (∀ g ∈ hs, ']' ∉ g.toList) →
    bracketed gs = bracketed hs → gs = hs
  | [], [], _, _, _ => rfl
  | [], _ :: _, _, _, h => by simp [bracketed] at h
  | _ :: _, [], _, _, h => by simp [bracketed] at h
  | g :: gs, k :: ks, hg, hk, h => by
    simp only [bracketed, List.flatMap_cons, List.cons_append, List.cons.injEq, true_and,
      List.append_assoc] at h
    obtain ⟨h1, h2⟩ := split_at (hg g (List.mem_cons_self ..)) (hk k (List.mem_cons_self ..)) h
    rw [String.toList_inj] at h1
    rw [h1, bracketed_inj (fun x hx => hg x (List.mem_cons_of_mem _ hx))
      (fun x hx => hk x (List.mem_cons_of_mem _ hx)) h2]

/-- A label's characters: the state, `.`, the signal, the guards in
brackets. -/
theorem Tran.label_toList (t : Tran) :
    t.label.toList = t.state.toList ++ '.' :: (t.signal.toList ++ bracketed t.guards) := by
  have h1 : "[".toList = ['['] := rfl
  have h2 : "]".toList = [']'] := rfl
  have h3 : ".".toList = ['.'] := rfl
  simp only [Tran.label, bracketed, String.toList_append, String.toList_join, List.flatMap_map, h1, h2, h3,
    List.append_assoc, List.cons_append, List.nil_append]

/-- An identifier holds no `.`, `[` or `]`. -/
theorem isIdent_no {n : String} (h : isIdent n = true) {ch : Char} (hc : ch ∈ n.toList) :
    ch ≠ '.' ∧ ch ≠ '[' ∧ ch ≠ ']' := by
  unfold isIdent at h
  split at h
  · cases h
  · rename_i d ds hds
    rw [hds] at hc
    simp only [Bool.and_eq_true, List.all_eq_true] at h
    rcases List.mem_cons.mp hc with rfl | hc
    · refine ⟨?_, ?_, ?_⟩ <;> rintro rfl <;> simp_all <;> contradiction
    · have := h.2 ch hc
      refine ⟨?_, ?_, ?_⟩ <;> rintro rfl <;> simp_all <;> contradiction

/-- Identities whose names are identifiers print distinct labels. -/
theorem Tran.label_inj {t u : Tran}
    (ht : isIdent t.state ∧ isIdent t.signal ∧ ∀ g ∈ t.guards, isIdent g)
    (hu : isIdent u.state ∧ isIdent u.signal ∧ ∀ g ∈ u.guards, isIdent g)
    (h : t.label = u.label) : t = u := by
  have h := congrArg String.toList h
  rw [Tran.label_toList, Tran.label_toList] at h
  obtain ⟨h1, h2⟩ := split_at (fun hm => (isIdent_no ht.1 hm).1 rfl) (fun hm => (isIdent_no hu.1 hm).1 rfl) h
  obtain ⟨h3, h4⟩ := split_before (sep := '[') (fun hm => (isIdent_no ht.2.1 hm).2.1 rfl)
    (fun hm => (isIdent_no hu.2.1 hm).2.1 rfl) (bracketed_starts _) (bracketed_starts _) h2
  have h5 := bracketed_inj (fun g hg hm => (isIdent_no (ht.2.2 g hg) hm).2.2 rfl)
    (fun g hg hm => (isIdent_no (hu.2.2 g hg) hm).2.2 rfl) h4
  rw [String.toList_inj] at h1 h3
  cases t; cases u
  simp_all

end Printed

namespace Chart

variable (c : Chart) {ε σ : Type} (fx : Effects ε σ) (cfg : Config) (s sig : String)

/-- An `Except` bind that ends without a fault, from its two parts. -/
theorem bind_ok {α β : Type} {x : Except ε α} {f : α → Except ε β} {b : β} :
    (x >>= f) = .ok b ↔ ∃ a, x = .ok a ∧ f a = .ok b := by
  cases x <;> simp [bind, Except.bind]

mutual
/-- An outcome that ends the event reports one of its identities. -/
theorem outcome_done {gs : List String} : ∀ {o : Outcome} {x : σ} {t : Tran} {cfg' : Config} {y : σ},
    c.outcome fx cfg s sig gs o x = .ok (.done t cfg' y) → t ∈ o.trans s sig gs
  | .go .., _, _, _, _, h => by
    simp only [outcome, bind_ok] at h
    obtain ⟨_, _, h⟩ := h
    cases h
    simp [Outcome.trans]
  | .stay _, _, _, _, _, h => by
    simp only [outcome, bind_ok] at h
    obtain ⟨_, _, h⟩ := h
    cases h
    simp [Outcome.trans]
  | .pass, _, _, _, _, h => by simp [outcome] at h
  | .choice _ bs, _, _, _, _, h => by
    simp only [outcome, bind_ok] at h
    obtain ⟨_, _, h⟩ := h
    exact branches_done h

/-- A choice's branches that end the event report one of their identities. -/
theorem branches_done {gs : List String} : ∀ {bs : Branches} {x : σ} {t : Tran} {cfg' : Config} {y : σ},
    c.branches fx cfg s sig gs bs x = .ok (.done t cfg' y) → t ∈ bs.trans s sig gs
  | .guard g o rest, _, _, _, _, h => by
    simp only [branches, bind_ok] at h
    obtain ⟨b, _, h⟩ := h
    simp only [Branches.trans, List.mem_append]
    cases b
    · exact Or.inr (branches_done h)
    · exact Or.inl (outcome_done h)
  | .else_ o, _, _, _, _, h => outcome_done h
end

/-- A state named `u` is one of the chart's states, named `u`. -/
theorem decl_mem {u : String} {d : StateDecl} (h : c.decl? u = some d) : d ∈ c.states ∧ d.name = u := by
  unfold decl? at h
  exact ⟨List.mem_of_find?_eq_some h, by simpa using List.find?_some h⟩

/-- The signals looked up from `ups` end, if handled, in one of the
chart's outcomes. -/
theorem lookup_mem : ∀ {ups : List String} {x : σ} {t : Tran} {cfg' : Config} {y : σ},
    c.lookup fx cfg sig ups x = .ok (some (t, cfg', y)) → t ∈ c.outcomes
  | [], _, _, _, _, h => by simp [lookup] at h
  | u :: ups, x, t, cfg', y, h => by
    simp only [lookup] at h
    split at h
    · exact lookup_mem h
    · rename_i hh hd
      simp only [bind_ok] at h
      obtain ⟨r, hr, h⟩ := h
      cases r with
      | passed z => exact lookup_mem h
      | done t' c' z =>
        cases h
        obtain ⟨d, hd', hh'⟩ := Option.bind_eq_some_iff.mp hd
        obtain ⟨hmem, hname⟩ := c.decl_mem hd'
        have hh'' := List.mem_of_find?_eq_some hh'
        have hsig : sig ∈ hh.signals := by
          have := List.find?_some hh'
          simpa using this
        have hhead : hh.signals.headD sig = hh.signals.headD "" := by
          cases hs : hh.signals with
          | nil => simp [hs] at hsig
          | cons _ _ => rfl
        have ht := outcome_done c fx cfg u _ hr
        rw [hhead, ← hname] at ht
        exact List.mem_flatMap.mpr ⟨d, hmem, List.mem_flatMap.mpr ⟨hh, hh'', ht⟩⟩

/-- Every outcome `dispatch` reports is one of the chart's outcomes, whose
labels are distinct in a well-formed chart (`labels_unique`). -/
theorem dispatch_mem {x : σ} {t : Tran} {cfg' : Config} {y : σ} :
    c.dispatch fx cfg sig x = .ok (some (t, cfg', y)) → t ∈ c.outcomes :=
  c.lookup_mem fx cfg sig

mutual
/-- An outcome's identities have guards from `gs`, from the outcome, or
`else`. -/
theorem Outcome.trans_guards {s sig : String} {gs : List String} : ∀ {o : Outcome} {t : Tran},
    t ∈ o.trans s sig gs → ∀ g ∈ t.guards, g ∈ gs ∨ g ∈ o.names ∨ g = "else"
  | .choice a bs, t, h, g, hg => by
    rcases Branches.trans_guards (bs := bs) h g hg with h | h | h
    · exact Or.inl h
    · exact Or.inr (Or.inl (by simp [Outcome.names, h]))
    · exact Or.inr (Or.inr h)
  | .go .., t, h, g, hg | .stay _, t, h, g, hg | .pass, t, h, g, hg => by
    simp only [Outcome.trans, List.mem_singleton] at h
    subst h
    exact Or.inl hg

/-- A branch's identities have guards from `gs`, from the branches, or
`else`. -/
theorem Branches.trans_guards {s sig : String} {gs : List String} : ∀ {bs : Branches} {t : Tran},
    t ∈ bs.trans s sig gs → ∀ g ∈ t.guards, g ∈ gs ∨ g ∈ bs.names ∨ g = "else"
  | .guard k o rest, t, h, g, hg => by
    simp only [Branches.trans, List.mem_append] at h
    rcases h with h | h
    · rcases Outcome.trans_guards h g hg with h | h | h
      · rcases List.mem_append.mp h with h | h
        · exact Or.inl h
        · simp only [List.mem_singleton] at h
          exact Or.inr (Or.inl (by simp [Branches.names, h]))
      · exact Or.inr (Or.inl (by simp [Branches.names, h]))
      · exact Or.inr (Or.inr h)
    · rcases Branches.trans_guards h g hg with h | h | h
      · exact Or.inl h
      · exact Or.inr (Or.inl (by simp [Branches.names, h]))
      · exact Or.inr (Or.inr h)
  | .else_ o, t, h, g, hg => by
    rcases Outcome.trans_guards (o := o) h g hg with h | h | h
    · rcases List.mem_append.mp h with h | h
      · exact Or.inl h
      · simp only [List.mem_singleton] at h
        exact Or.inr (Or.inr h)
    · exact Or.inr (Or.inl (by simp [Branches.names, h]))
    · exact Or.inr (Or.inr h)
end

/-- A list repeats no value of `f` if it repeats nothing and `f` tells its
elements apart. -/
theorem nodup_map_on {α β : Type} {f : α → β} : ∀ {l : List α},
    (∀ x ∈ l, ∀ y ∈ l, f x = f y → x = y) → l.Nodup → (l.map f).Nodup
  | [], _, _ => List.nodup_nil
  | x :: xs, hf, hn => by
    obtain ⟨hx, hn⟩ := List.nodup_cons.mp hn
    simp only [List.map_cons, List.nodup_cons, List.mem_map, not_exists, not_and]
    refine ⟨fun y hy he => hx ?_, nodup_map_on (fun a ha b hb => hf a (List.mem_cons_of_mem _ ha) b
      (List.mem_cons_of_mem _ hb)) hn⟩
    rw [hf y (List.mem_cons_of_mem _ hy) x (List.mem_cons_self ..) he] at hy
    exact hy

/-- Every name of an outcome of a well-formed chart is an identifier. -/
theorem outcome_idents {signals : List String} (hw : WellFormed c signals) {t : Tran} (ht : t ∈ c.outcomes) :
    isIdent t.state ∧ isIdent t.signal ∧ ∀ g ∈ t.guards, isIdent g := by
  have rule := WellFormed.rule hw
  have hNames := rule c.ruleNames (by simp [rules])
  have hSig := rule (c.ruleSignals signals) (by simp [rules])
  simp only [ruleNames, Option.map_eq_none_iff, List.find?_eq_none, Bool.not_eq_true',
    Bool.not_eq_false] at hNames
  simp only [ruleSignals, List.findSome?_eq_none_iff] at hSig
  obtain ⟨d, hd, ht⟩ := List.mem_flatMap.mp ht
  obtain ⟨h, hh, ht⟩ := List.mem_flatMap.mp ht
  have hn : ∀ n, n ∈ d.name :: h.signals ++ h.outcome.names → isIdent n = true := fun n hn' =>
    hNames n (by
      unfold allNames
      refine List.mem_append_right _ (List.mem_flatMap.mpr ⟨d, hd, ?_⟩)
      simp only [List.mem_append, List.mem_cons, List.mem_flatMap] at hn' ⊢
      rcases hn' with (h1 | h1) | h1
      · exact Or.inl (Or.inl (Or.inl (Or.inl h1)))
      · exact Or.inr ⟨h, hh, Or.inl h1⟩
      · exact Or.inr ⟨h, hh, Or.inr h1⟩)
  obtain ⟨hs, hsig, _⟩ := Outcome.trans_shape ht
  refine ⟨hs ▸ hn _ (by simp), ?_, fun g hg => ?_⟩
  · have hne : h.signals ≠ [] := by
      have := hSig d hd h hh
      intro he
      simp [he] at this
    obtain ⟨x, xs, hx⟩ := List.exists_cons_of_ne_nil hne
    rw [hsig, hx]
    exact hn x (by simp [hx])
  · rcases Outcome.trans_guards ht g hg with h1 | h1 | h1
    · simp at h1
    · exact hn g (by simp [h1])
    · subst h1; decide

/-- Labels identify outcomes as printed: a well-formed chart prints no
label twice. -/
theorem labels_printed_unique {signals : List String} (hw : WellFormed c signals) : (c.outcomes.map Tran.label).Nodup :=
  nodup_map_on (fun _ hx _ hy he => Tran.label_inj (c.outcome_idents hw hx) (c.outcome_idents hw hy) he)
    (c.labels_unique hw)

end Chart

end UltrastateGraph.Chart
