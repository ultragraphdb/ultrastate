-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Erase

/-!
The theorem that erasing ghost fields leaves every other field's run
unchanged: for every program `Core.check` accepts, a call of the erased
program on erased inputs gives the erased outcome of the call, or the same
fault, unless the call stopped in a ghost update (`eval_erase`).
-/

namespace UltrastateGraph.Core

section Results

variable {α β γ δ : Type}

/-- A result and its erased result, related through `>>=`. -/
theorem Erased.bind {e : α → β} {e2 : γ → δ} {x : Except Fault α} {x' : Except Fault β}
    {f : α → Except Fault γ} {g : β → Except Fault δ}
    (h : Erased e x x') (k : ∀ a, Erased e2 (f a) (g (e a))) : Erased e2 (x >>= f) (x' >>= g) := by
  cases x with
  | ok a =>
    simp only [Erased] at h
    subst h
    exact k a
  | error f =>
    simp only [Erased] at h
    rcases h with h | h
    · exact Or.inl h
    · subst h
      exact Or.inr rfl

/-- An erased result computed as the result, erased. -/
theorem Erased.of_eq {e : α → β} {x : Except Fault α} {x' : Except Fault β} (h : x' = x.map e) :
    Erased e x x' := by
  cases x <;> simp_all [Erased, Except.map]

/-- A fault, the same in the erased run. -/
theorem Erased.error {e : α → β} (f : Fault) : Erased e (.error f) (.error f) := Or.inr rfl

end Results

variable {p : Prog}

section Values

/-- Values erased, one by one. -/
@[simp] theorem Val.eraseAll_eq (vs : List Val) : Val.eraseAll p vs = vs.map (Val.erase p) := by
  induction vs with
  | nil => simp [Val.eraseAll]
  | cons v vs ih => simp [Val.eraseAll, ih]

/-- An optional value erased, if there is one. -/
@[simp] theorem Val.eraseOpt_eq (o : Option Val) : Val.eraseOpt p o = o.map (Val.erase p) := by
  cases o <;> simp [Val.eraseOpt]

/-- A boolean holds no ghost state. -/
@[simp] theorem Val.erase_bool (b : Bool) : Val.erase p (.bool b) = .bool b := by simp [Val.erase]
/-- An integer holds no ghost state. -/
@[simp] theorem Val.erase_int (x : Int) (r : Rep) : Val.erase p (.int x r) = .int x r := by simp [Val.erase]
/-- An array erased, element by element. -/
@[simp] theorem Val.erase_arr (vs : List Val) : Val.erase p (.arr vs) = .arr (vs.map (Val.erase p)) := by
  simp [Val.erase]
/-- A sequence erased, element by element. -/
@[simp] theorem Val.erase_seq (cap : Nat) (vs : List Val) :
    Val.erase p (.seq cap vs) = .seq cap (vs.map (Val.erase p)) := by simp [Val.erase]
/-- An option erased, its value if it has one. -/
@[simp] theorem Val.erase_opt (o : Option Val) : Val.erase p (.opt o) = .opt (o.map (Val.erase p)) := by
  simp [Val.erase]
/-- A variant erased, field by field. -/
@[simp] theorem Val.erase_variant (n : String) (vs : List Val) :
    Val.erase p (.variant n vs) = .variant n (vs.map (Val.erase p)) := by simp [Val.erase]
/-- A record erased: its fields' values, by its declaration. -/
@[simp] theorem Val.erase_record (n : String) (vs : List Val) :
    Val.erase p (.record n vs) = .record n (Val.eraseRecord p n vs) := by simp [Val.erase]

/-- Erasing a record's fields keeps how many there are. -/
theorem Val.eraseFields_length (d : RecDecl) :
    ∀ (fs : List (String × Ty)) (vs : List Val), (Val.eraseFields p d fs vs).length = vs.length
  | (_, _) :: fs, _ :: vs => by simp [Val.eraseFields, Val.eraseFields_length d fs vs]
  | [], vs => by simp [Val.eraseFields]
  | _ :: _, [] => by simp [Val.eraseFields]

/-- The fields of erased values that are no ghost fields: the same fields'
values, erased. -/
theorem visibleOf_eraseFields (d : RecDecl) :
    ∀ (fs : List (String × Ty)) (vs : List Val),
      d.visibleOf fs (Val.eraseFields p d fs vs) = (d.visibleOf fs vs).map (Val.erase p)
  | (f, _) :: fs, _ :: vs => by
    by_cases hg : d.isGhost f <;>
      simp [Val.eraseFields, RecDecl.visibleOf, hg, visibleOf_eraseFields d fs vs]
  | [], vs => by simp [Val.eraseFields, RecDecl.visibleOf]
  | _ :: _, [] => by simp [Val.eraseFields, RecDecl.visibleOf]

/-- The field named `f` that is no ghost field, of erased values: its
value erased. -/
theorem find_eraseFields (d : RecDecl) (f : String) (hf : d.isGhost f = false) :
    ∀ (fs : List (String × Ty)) (vs : List Val),
      (fs.zip (Val.eraseFields p d fs vs)).find? (·.1.1 == f) =
        ((fs.zip vs).find? (·.1.1 == f)).map fun x => (x.1, x.2.erase p)
  | (g, t) :: fs, _ :: vs => by
    by_cases h : g = f
    · subst h
      simp [Val.eraseFields, hf]
    · have h' : (g == f) = false := by simp [h]
      simp [Val.eraseFields, h', find_eraseFields d f hf fs vs]
  | [], vs => by simp [Val.eraseFields]
  | _ :: _, [] => by simp [Val.eraseFields]

/-- A relation's variables do not depend on ghost state. -/
theorem relEnv_erase (d : RecDecl) (vs : List Val) :
    Ctx.relEnv d (Val.eraseFields p d d.fields vs) = Ctx.relEnv d vs := by
  funext name
  unfold Ctx.relEnv
  cases hg : d.isGhost name
  · simp only [Bool.false_eq_true, ↓reduceIte]
    rw [find_eraseFields d name hg]
    cases (d.fields.zip vs).find? (·.1.1 == name) with
    | none => rfl
    | some x =>
      obtain ⟨a, v⟩ := x
      cases v <;> simp
  · simp

/-- Whether a value is one of a type does not depend on its ghost state. -/
theorem conformsN_erase (c : Ctx) (hp : c.prog.records = p.records) :
    ∀ (n : Nat) (t : Ty) (v : Val), c.conformsN n t (v.erase p) = c.conformsN n t v
  | 0, _, _ => by simp [Ctx.conformsN]
  | n + 1, t, v => by
    have ih := conformsN_erase c hp n
    have hr : ∀ m, c.prog.record? m = p.record? m := by simp [Prog.record?, hp]
    cases t <;> cases v <;> try simp [Ctx.conformsN, List.zip_map_right, List.all_map, Function.comp_def, ih]
    case record.record name name' vs =>
      by_cases he : name = name'
      · subst he
        rw [hr]
        cases hd : p.record? name with
        | none => simp
        | some d =>
          simp [Val.eraseRecord, hd, Val.eraseFields_length, visibleOf_eraseFields, relEnv_erase,
            List.zip_map_right, List.all_map, Function.comp_def, ih]
      · have he' : (name == name') = false := by simp [he]
        cases c.prog.record? name <;> simp [he']
    case opt.opt t o =>
      cases o <;> simp [ih]

end Values

section Operations

variable (c : Ctx) (hp : c.prog.records = p.records)
include hp

/-- A context of the program declares its records. -/
theorem record?_eq (n : String) : c.prog.record? n = p.record? n := by simp [Prog.record?, hp]

/-- Whether a value is one of a type does not depend on its ghost state. -/
theorem conforms_erase (t : Ty) (v : Val) : c.conforms t (v.erase p) = c.conforms t v := by
  simp [Ctx.conforms, conformsN_erase c hp]

/-- A value held to its type: erased, the same value erased, or the same
fault. -/
theorem conform_erase (t : Ty) (v : Val) : c.conform t (v.erase p) = (c.conform t v).map (Val.erase p) := by
  simp only [Ctx.conform, conforms_erase c hp]
  split <;> rfl

omit hp in
/-- An element of mapped values: the element, mapped. -/
theorem getFrom_map (f : Val → Val) (i : Nat) :
    ∀ (k : Nat) (vs : List Val), getFrom i k (vs.map f) = (getFrom i k vs).map f
  | _, [] => rfl
  | k, v :: vs => by
    simp only [List.map_cons, getFrom]
    split
    · rfl
    · exact getFrom_map f i (k + 1) vs

omit hp in
/-- Mapped values with one replaced by a mapped value: the replaced values,
mapped. -/
theorem setFrom_map (f : Val → Val) (i : Nat) (v : Val) :
    ∀ (k : Nat) (vs : List Val), setFrom i (f v) k (vs.map f) = (setFrom i v k vs).map f
  | _, [] => rfl
  | k, w :: vs => by
    simp only [List.map_cons, setFrom, setFrom_map f i v (k + 1) vs]
    split <;> rfl

omit hp in
/-- An erased array's or sequence's elements: the elements, erased. -/
theorem elems_erase (v : Val) : c.elems (v.erase p) = (c.elems v).map (List.map (Val.erase p)) := by
  cases v <;> simp [Ctx.elems, Except.map] <;> rfl

omit hp in
/-- An index holds no ghost state. -/
theorem pos_erase (i : Val) (n : Nat) : c.pos (i.erase p) n = c.pos i n := by
  cases i <;> simp [Ctx.pos]

omit hp in
/-- The element of an erased array at an index: the element, erased. -/
theorem at_erase (v i : Val) : c.at_ (v.erase p) (i.erase p) = (c.at_ v i).map (Val.erase p) := by
  simp only [Ctx.at_, elems_erase, pos_erase]
  cases c.elems v with
  | error => rfl
  | ok vs =>
    simp only [Except.map, bind, Except.bind, List.length_map]
    cases c.pos i vs.length with
    | error => rfl
    | ok k =>
      simp only [getFrom_map]
      cases getFrom k 0 vs <;> rfl

omit hp in
/-- An erased array with an element replaced by an erased value: the replaced
array, erased. -/
theorem setAt_erase (v i x : Val) :
    c.setAt (v.erase p) (i.erase p) (x.erase p) = (c.setAt v i x).map (Val.erase p) := by
  cases v <;> simp only [Ctx.setAt, Ctx.elems, pos_erase, Val.erase_arr, Val.erase_seq, Val.erase_bool,
    Val.erase_int, Val.erase_record, Val.erase_opt, Val.erase_variant] <;> try rfl
  all_goals
    simp only [bind, Except.bind, List.length_map]
    cases c.pos i _ <;> simp [Except.map, setFrom_map]

omit hp in
/-- An erased sequence's capacity and elements: the same capacity, the
elements erased. -/
theorem seq_erase (v : Val) : c.seq (v.erase p) = (c.seq v).map (fun r => (r.1, r.2.map (Val.erase p))) := by
  cases v <;> simp [Ctx.seq, Except.map] <;> rfl

omit hp in
/-- A length holds no ghost state. -/
theorem upTo_erase (k : Val) (n : Nat) : c.upTo (k.erase p) n = c.upTo k n := by
  cases k <;> simp [Ctx.upTo]

omit hp in
/-- The length of an erased array or sequence: its length. -/
theorem len_erase (v : Val) : c.len (v.erase p) = (c.len v).map (Val.erase p) := by
  cases v <;> simp [Ctx.len, countOf, Except.map] <;> rfl

omit hp in
/-- An erased sequence's last element: the last element, erased. -/
theorem last_erase (v : Val) : c.last (v.erase p) = (c.last v).map (Val.erase p) := by
  simp only [Ctx.last, elems_erase]
  cases c.elems v with
  | error => rfl
  | ok vs =>
    simp only [Except.map, bind, Except.bind, List.getLast?_map]
    cases vs.getLast? <;> rfl

omit hp in
/-- An erased value pushed to an erased sequence: the pushed sequence,
erased. -/
theorem push_erase (s x : Val) : c.push (s.erase p) (x.erase p) = (c.push s x).map (Val.erase p) := by
  simp only [Ctx.push, seq_erase]
  cases c.seq s with
  | error => rfl
  | ok r =>
    obtain ⟨cap, vs⟩ := r
    simp only [Except.map, bind, Except.bind, List.length_map]
    split <;> simp

omit hp in
/-- An erased sequence's first elements: the first elements, erased. -/
theorem take_erase (s k : Val) : c.take (s.erase p) (k.erase p) = (c.take s k).map (Val.erase p) := by
  simp only [Ctx.take, seq_erase, upTo_erase]
  cases c.seq s with
  | error => rfl
  | ok r =>
    obtain ⟨cap, vs⟩ := r
    simp only [Except.map, bind, Except.bind, List.length_map]
    cases c.upTo k vs.length <;> simp [List.map_take]

omit hp in
/-- An erased sequence without its first elements: the rest, erased. -/
theorem drop_erase (s k : Val) : c.drop (s.erase p) (k.erase p) = (c.drop s k).map (Val.erase p) := by
  simp only [Ctx.drop, seq_erase, upTo_erase]
  cases c.seq s with
  | error => rfl
  | ok r =>
    obtain ⟨cap, vs⟩ := r
    simp only [Except.map, bind, Except.bind, List.length_map]
    cases c.upTo k vs.length <;> simp [List.map_drop]

omit hp in
/-- Two erased sequences appended: the appended sequence, erased. -/
theorem append_erase (s u : Val) : c.append (s.erase p) (u.erase p) = (c.append s u).map (Val.erase p) := by
  simp only [Ctx.append, seq_erase]
  cases c.seq s with
  | error => rfl
  | ok r =>
    obtain ⟨cap, vs⟩ := r
    cases c.seq u with
    | error => rfl
    | ok r' =>
      obtain ⟨cap', ws⟩ := r'
      simp only [Except.map, bind, Except.bind, List.length_map]
      split <;> simp

omit hp in
/-- A widening does not depend on ghost state. -/
theorem widen_erase (v : Val) (r : Rep) : c.widen (v.erase p) r = c.widen v r := by
  cases v <;> simp [Ctx.widen]

omit hp in
/-- A narrowing does not depend on ghost state. -/
theorem narrow_erase (v : Val) (d : String) : c.narrow (v.erase p) d = c.narrow v d := by
  cases v <;> simp only [Ctx.narrow, Val.erase_bool, Val.erase_int, Val.erase_record, Val.erase_arr,
    Val.erase_seq, Val.erase_opt, Val.erase_variant] <;> cases c.prog.domain? d <;> rfl

end Operations

/-- A field of a declared record, of a name no record declares ghost, is
no ghost field. -/
theorem ghost_of_record {n f : String} {d : RecDecl} (hd : p.record? n = some d)
    (hf : p.ghostNames.contains f = false) : d.isGhost f = false := by
  have hm := List.mem_of_find?_eq_some hd
  simp only [Prog.ghostNames, List.contains_eq_mem, decide_eq_false_iff_not, List.mem_flatMap, not_exists,
    not_and] at hf
  simpa [RecDecl.isGhost] using hf d hm

/-- An erased record with a field that is no ghost field replaced by an
erased value: the replaced record, erased. -/
theorem set_eraseFields (d : RecDecl) (f : String) (hf : d.isGhost f = false) (x : Val) :
    ∀ (fs : List (String × Ty)) (vs : List Val) (i : Nat), fieldIdx f fs = some i →
      Val.eraseFields p d fs (vs.set i x) = (Val.eraseFields p d fs vs).set i (x.erase p)
  | (g, t) :: fs, v :: vs, i, h => by
    by_cases hg : g = f
    · subst hg
      simp only [fieldIdx, BEq.rfl, ↓reduceIte, Option.some.injEq] at h
      subst h
      simp [Val.eraseFields, hf]
    · have hg' : (g == f) = false := by simp [hg]
      simp only [fieldIdx, hg', Bool.false_eq_true, ↓reduceIte, Option.map_eq_some_iff] at h
      obtain ⟨j, hj, rfl⟩ := h
      simp [Val.eraseFields, set_eraseFields d f hf x fs vs j hj]
  | (_, _) :: _, [], _, _ => by simp [Val.eraseFields]
  | [], _, _, h => by simp [fieldIdx] at h

section Operations2

variable (c : Ctx) (hp : c.prog.records = p.records)
include hp

/-- A field of an erased record, of a name no record declares ghost: the
field's value, erased. -/
theorem field_erase (v : Val) (f : String) (hf : p.ghostNames.contains f = false) :
    c.field (v.erase p) f = (c.field v f).map (Val.erase p) := by
  cases v <;> simp only [Ctx.field, Val.erase_bool, Val.erase_int, Val.erase_record, Val.erase_arr,
    Val.erase_seq, Val.erase_opt, Val.erase_variant] <;> try rfl
  case record n vs =>
    rw [record?_eq c hp]
    cases hd : p.record? n with
    | none => rfl
    | some d =>
      simp only [Val.eraseRecord, hd, find_eraseFields d f (ghost_of_record hd hf)]
      cases (d.fields.zip vs).find? (·.1.1 == f) <;> rfl

/-- An erased record with a field, of a name no record declares ghost,
replaced by an erased value: the replaced record, erased. -/
theorem setField_erase (v : Val) (f : String) (x : Val) (hf : p.ghostNames.contains f = false) :
    c.setField (v.erase p) f (x.erase p) = (c.setField v f x).map (Val.erase p) := by
  cases v <;> simp only [Ctx.setField, Val.erase_bool, Val.erase_int, Val.erase_record, Val.erase_arr,
    Val.erase_seq, Val.erase_opt, Val.erase_variant] <;> try rfl
  case record n vs =>
    rw [record?_eq c hp]
    cases hd : p.record? n with
    | none => rfl
    | some d =>
      simp only
      cases hi : fieldIdx f d.fields with
      | none => rfl
      | some i =>
        simp [Val.eraseRecord, hd, Except.map, set_eraseFields d f (ghost_of_record hd hf) x d.fields vs i hi]

/-- The fields of an erased record that are no ghost fields: the same fields,
erased. -/
theorem visible_erase (n : String) (vs : List Val) :
    c.visible n (Val.eraseRecord p n vs) = (c.visible n vs).map (Val.erase p) := by
  simp only [Ctx.visible, Val.eraseRecord, record?_eq c hp]
  cases p.record? n <;> simp [visibleOf_eraseFields]

omit hp in
/-- The integers of erased values: the integers of the values. -/
theorem ints_erase : ∀ (vs : List Val), Ctx.ints (vs.map (Val.erase p)) = Ctx.ints vs
  | [] => rfl
  | v :: vs => by
    cases v <;> simp [Ctx.ints, ints_erase vs]

/-- An operator on erased values: the operator on the values. -/
theorem binop_erase (op : BinOp) (a b : Val) : c.binop op (a.erase p) (b.erase p) = c.binop op a b := by
  cases a <;> cases b <;> simp only [Val.erase_bool, Val.erase_int, Val.erase_arr, Val.erase_seq,
    Val.erase_opt, Val.erase_variant, Val.erase_record] <;> (try rfl)
  case record.record n vs m ws =>
    simp only [Ctx.binop, visible_erase c hp, ints_erase]
  all_goals cases op <;> rfl

omit hp in
/-- An integer that fits holds no ghost state. -/
theorem fit_flat {x : Int} {r : Rep} {v : Val} (h : c.fit x r = .ok v) : v.erase p = v := by
  simp only [Ctx.fit] at h
  split at h <;> cases h
  simp

omit hp in
/-- A comparison holds no ghost state. -/
theorem holds_flat {op : BinOp} {o : Ordering} {v : Val} (h : c.holds op o = .ok v) : v.erase p = v := by
  cases op <;> simp only [Ctx.holds, Ctx.type_] at h <;> cases h <;> simp

omit hp in
/-- An integer operator's value holds no ghost state. -/
theorem arith_flat {op : BinOp} {x y : Int} {r : Rep} {v : Val} (h : c.arith op x y r = .ok v) :
    v.erase p = v := by
  cases op <;> simp only [Ctx.arith, Ctx.type_] at h <;> (try split at h) <;> (try split at h) <;>
    (first | exact fit_flat c h | (cases h <;> simp))

omit hp in
/-- An operator's value holds no ghost state. -/
theorem binop_flat {op : BinOp} {a b v : Val} (h : c.binop op a b = .ok v) : v.erase p = v := by
  unfold Ctx.binop at h
  repeat' split at h
  all_goals (first | exact holds_flat c h | exact arith_flat c h | exact fit_flat c h |
    (cases h <;> simp) | simp [Ctx.type_] at h)

end Operations2

/-- The locals an arm binds of an erased value: the locals it binds, erased. -/
theorem armBinds_erase (name : String) (binds : List String) (v : Val) :
    armBinds name binds (v.erase p) = (armBinds name binds v).map (List.map (Prod.map id (Val.erase p))) := by
  unfold armBinds
  split
  · rfl
  · cases v <;> simp [List.zip_map_right]
    case opt o =>
      cases o with
      | none => simp
      | some v =>
        have h : [v.erase p] = [v].map (Val.erase p) := rfl
        simp only [Option.map_some, h, List.zip_map_right]
        split <;> rfl

section Environments

/-- A local of an erased environment: the local, erased. -/
theorem Env.find?_erase (env : Env) (n : String) :
    (env.erase p).find? n = (env.find? n).map fun l => { l with val := l.val.erase p } := by
  simp [Env.find?, Env.erase, List.find?_map, Function.comp_def]

/-- An erased environment with an erased local: the environment with the
local, erased. -/
theorem Env.bind_erase (env : Env) (n : String) (v : Val) :
    (env.erase p).bind n (v.erase p) = (env.bind n v).erase p := by
  simp [Env.bind, Env.erase]

/-- An erased environment with erased locals: the environment with the
locals, erased. -/
theorem Env.bindAll_erase (bs : List (String × Val)) :
    ∀ env : Env, (env.erase p).bindAll (bs.map (Prod.map id (Val.erase p))) = (env.bindAll bs).erase p := by
  induction bs with
  | nil => intro env; rfl
  | cons b bs ih =>
    intro env
    simp only [Env.bindAll, List.map_cons, List.foldl_cons, Prod.map_fst, Prod.map_snd, id] at ih ⊢
    rw [Env.bind_erase, ih]

/-- An environment without a block's locals, erased: the erased environment
without them. -/
theorem Env.trim_erase (env : Env) (n : Nat) : (env.erase p).trim n = (env.trim n).erase p := by
  simp [Env.trim, Env.erase, List.map_drop]

/-- Erasing an environment keeps how many locals it has. -/
@[simp] theorem Env.erase_locals_length (env : Env) : (env.erase p).locals.length = env.locals.length := by
  simp [Env.erase]

/-- An erased output emitted in an erased environment: the environment after,
erased. -/
theorem emit_erase (c : Ctx) (env : Env) (v : Val) :
    c.emit (env.erase p) (v.erase p) = (c.emit env v).map (Env.erase p) := by
  simp only [Ctx.emit]
  split <;> split <;> simp_all [Env.erase, Except.map]

end Environments

section Contexts

variable (t t' : Table) (fn : String)

/-- Whether a value is one of a type, in the erased program: whether it is in
the program. -/
theorem conformsN_prog : Ctx.conformsN ⟨p.erase, t', fn⟩ = Ctx.conformsN ⟨p, t, fn⟩ := by
  funext n
  induction n with
  | zero => rfl
  | succ n ih =>
    funext ty v
    simp only [Ctx.conformsN, ih]
    rfl

/-- Whether a value is one of a type, in the erased program: whether it is in
the program. -/
theorem conforms_prog : Ctx.conforms ⟨p.erase, t', fn⟩ = Ctx.conforms ⟨p, t, fn⟩ := by
  funext ty v
  simp only [Ctx.conforms]
  rw [conformsN_prog (p := p) t t' fn]
  rfl

/-- A value held to its type in the erased program: held to it in the
program. -/
theorem conform_prog : Ctx.conform ⟨p.erase, t', fn⟩ = Ctx.conform ⟨p, t, fn⟩ := by
  funext ty v
  simp only [Ctx.conform]
  rw [conforms_prog (p := p) t t' fn]

end Contexts

section Simulation

/-- Rewrites `Val.erase` of a value built by a constructor. -/
local macro "erase_ctor" : tactic => `(tactic| simp only [Val.erase_bool, Val.erase_int, Val.erase_record,
  Val.erase_arr, Val.erase_seq, Val.erase_opt, Val.erase_variant])

/-- A checked step and what follows it, both accepted. -/
@[simp] theorem Checked.bind_ok {β : Type} {x : Checked Unit} {f : Unit → Checked β} {b : β} :
    (x >>= f) = .ok b ↔ x = .ok () ∧ f () = .ok b := by
  cases x <;> simp [bind, Except.bind]

/-- A result that holds no ghost state, related to itself. -/
theorem Erased.of_flat {x : Except Fault Val} (h : ∀ v, x = .ok v → v.erase p = v) :
    Erased (Val.erase p) x x := by
  cases x with
  | ok v => simp [Erased, h v rfl]
  | error f => exact Erased.error f

/-- A widened integer holds no ghost state. -/
theorem widen_flat (c : Ctx) {v w : Val} {r : Rep} (h : c.widen v r = .ok w) : w.erase p = w := by
  cases v <;> simp only [Ctx.widen, Ctx.type_] at h <;> (try split at h) <;> cases h <;> simp

/-- A narrowed integer holds no ghost state. -/
theorem narrow_flat (c : Ctx) {v w : Val} {d : String} (h : c.narrow v d = .ok w) : w.erase p = w := by
  unfold Ctx.narrow at h
  repeat' split at h
  all_goals (first | (cases h <;> simp) | simp [Ctx.type_] at h)

/-- The fields of a record without ghost fields, erased: each field's value,
erased. -/
theorem eraseFields_noGhost (d : RecDecl) (hd : d.ghost = []) :
    ∀ (fs : List (String × Ty)) (vs : List Val), Val.eraseFields p d fs vs = vs.map (Val.erase p)
  | (_, _) :: fs, _ :: vs => by simp [Val.eraseFields, RecDecl.isGhost, hd, eraseFields_noGhost d hd fs vs]
  | [], vs => by simp [Val.eraseFields]
  | _ :: _, [] => by simp [Val.eraseFields]

/-- A function's meaning `s'` is `s` with ghost state erased: called in an
erased environment with erased arguments, it gives the erased result. -/
def SemErased (p : Prog) (s s' : Sem) : Prop :=
  ∀ env args, Erased (fun r : Env × Option Val => (r.1.erase p, r.2.map (Val.erase p)))
    (s env args) (s' (env.erase p) (args.map (Val.erase p)))

/-- Each meaning of `t'` is the meaning of `t` of the same name, with
ghost state erased; each name is in both or in neither. -/
def TableErased (p : Prog) (t t' : Table) : Prop :=
  ∀ n, (t n = none ∧ t' n = none) ∨ ∃ s s', t n = some s ∧ t' n = some s' ∧ SemErased p s s'

variable {t t' : Table} {fn : String}

mutual
/-- An expression outside a ghost update, evaluated in the erased program
and environment, gives its value erased. -/
theorem evalE_erase (ht : TableErased p t t') :
    ∀ (env : Env) (e : Expr), Ghost.expr p p.ghostNames fn e = .ok () →
    Erased (Val.erase p) (evalE ⟨p, t, fn⟩ env e) (evalE ⟨p.erase, t', fn⟩ (env.erase p) e)
  | env, .bool b, _ => by simp [evalE, Erased]
  | env, .num x r, _ => by
    simp only [evalE]
    exact Erased.of_flat fun v h => fit_flat _ h
  | env, .var n, _ => by
    simp only [evalE, Env.find?_erase]
    cases env.find? n with
    | none => exact Erased.error _
    | some l => rfl
  | env, .state, _ => by simp [evalE, Erased, Env.erase]
  | env, .event, _ => by simp [evalE, Erased, Env.erase]
  | env, .field e f, h => by
    simp only [Ghost.expr] at h
    split at h
    · simp [Ghost.fail] at h
    · rename_i hf
      simp only [evalE]
      exact Erased.bind (evalE_erase ht env e h) fun v =>
        Erased.of_eq (field_erase ⟨p, t, fn⟩ rfl v f (by simpa using hf))
  | env, .index e i, h => by
    simp only [Ghost.expr, Checked.bind_ok] at h
    simp only [evalE]
    exact Erased.bind (evalE_erase ht env e h.1) fun v => Erased.bind (evalE_erase ht env i h.2) fun w =>
      Erased.of_eq (at_erase ⟨p, t, fn⟩ v w)
  | env, .bin op a b, h => by
    simp only [Ghost.expr, Checked.bind_ok] at h
    have ha := evalE_erase ht env a h.1
    have hb := evalE_erase ht env b h.2
    cases op
    case and =>
      simp only [evalE]
      refine Erased.bind ha fun v => ?_
      cases v <;> erase_ctor <;> try exact Erased.error _
      case bool x => cases x <;> first | exact hb | simp [Erased]
    case or =>
      simp only [evalE]
      refine Erased.bind ha fun v => ?_
      cases v <;> erase_ctor <;> try exact Erased.error _
      case bool x => cases x <;> first | exact hb | simp [Erased]
    all_goals
      simp only [evalE]
      exact Erased.bind ha fun v => Erased.bind hb fun w => by
        show Erased _ (Ctx.binop _ _ v w) (Ctx.binop ⟨p, t, fn⟩ _ (v.erase p) (w.erase p))
        rw [binop_erase ⟨p, t, fn⟩ rfl]
        exact Erased.of_flat fun u hu => binop_flat _ hu
  | env, .not e, h => by
    simp only [Ghost.expr] at h
    simp only [evalE]
    refine Erased.bind (evalE_erase ht env e h) fun v => ?_
    cases v <;> erase_ctor <;> first | exact Erased.error _ | simp [Erased]
  | env, .ite cnd yes no, h => by
    simp only [Ghost.expr, Checked.bind_ok] at h
    simp only [evalE]
    refine Erased.bind (evalE_erase ht env cnd h.1) fun v => ?_
    cases v <;> erase_ctor <;> try exact Erased.error _
    case bool x => cases x
                   · exact evalE_erase ht env no h.2.2
                   · exact evalE_erase ht env yes h.2.1
  | env, .record n args, h => by
    simp only [Ghost.expr] at h
    have hg : ∀ vs, Val.eraseRecord p n vs = vs.map (Val.erase p) := by
      intro vs
      split at h
      · simp [Ghost.fail] at h
      · rename_i hn
        simp only [Val.eraseRecord]
        cases hd : p.record? n with
        | none => simp
        | some d =>
          cases hgd : d.ghost with
          | nil => exact eraseFields_noGhost d hgd _ _
          | cons g gs => simp [hd, hgd] at hn
    have hargs : Ghost.exprs p p.ghostNames fn args = .ok () := by
      split at h
      · simp [Ghost.fail] at h
      · exact h
    simp only [evalE]
    refine Erased.bind (evalEs_erase ht env args hargs) fun vs => ?_
    rw [conform_prog]
    refine Erased.of_eq ?_
    have := conform_erase ⟨p, t, fn⟩ rfl (.record n) (.record n vs)
    simpa [hg] using this
  | env, .variant e n args, h => by
    simp only [Ghost.expr] at h
    simp only [evalE]
    refine Erased.bind (evalEs_erase ht env args h) fun vs => ?_
    rw [conform_prog]
    refine Erased.of_eq ?_
    have := conform_erase ⟨p, t, fn⟩ rfl (.enum e) (.variant n vs)
    simpa using this
  | env, .none_ _, _ => by simp [evalE, Erased]
  | env, .some_ e, h => by
    simp only [Ghost.expr] at h
    simp only [evalE]
    exact Erased.bind (evalE_erase ht env e h) fun v => by simp [Erased]
  | env, .fill e n, h => by
    simp only [Ghost.expr] at h
    simp only [evalE]
    exact Erased.bind (evalE_erase ht env e h) fun v => by simp [Erased, List.map_replicate]
  | env, .empty _ _, _ => by simp [evalE, Erased]
  | env, .widen e r, h => by
    simp only [Ghost.expr] at h
    simp only [evalE]
    exact Erased.bind (evalE_erase ht env e h) fun v => by
      show Erased _ (Ctx.widen _ v r) (Ctx.widen ⟨p, t, fn⟩ (v.erase p) r)
      rw [widen_erase]
      exact Erased.of_flat fun u hu => widen_flat _ hu
  | env, .narrow e d, h => by
    simp only [Ghost.expr] at h
    simp only [evalE]
    exact Erased.bind (evalE_erase ht env e h) fun v => by
      show Erased _ (Ctx.narrow _ v d) (Ctx.narrow ⟨p, t, fn⟩ (v.erase p) d)
      rw [narrow_erase]
      exact Erased.of_flat fun u hu => narrow_flat _ hu
  | env, .len s, h => by
    simp only [Ghost.expr] at h
    simp only [evalE]
    exact Erased.bind (evalE_erase ht env s h) fun v => Erased.of_eq (len_erase ⟨p, t, fn⟩ v)
  | env, .last s, h => by
    simp only [Ghost.expr] at h
    simp only [evalE]
    exact Erased.bind (evalE_erase ht env s h) fun v => Erased.of_eq (last_erase ⟨p, t, fn⟩ v)
  | env, .push s v, h => by
    simp only [Ghost.expr, Checked.bind_ok] at h
    simp only [evalE]
    exact Erased.bind (evalE_erase ht env s h.1) fun a => Erased.bind (evalE_erase ht env v h.2) fun b =>
      Erased.of_eq (push_erase ⟨p, t, fn⟩ a b)
  | env, .take s k, h => by
    simp only [Ghost.expr, Checked.bind_ok] at h
    simp only [evalE]
    exact Erased.bind (evalE_erase ht env s h.1) fun a => Erased.bind (evalE_erase ht env k h.2) fun b =>
      Erased.of_eq (take_erase ⟨p, t, fn⟩ a b)
  | env, .drop s k, h => by
    simp only [Ghost.expr, Checked.bind_ok] at h
    simp only [evalE]
    exact Erased.bind (evalE_erase ht env s h.1) fun a => Erased.bind (evalE_erase ht env k h.2) fun b =>
      Erased.of_eq (drop_erase ⟨p, t, fn⟩ a b)
  | env, .append s u, h => by
    simp only [Ghost.expr, Checked.bind_ok] at h
    simp only [evalE]
    exact Erased.bind (evalE_erase ht env s h.1) fun a => Erased.bind (evalE_erase ht env u h.2) fun b =>
      Erased.of_eq (append_erase ⟨p, t, fn⟩ a b)
  | env, .set s i v, h => by
    simp only [Ghost.expr, Checked.bind_ok] at h
    simp only [evalE]
    exact Erased.bind (evalE_erase ht env s h.1) fun a => Erased.bind (evalE_erase ht env i h.2.1) fun b =>
      Erased.bind (evalE_erase ht env v h.2.2) fun x => Erased.of_eq (setAt_erase ⟨p, t, fn⟩ a b x)
  | env, .call f args, h => by
    simp only [Ghost.expr] at h
    simp only [evalE, Ctx.sem?]
    refine Erased.bind (evalEs_erase ht env args h) fun vs => ?_
    rcases ht f with ⟨h1, h2⟩ | ⟨s, s', h1, h2, hs⟩
    · simp only [h1, h2]
      exact Erased.error _
    · simp only [h1, h2]
      refine Erased.bind (hs env vs) fun r => ?_
      obtain ⟨_, res⟩ := r
      cases res <;> first | exact Erased.error _ | simp [Erased]
  | env, .match_ s arms, h => by
    simp only [Ghost.expr, Checked.bind_ok] at h
    simp only [evalE]
    exact Erased.bind (evalE_erase ht env s h.1) fun v => evalArms_erase ht env v arms h.2

/-- Expressions outside a ghost update, evaluated in the erased program and
environment, give their values erased. -/
theorem evalEs_erase (ht : TableErased p t t') :
    ∀ (env : Env) (es : List Expr), Ghost.exprs p p.ghostNames fn es = .ok () →
    Erased (List.map (Val.erase p)) (evalEs ⟨p, t, fn⟩ env es) (evalEs ⟨p.erase, t', fn⟩ (env.erase p) es)
  | env, [], _ => by simp [evalEs, Erased]
  | env, e :: es, h => by
    simp only [Ghost.exprs, Checked.bind_ok] at h
    simp only [evalEs]
    exact Erased.bind (evalE_erase ht env e h.1) fun v => Erased.bind (evalEs_erase ht env es h.2) fun vs => by
      simp [Erased]

/-- The arms of a `match` outside a ghost update, on an erased value in the
erased program and environment, give their value erased. -/
theorem evalArms_erase (ht : TableErased p t t') :
    ∀ (env : Env) (v : Val) (arms : List Arm), Ghost.arms_ p p.ghostNames fn arms = .ok () →
      Erased (Val.erase p) (evalArms ⟨p, t, fn⟩ env v arms)
        (evalArms ⟨p.erase, t', fn⟩ (env.erase p) (v.erase p) arms)
  | env, v, [], _ => by simp [evalArms]; exact Erased.error _
  | env, v, .mk name binds body :: as, h => by
    simp only [Ghost.arms_, Checked.bind_ok] at h
    simp only [evalArms, evalArm, armBinds_erase]
    cases armBinds name binds v with
    | none => exact evalArms_erase ht env v as h.2
    | some bs =>
      simp only [Option.map_some]
      rw [Env.bindAll_erase]
      exact evalE_erase ht (env.bindAll bs) body h.1
end

end Simulation

section Places

variable {t t' : Table} {fn : String}

/-- A local with ghost state erased from its value. -/
abbrev Local.erase (p : Prog) (l : Local) : Local := { l with val := l.val.erase p }

/-- A place's type in the erased program and environment: its type. -/
theorem placeTy_erase (env : Env) :
    ∀ q : Place, Ctx.placeTy ⟨p.erase, t', fn⟩ (env.erase p) q = Ctx.placeTy ⟨p, t, fn⟩ env q
  | .var n => by
    simp only [Ctx.placeTy, Env.find?_erase]
    cases env.find? n with
    | none => rfl
    | some l =>
      obtain ⟨_, m, ty, _⟩ := l
      cases m <;> cases ty <;> rfl
  | .state => rfl
  | .field q f => by
    simp only [Ctx.placeTy, placeTy_erase env q]
    rfl
  | .index q _ => by
    simp only [Ctx.placeTy, placeTy_erase env q]
    rfl

/-- Erased locals with one's value replaced by an erased value: the replaced
locals, erased. -/
theorem go_erase (n : String) (v : Val) :
    ∀ ls : List Local,
      Ctx.write.go n (v.erase p) (ls.map (Local.erase p)) = (Ctx.write.go n v ls).map (Local.erase p)
  | [] => rfl
  | l :: ls => by
    simp only [List.map_cons, Ctx.write.go]
    split <;> simp_all [go_erase n v ls]

/-- The value at a place that goes through no ghost field, in the erased
program and environment: the value, erased. -/
theorem read_erase (ht : TableErased p t t') (env : Env) :
    ∀ q : Place, Ghost.place p p.ghostNames fn q = .ok () →
      Erased (Val.erase p) (Ctx.read ⟨p, t, fn⟩ env q) (Ctx.read ⟨p.erase, t', fn⟩ (env.erase p) q)
  | .var n, _ => by
    simp only [Ctx.read, Env.find?_erase]
    cases env.find? n with
    | none => exact Erased.error _
    | some l => rfl
  | .state, _ => by simp [Ctx.read, Erased, Env.erase]
  | .field q f, h => by
    simp only [Ghost.place] at h
    split at h
    · simp [Ghost.fail] at h
    · rename_i hf
      simp only [Ctx.read]
      exact Erased.bind (read_erase ht env q h) fun v =>
        Erased.of_eq (field_erase ⟨p, t, fn⟩ rfl v f (by simpa using hf))
  | .index q i, h => by
    simp only [Ghost.place, Checked.bind_ok] at h
    simp only [Ctx.read]
    exact Erased.bind (read_erase ht env q h.1) fun v => Erased.bind (evalE_erase ht env i h.2) fun w =>
      Erased.of_eq (at_erase ⟨p, t, fn⟩ v w)

/-- An erased value at a place that goes through no ghost field, in the
erased program and environment: the environment after, erased. -/
theorem write_erase (ht : TableErased p t t') (env : Env) :
    ∀ (q : Place) (v : Val), Ghost.place p p.ghostNames fn q = .ok () →
      Erased (Env.erase p) (Ctx.write ⟨p, t, fn⟩ env q v)
        (Ctx.write ⟨p.erase, t', fn⟩ (env.erase p) q (v.erase p))
  | .var n, v, _ => by
    simp only [Ctx.write, Env.find?_erase, Option.isSome_map]
    split
    · simp only [Erased, Except.ok.injEq]
      simp [Env.erase, go_erase]
    · exact Erased.error _
  | .state, v, _ => by simp [Ctx.write, Erased, Env.erase]
  | .field q f, v, h => by
    simp only [Ghost.place] at h
    split at h
    · simp [Ghost.fail] at h
    · rename_i hf
      simp only [Ctx.write]
      exact Erased.bind (read_erase ht env q h) fun u =>
        Erased.bind (Erased.of_eq (setField_erase ⟨p, t, fn⟩ rfl u f v (by simpa using hf))) fun w =>
          write_erase ht env q w h
  | .index q i, v, h => by
    simp only [Ghost.place, Checked.bind_ok] at h
    simp only [Ctx.write]
    exact Erased.bind (read_erase ht env q h.1) fun u => Erased.bind (evalE_erase ht env i h.2) fun k =>
      Erased.bind (Erased.of_eq (setAt_erase ⟨p, t, fn⟩ u k v)) fun w => write_erase ht env q w h.1

/-- A local checked again after a write inside it, in the erased program
and environment: the environment, erased. -/
theorem recheck_erase (e : Env) (q : Place) :
    Ctx.recheck ⟨p.erase, t', fn⟩ (e.erase p) q = (Ctx.recheck ⟨p, t, fn⟩ e q).map (Env.erase p) := by
  simp only [Ctx.recheck, Env.find?_erase]
  cases q.inLocal? with
  | none => rfl
  | some n =>
    simp only
    cases e.find? n with
    | none => rfl
    | some l =>
      obtain ⟨name, m, ty, w⟩ := l
      cases ty with
      | none => rfl
      | some ty =>
        simp only [Option.map_some]
        rw [conform_prog, conform_erase ⟨p, t, fn⟩ rfl ty w]
        cases Ctx.conform ⟨p, t, fn⟩ ty w <;> rfl

/-- An erased value assigned to a place that goes through no ghost field, in
the erased program and environment: the environment after, erased. -/
theorem assign_erase (ht : TableErased p t t') (env : Env) (q : Place) (v : Val)
    (h : Ghost.place p p.ghostNames fn q = .ok ()) :
    Erased (Env.erase p) (Ctx.assign ⟨p, t, fn⟩ env q v)
      (Ctx.assign ⟨p.erase, t', fn⟩ (env.erase p) q (v.erase p)) := by
  simp only [Ctx.assign]
  rw [placeTy_erase (t := t)]
  cases Ctx.placeTy ⟨p, t, fn⟩ env q with
  | error f => exact Erased.error f
  | ok ty =>
    simp only [bind, Except.bind]
    rw [conform_prog]
    exact Erased.bind (Erased.of_eq (conform_erase ⟨p, t, fn⟩ rfl ty v)) fun w =>
      Erased.bind (write_erase ht env q w h) fun e => Erased.of_eq (recheck_erase e q)

end Places

section Names

/-- A step and what follows it, both without a fault. -/
theorem Except.bind_eq_ok' {ε α β : Type} {x : Except ε α} {f : α → Except ε β} {b : β} :
    (x >>= f) = .ok b ↔ ∃ a, x = .ok a ∧ f a = .ok b := by
  cases x <;> simp [bind, Except.bind]

/-- The names of an environment's locals, the innermost first. -/
abbrev Env.names (env : Env) : List String := env.locals.map (·.name)

/-- Replacing a local's value keeps the locals' names. -/
theorem go_names (n : String) (v : Val) :
    ∀ ls : List Local, (Ctx.write.go n v ls).map (·.name) = ls.map (·.name)
  | [] => rfl
  | l :: ls => by
    rw [Ctx.write.go]
    split <;> simp [go_names n v ls]

/-- Assigning a place keeps the locals' names. -/
theorem write_names (c : Ctx) : ∀ (q : Place) (env : Env) (v : Val) (e : Env),
    c.write env q v = .ok e → e.names = env.names
  | .var n, env, v, e, h => by
    simp only [Ctx.write] at h
    split at h
    · cases h
      exact go_names n v env.locals
    · cases h
  | .state, env, v, e, h => by
    simp only [Ctx.write] at h
    cases h
    rfl
  | .field q f, env, v, e, h => by
    simp only [Ctx.write, Except.bind_eq_ok'] at h
    obtain ⟨_, _, _, _, h⟩ := h
    exact write_names c q env _ e h
  | .index q i, env, v, e, h => by
    simp only [Ctx.write, Except.bind_eq_ok'] at h
    obtain ⟨_, _, _, _, _, _, h⟩ := h
    exact write_names c q env _ e h

/-- A local checked again is the environment it was given. -/
theorem recheck_ok (c : Ctx) {env e : Env} {q : Place} (h : c.recheck env q = .ok e) : e = env := by
  simp only [Ctx.recheck] at h
  split at h
  · split at h
    · simp only [Except.bind_eq_ok'] at h
      obtain ⟨_, _, h⟩ := h
      cases h; rfl
    · cases h; rfl
  · cases h; rfl

/-- Assigning a place keeps the locals' names. -/
theorem assign_names (c : Ctx) {env e : Env} {q : Place} {v : Val} (h : c.assign env q v = .ok e) :
    e.names = env.names := by
  simp only [Ctx.assign, Except.bind_eq_ok'] at h
  obtain ⟨_, _, _, _, a, hw, hr⟩ := h
  rw [recheck_ok c hr]
  exact write_names c q env _ a hw

/-- An environment after a block, its block's locals left out, has the
locals it had before the block. -/
theorem trim_names {env e : Env} {new : List String} (h : e.names = new ++ env.names) :
    (e.trim env.locals.length).names = env.names := by
  have hl : e.locals.length = new.length + env.locals.length := by
    have := congrArg List.length h
    simpa using this
  simp only [Env.names, Env.trim] at h ⊢
  rw [List.map_drop, h, hl]
  simp

/-- A loop's runs keep the locals' names. -/
theorem foldl_names (c : Ctx) (n : String) (r : Rep) (body : List Stmt)
    (hb : ∀ env e, exec c env body = .ok e → ∃ new, e.names = new ++ env.names) :
    ∀ (xs : List Int) (env e : Env),
      xs.foldlM (init := env) (fun e x => do .ok ((← exec c (e.bind n (.int x r)) body).trim e.locals.length))
        = .ok e → e.names = env.names
  | [], env, e, h => by
    simp only [List.foldlM_nil, pure, Except.pure, Except.ok.injEq] at h
    rw [h]
  | x :: xs, env, e, h => by
    simp only [List.foldlM_cons, Except.bind_eq_ok'] at h
    obtain ⟨e1, ⟨e2, h2, h1⟩, h⟩ := h
    cases h1
    obtain ⟨new, hn⟩ := hb _ _ h2
    have : (e2.trim env.locals.length).names = env.names := by
      have h3 : e2.names = (new ++ [n]) ++ env.names := by simpa [Env.bind, Env.names] using hn
      simpa using trim_names (env := env) h3
    rw [foldl_names c n r body hb xs _ e h, this]

/-- Locals bound, innermost first, before the locals there were. -/
theorem bindAll_names : ∀ (bs : List (String × Val)) (env : Env),
    (env.bindAll bs).names = (bs.map (·.1)).reverse ++ env.names
  | [], env => rfl
  | b :: bs, env => by
    simp only [Env.bindAll, List.foldl_cons] at bindAll_names ⊢
    rw [bindAll_names bs]
    simp [Env.bind, Env.names]

mutual
/-- A statement only adds locals before those there were. -/
theorem step_names (c : Ctx) : ∀ (env : Env) (s : Stmt) (e : Env), step c env s = .ok e →
    ∃ new, e.names = new ++ env.names
  | env, .let_ n t m x, e, h => by
    simp only [step, Except.bind_eq_ok'] at h
    obtain ⟨_, _, _, _, h⟩ := h
    cases h
    exact ⟨[n], rfl⟩
  | env, .assign q x, e, h => by
    simp only [step, Except.bind_eq_ok'] at h
    obtain ⟨_, _, h⟩ := h
    exact ⟨[], by simp [assign_names c h]⟩
  | env, .ite cnd yes no, e, h => by
    simp only [step, Except.bind_eq_ok'] at h
    obtain ⟨v, _, h⟩ := h
    split at h
    · simp only [Except.bind_eq_ok'] at h
      obtain ⟨e1, h1, h⟩ := h
      cases h
      obtain ⟨new, hn⟩ := exec_names c env yes e1 h1
      exact ⟨[], by simpa using trim_names hn⟩
    · simp only [Except.bind_eq_ok'] at h
      obtain ⟨e1, h1, h⟩ := h
      cases h
      obtain ⟨new, hn⟩ := exec_names c env no e1 h1
      exact ⟨[], by simpa using trim_names hn⟩
    · simp [Ctx.type_] at h
  | env, .for_ n d body, e, h => by
    simp only [step] at h
    split at h
    · exact ⟨[], by simpa using foldl_names c n _ body (fun env e h => exec_names c env body e h) _ env e h⟩
    · simp [Ctx.type_] at h
  | env, .emit x, e, h => by
    simp only [step, Except.bind_eq_ok', Ctx.emit] at h
    obtain ⟨_, _, h⟩ := h
    split at h
    · cases h
      exact ⟨[], rfl⟩
    · cases h
  | env, .call f args, e, h => by
    simp only [step, Except.bind_eq_ok'] at h
    obtain ⟨_, _, h⟩ := h
    split at h
    · simp only [Except.bind_eq_ok'] at h
      obtain ⟨_, _, h⟩ := h
      cases h
      exact ⟨[], rfl⟩
    · simp [Ctx.type_] at h
  | env, .match_ x cases, e, h => by
    simp only [step, Except.bind_eq_ok'] at h
    obtain ⟨v, _, h⟩ := h
    exact ⟨[], by simpa using runCases_names c env v cases e h⟩
  | env, .ghost body, e, h => by
    simp only [step] at h
    split at h
    · rename_i e1 h1
      cases h
      obtain ⟨new, hn⟩ := exec_names c env body e1 h1
      exact ⟨[], by simpa using trim_names hn⟩
    · cases h

/-- Statements only add locals before those there were. -/
theorem exec_names (c : Ctx) : ∀ (env : Env) (ss : List Stmt) (e : Env), exec c env ss = .ok e →
    ∃ new, e.names = new ++ env.names
  | env, [], e, h => by
    simp only [exec, Except.ok.injEq] at h
    exact ⟨[], by rw [h]; rfl⟩
  | env, s :: ss, e, h => by
    simp only [exec, Except.bind_eq_ok'] at h
    obtain ⟨e1, h1, h⟩ := h
    obtain ⟨n1, hn1⟩ := step_names c env s e1 h1
    obtain ⟨n2, hn2⟩ := exec_names c e1 ss e h
    exact ⟨n2 ++ n1, by rw [hn2, hn1, List.append_assoc]⟩

/-- A `match` statement keeps the locals' names. -/
theorem runCases_names (c : Ctx) : ∀ (env : Env) (v : Val) (ks : List Case) (e : Env),
    runCases c env v ks = .ok e → e.names = env.names
  | env, v, [], e, h => by simp [runCases] at h
  | env, v, .mk name binds body :: ks, e, h => by
    simp only [runCases, runCase] at h
    split at h
    · rename_i r hr
      cases hb : armBinds name binds v with
      | none => simp [hb] at hr
      | some bs =>
        simp only [hb, Option.map_some, Option.some.injEq] at hr
        subst hr
        simp only [Except.bind_eq_ok'] at h
        obtain ⟨e1, h1, h⟩ := h
        cases h
        obtain ⟨new, hn⟩ := exec_names c (env.bindAll bs) body e1 h1
        rw [bindAll_names, ← List.append_assoc] at hn
        exact trim_names hn
    · exact runCases_names c env v ks e h
end

end Names

section GhostUpdates

/-! A ghost update assigns ghost fields, which erasure erases, and its own
locals, which it leaves out when it ends: the environment after it, erased,
is the environment before it, erased. -/

theorem go_same (n : String) (w : Val) :
    ∀ (ls : List Local) (l : Local), ls.find? (·.name == n) = some l → w.erase p = l.val.erase p →
      (Ctx.write.go n w ls).map (Local.erase p) = ls.map (Local.erase p)
  | [], _, h, _ => by simp at h
  | l' :: ls, l, h, hw => by
    rw [Ctx.write.go]
    by_cases hn : l'.name == n
    · simp only [List.find?_cons, hn, Option.some.injEq] at h
      subst h
      simp [hn, Local.erase, hw]
    · simp only [List.find?_cons, hn] at h
      simp [hn, go_same n w ls l h hw]

/-- A record's field replaced by a value of the same erasure: the same
record, erased. -/
theorem eraseFields_set_same (d : RecDecl) (f : String) (w : Val) :
    ∀ (fs : List (String × Ty)) (vs : List Val) (i : Nat) (a : String × Ty) (x : Val),
      fieldIdx f fs = some i → (fs.zip vs).find? (·.1.1 == f) = some (a, x) → w.erase p = x.erase p →
      Val.eraseFields p d fs (vs.set i w) = Val.eraseFields p d fs vs
  | (g, ty) :: fs, v :: vs, i, a, x, hi, hx, hw => by
    by_cases hg : g = f
    · subst hg
      simp only [fieldIdx, BEq.rfl, ↓reduceIte, Option.some.injEq] at hi
      subst hi
      simp only [List.zip_cons_cons, List.find?_cons, BEq.rfl, Option.some.injEq, Prod.mk.injEq] at hx
      obtain ⟨_, rfl⟩ := hx
      simp [Val.eraseFields, hw]
    · have hg' : (g == f) = false := by simp [hg]
      simp only [fieldIdx, hg', Bool.false_eq_true, ↓reduceIte, Option.map_eq_some_iff] at hi
      obtain ⟨j, hj, rfl⟩ := hi
      simp only [List.zip_cons_cons, List.find?_cons, hg'] at hx
      simp [Val.eraseFields, eraseFields_set_same d f w fs vs j a x hj hx hw]
  | (_, _) :: _, [], _, _, _, _, hx, _ => by simp at hx
  | [], _, _, _, _, hi, _, _ => by simp [fieldIdx] at hi

/-- A record's ghost field replaced: the same record, erased. -/
theorem eraseFields_set_ghost (d : RecDecl) (f : String) (hf : d.isGhost f = true) (w : Val) :
    ∀ (fs : List (String × Ty)) (vs : List Val) (i : Nat), fieldIdx f fs = some i →
      Val.eraseFields p d fs (vs.set i w) = Val.eraseFields p d fs vs
  | (g, ty) :: fs, v :: vs, i, hi => by
    by_cases hg : g = f
    · subst hg
      simp only [fieldIdx, BEq.rfl, ↓reduceIte, Option.some.injEq] at hi
      subst hi
      simp [Val.eraseFields, hf]
    · have hg' : (g == f) = false := by simp [hg]
      simp only [fieldIdx, hg', Bool.false_eq_true, ↓reduceIte, Option.map_eq_some_iff] at hi
      obtain ⟨j, hj, rfl⟩ := hi
      simp [Val.eraseFields, eraseFields_set_ghost d f hf w fs vs j hj]
  | (_, _) :: _, [], _, _ => by simp [Val.eraseFields]
  | [], _, _, hi => by simp [fieldIdx] at hi

/-- A field that has a position is a field. -/
theorem fieldIdx_mem (f : String) : ∀ (fs : List (String × Ty)) (i : Nat), fieldIdx f fs = some i →
    (fs.map (·.1)).contains f = true
  | [], _, h => by simp [fieldIdx] at h
  | (g, _) :: fs, i, h => by
    simp only [fieldIdx] at h
    by_cases hg : g = f
    · simp [hg]
    · have hg' : (g == f) = false := by simp [hg]
      simp only [hg', Bool.false_eq_true, ↓reduceIte, Option.map_eq_some_iff] at h
      obtain ⟨j, hj, _⟩ := h
      have := fieldIdx_mem f fs j hj
      simp_all

/-- Values with a position before the first replaced: the same values. -/
theorem setFrom_lt (k : Nat) (w : Val) : ∀ (j : Nat) (vs : List Val), k < j → setFrom k w j vs = vs
  | _, [], _ => rfl
  | j, v :: vs, h => by
    simp only [setFrom, setFrom_lt k w (j + 1) vs (by omega)]
    split <;> first | omega | rfl

/-- An element replaced by a value of the same erasure: the same elements,
erased. -/
theorem setFrom_same (k : Nat) (w : Val) :
    ∀ (j : Nat) (vs : List Val) (x : Val), getFrom k j vs = some x → w.erase p = x.erase p →
      (setFrom k w j vs).map (Val.erase p) = vs.map (Val.erase p)
  | _, [], _, h, _ => by simp [getFrom] at h
  | j, v :: vs, x, h, hw => by
    simp only [getFrom] at h
    simp only [setFrom, List.map_cons]
    split at h
    · cases h
      rename_i hk
      subst hk
      simp [*, setFrom_lt k w (k + 1) vs (by omega)]
    · simp [*, setFrom_same k w (j + 1) vs x h hw]

variable (c : Ctx) (hp : c.prog.records = p.records)
include hp

omit hp in
/-- The global rule of ghost fields: a field of a name some record declares
ghost is a ghost field wherever it is declared. -/
def GhostRule (p : Prog) : Prop :=
  ∀ d ∈ p.records, ∀ f, (d.fields.map (·.1)).contains f = true → p.ghostNames.contains f = true →
    d.isGhost f = true

/-- A record's field replaced by a value of the same erasure: the same
record, erased. -/
theorem setField_same {u x w u' : Val} {f : String} (hx : c.field u f = .ok x) (hu : c.setField u f w = .ok u')
    (hw : w.erase p = x.erase p) : u'.erase p = u.erase p := by
  cases u <;> simp only [Ctx.field, Ctx.type_] at hx <;> try cases hx
  rename_i name vs
  simp only [record?_eq c hp] at hx
  simp only [Ctx.setField, record?_eq c hp] at hu
  cases hd : p.record? name with
  | none => simp [hd] at hx
  | some d =>
    simp only [hd] at hx hu
    cases hi : fieldIdx f d.fields with
    | none => simp only [hi] at hu; cases hu
    | some i =>
      simp only [hi, Except.ok.injEq] at hu
      subst hu
      cases hf : (d.fields.zip vs).find? (·.1.1 == f) with
      | none => simp [hf] at hx
      | some ax =>
        obtain ⟨a, x'⟩ := ax
        simp only [hf, Except.ok.injEq] at hx
        subst hx
        simp [Val.eraseRecord, hd, eraseFields_set_same d f w d.fields vs i a x' hi hf hw]

/-- A record's field, of a name some record declares ghost, replaced: the
same record, erased. -/
theorem setField_ghost (hG : GhostRule p) {u w u' : Val} {f : String} (hu : c.setField u f w = .ok u')
    (hf : p.ghostNames.contains f = true) : u'.erase p = u.erase p := by
  cases u <;> simp only [Ctx.setField, Ctx.type_] at hu <;> try cases hu
  rename_i name vs
  simp only [record?_eq c hp] at hu
  cases hd : p.record? name with
  | none => simp [hd] at hu
  | some d =>
    simp only [hd] at hu
    cases hi : fieldIdx f d.fields with
    | none => simp [hi] at hu
    | some i =>
      simp only [hi, Except.ok.injEq] at hu
      subst hu
      have hgd := hG d (List.mem_of_find?_eq_some hd) f (fieldIdx_mem f d.fields i hi) hf
      simp [Val.eraseRecord, hd, eraseFields_set_ghost d f hgd w d.fields vs i hi]

omit hp in
/-- An array's element replaced by a value of the same erasure: the same
array, erased. -/
theorem setAt_same {u k x w u' : Val} (hx : c.at_ u k = .ok x) (hu : c.setAt u k w = .ok u')
    (hw : w.erase p = x.erase p) : u'.erase p = u.erase p := by
  simp only [Ctx.at_, Except.bind_eq_ok'] at hx
  obtain ⟨vs, hvs, j, hj, hx⟩ := hx
  simp only [Ctx.setAt, Except.bind_eq_ok'] at hu
  obtain ⟨vs', hvs', j', hj', hu⟩ := hu
  rw [hvs] at hvs'
  cases hvs'
  rw [hj] at hj'
  cases hj'
  cases hg : getFrom j 0 vs with
  | none => simp [hg] at hx
  | some x' =>
    simp only [hg, Except.ok.injEq] at hx
    subst hx
    have hs := setFrom_same j w 0 vs x' hg hw
    cases u <;> simp only [Ctx.elems, Ctx.type_] at hvs <;> try cases hvs
    all_goals
      simp only [Except.ok.injEq] at hu
      subst hu
      simp [hs]

/-- Assigning a place a value whose erasure is the erasure of the value it
holds leaves the environment's erasure unchanged. -/
theorem write_same : ∀ (q : Place) (env : Env) (w u : Val) (e : Env), c.read env q = .ok u →
    w.erase p = u.erase p → c.write env q w = .ok e → e.erase p = env.erase p
  | .var n, env, w, u, e, hr, hw, h => by
    simp only [Ctx.read] at hr
    cases hl : env.find? n with
    | none => simp [hl, Ctx.type_] at hr
    | some l =>
      simp only [hl, Except.ok.injEq] at hr
      subst hr
      simp only [Ctx.write, hl, Option.isSome_some, ↓reduceIte, Except.ok.injEq] at h
      subst h
      simp only [Env.erase, Env.mk.injEq, and_true, true_and]
      exact go_same n w env.locals l hl hw
  | .state, env, w, u, e, hr, hw, h => by
    simp only [Ctx.read, Except.ok.injEq] at hr
    simp only [Ctx.write, Except.ok.injEq] at h
    subst hr h
    simp [Env.erase, hw]
  | .field q f, env, w, u, e, hr, hw, h => by
    simp only [Ctx.read, Except.bind_eq_ok'] at hr
    obtain ⟨u0, hu0, hx⟩ := hr
    simp only [Ctx.write, Except.bind_eq_ok'] at h
    obtain ⟨u1, hu1, u', hu', h⟩ := h
    rw [hu0] at hu1
    cases hu1
    exact write_same q env u' u0 e hu0 (setField_same c hp hx hu' hw) h
  | .index q i, env, w, u, e, hr, hw, h => by
    simp only [Ctx.read, Except.bind_eq_ok'] at hr
    obtain ⟨u0, hu0, k, hk, hx⟩ := hr
    simp only [Ctx.write, Except.bind_eq_ok'] at h
    obtain ⟨u1, hu1, k1, hk1, u', hu', h⟩ := h
    rw [hu0] at hu1
    cases hu1
    rw [hk] at hk1
    cases hk1
    exact write_same q env u' u0 e hu0 (setAt_same c hx hu' hw) h

/-- Assigning a place through a ghost field leaves the environment's
erasure unchanged. -/
theorem write_ghost (hG : GhostRule p) : ∀ (q : Place) (env : Env) (w : Val) (e : Env),
    Ghost.Place.throughGhost p.ghostNames q = true → c.write env q w = .ok e → e.erase p = env.erase p
  | .var _, _, _, _, hq, _ => by simp [Ghost.Place.throughGhost] at hq
  | .state, _, _, _, hq, _ => by simp [Ghost.Place.throughGhost] at hq
  | .field q f, env, w, e, hq, h => by
    simp only [Ctx.write, Except.bind_eq_ok'] at h
    obtain ⟨u0, hu0, u', hu', h⟩ := h
    simp only [Ghost.Place.throughGhost, Bool.or_eq_true] at hq
    by_cases hq' : Ghost.Place.throughGhost p.ghostNames q = true
    · exact write_ghost hG q env u' e hq' h
    · have hf : p.ghostNames.contains f = true := by simpa [hq'] using hq
      exact write_same c hp q env u' u0 e hu0 (setField_ghost c hp hG hu' hf) h
  | .index q i, env, w, e, hq, h => by
    simp only [Ctx.write, Except.bind_eq_ok'] at h
    obtain ⟨_, _, _, _, _, _, h⟩ := h
    exact write_ghost hG q env _ e hq h

omit hp in
/-- Replacing the value of a local among the innermost `k` keeps the others. -/
theorem go_drop (x : String) (w : Val) :
    ∀ (ls : List Local) (k : Nat), (ls.take k).any (·.name == x) = true →
      (Ctx.write.go x w ls).drop k = ls.drop k
  | [], _, _ => rfl
  | _ :: _, 0, h => by simp at h
  | l :: ls, k + 1, h => by
    rw [Ctx.write.go]
    by_cases hn : l.name == x
    · simp [hn]
    · simp only [List.take_succ_cons, List.any_cons, hn, Bool.false_or] at h
      simp [hn, go_drop x w ls k h]

omit hp in
/-- Assigning a place in a local among the innermost `k` changes only those
locals. -/
theorem write_own (x : String) (k : Nat) : ∀ (q : Place) (env : Env) (w : Val) (e : Env),
    Ghost.Place.root? q = some x → (env.locals.take k).any (·.name == x) = true → c.write env q w = .ok e →
      e = { env with locals := e.locals } ∧ e.locals.drop k = env.locals.drop k
  | .var n, env, w, e, hq, hk, h => by
    simp only [Ghost.Place.root?, Option.some.injEq] at hq
    subst hq
    simp only [Ctx.write] at h
    split at h
    · cases h
      exact ⟨rfl, go_drop n w env.locals k hk⟩
    · cases h
  | .state, _, _, _, hq, _, _ => by simp [Ghost.Place.root?] at hq
  | .field q f, env, w, e, hq, hk, h => by
    simp only [Ctx.write, Except.bind_eq_ok'] at h
    obtain ⟨_, _, _, _, h⟩ := h
    exact write_own x k q env _ e hq hk h
  | .index q i, env, w, e, hq, hk, h => by
    simp only [Ctx.write, Except.bind_eq_ok'] at h
    obtain ⟨_, _, _, _, _, _, h⟩ := h
    exact write_own x k q env _ e hq hk h

end GhostUpdates

section GhostRuns

/-- Within a ghost update begun in an environment of `n0` locals whose
erasure is `e0`: `env` keeps those locals innermost-last and, with the
update's own locals left out, erases to `e0`; each of `own` names a local
declared since the update began. -/
def GhostInv (p : Prog) (e0 : Env) (n0 : Nat) (own : List String) (env : Env) : Prop :=
  n0 ≤ env.locals.length ∧ (env.trim n0).erase p = e0 ∧
    ∀ x ∈ own, (env.locals.take (env.locals.length - n0)).any (·.name == x) = true

variable {e0 : Env} {n0 : Nat}

/-- Whether a local among the innermost `k` has a name depends only on the
names. -/
theorem any_take_names (ls : List Local) (k : Nat) (x : String) :
    (ls.take k).any (·.name == x) = ((ls.map (·.name)).take k).any (· == x) := by
  rw [← List.map_take, List.any_map]
  rfl

/-- A local bound in a ghost update keeps the invariant. -/
theorem GhostInv.cons {own : List String} {env : Env} (l : Local) (h : GhostInv p e0 n0 own env) :
    GhostInv p e0 n0 own { env with locals := l :: env.locals } ∧
      (env.locals.length + 1 - n0 ≠ 0) := by
  obtain ⟨h1, h2, h3⟩ := h
  have hk : env.locals.length + 1 - n0 = (env.locals.length - n0) + 1 := by omega
  refine ⟨⟨by simp; omega, ?_, ?_⟩, by omega⟩
  · rw [← h2]
    simp [Env.trim, hk]
  · intro x hx
    simp only [List.length_cons, hk, List.take_succ_cons, List.any_cons, h3 x hx, Bool.or_true]

/-- A local declared in a ghost update keeps the invariant, and is the
update's own. -/
theorem GhostInv.let_ {own : List String} {env : Env} (l : Local) (h : GhostInv p e0 n0 own env) :
    GhostInv p e0 n0 (l.name :: own) { env with locals := l :: env.locals } := by
  obtain ⟨⟨h1, h2, h3⟩, hk⟩ := GhostInv.cons l h
  refine ⟨h1, h2, ?_⟩
  intro x hx
  simp only [List.mem_cons] at hx
  rcases hx with rfl | hx
  · obtain ⟨k, hk'⟩ : ∃ k, env.locals.length + 1 - n0 = k + 1 :=
      ⟨_, (Nat.succ_pred_eq_of_ne_zero hk).symm⟩
    simp [hk']
  · exact h3 x hx

/-- Locals bound in a ghost update keep the invariant. -/
theorem GhostInv.bindAll {own : List String} (bs : List (String × Val)) :
    ∀ {env : Env}, GhostInv p e0 n0 own env → GhostInv p e0 n0 own (env.bindAll bs) := by
  induction bs with
  | nil => intro env h; exact h
  | cons b bs ih =>
    intro env h
    simp only [Env.bindAll, List.foldl_cons] at ih ⊢
    exact ih (GhostInv.cons _ h).1

/-- An environment of the same erasure and the same locals' names keeps the
invariant. -/
theorem GhostInv.same {own : List String} {env env' : Env} (h : GhostInv p e0 n0 own env)
    (he : env'.erase p = env.erase p) (hn : env'.names = env.names) : GhostInv p e0 n0 own env' := by
  obtain ⟨h1, h2, h3⟩ := h
  have hl : env'.locals.length = env.locals.length := by
    simpa using congrArg List.length hn
  refine ⟨by omega, ?_, ?_⟩
  · rw [← Env.trim_erase, he, Env.trim_erase, h2]
  · intro x hx
    rw [any_take_names, hl]
    have := h3 x hx
    rw [any_take_names] at this
    simpa [Env.names, hn] using this

/-- An environment changed only in the update's own locals keeps the
invariant. -/
theorem GhostInv.own {own : List String} {env env' : Env} (h : GhostInv p e0 n0 own env)
    (he : env' = { env with locals := env'.locals })
    (hd : env'.locals.drop (env.locals.length - n0) = env.locals.drop (env.locals.length - n0))
    (hn : env'.names = env.names) : GhostInv p e0 n0 own env' := by
  obtain ⟨h1, h2, h3⟩ := h
  have hl : env'.locals.length = env.locals.length := by
    simpa using congrArg List.length hn
  refine ⟨by omega, ?_, ?_⟩
  · rw [← h2, he]
    simp only [Env.trim, hl, hd]
  · intro x hx
    rw [any_take_names, hl]
    have := h3 x hx
    rw [any_take_names] at this
    simpa [Env.names, hn] using this

/-- A block in a ghost update, its locals left out after it, keeps the
invariant. -/
theorem GhostInv.block {own own' : List String} {env e : Env} {new : List String}
    (h : GhostInv p e0 n0 own env) (he : GhostInv p e0 n0 own' e) (hn : e.names = new ++ env.names) :
    GhostInv p e0 n0 own (e.trim env.locals.length) := by
  obtain ⟨h1, h2, h3⟩ := h
  obtain ⟨_, h2', _⟩ := he
  have hl : e.locals.length = new.length + env.locals.length := by
    simpa using congrArg List.length hn
  have ht := trim_names hn
  have htl : (e.trim env.locals.length).locals.length = env.locals.length := by
    simpa using congrArg List.length ht
  refine ⟨by omega, ?_, ?_⟩
  · rw [← h2']
    simp only [Env.trim, List.drop_drop, List.length_drop]
    congr 3
    omega
  · intro x hx
    rw [any_take_names, htl]
    have := h3 x hx
    rw [any_take_names] at this
    simpa [Env.names, ht] using this

variable {t : Table} {fn : String}

/-- A loop in a ghost update keeps the invariant. -/
theorem foldl_ghost {own : List String} (n : String) (r : Rep) (body : List Stmt)
    (hb : ∀ env e, GhostInv p e0 n0 own env → exec ⟨p, t, fn⟩ env body = .ok e →
      ∃ own', GhostInv p e0 n0 own' e) :
    ∀ (xs : List Int) (env e : Env), GhostInv p e0 n0 own env →
      xs.foldlM (init := env)
        (fun e x => do .ok ((← exec ⟨p, t, fn⟩ (e.bind n (.int x r)) body).trim e.locals.length)) = .ok e →
        GhostInv p e0 n0 own e
  | [], env, e, hi, h => by
    simp only [List.foldlM_nil, pure, Except.pure, Except.ok.injEq] at h
    rw [← h]
    exact hi
  | x :: xs, env, e, hi, h => by
    simp only [List.foldlM_cons, Except.bind_eq_ok'] at h
    obtain ⟨e1, ⟨e2, h2, h1⟩, h⟩ := h
    cases h1
    have hbi := (GhostInv.cons ⟨n, false, none, .int x r⟩ hi).1
    obtain ⟨own', he2⟩ := hb _ _ hbi h2
    obtain ⟨new, hn⟩ := exec_names _ _ _ _ h2
    have hn' : e2.names = (new ++ [n]) ++ env.names := by simpa [Env.bind, Env.names] using hn
    exact foldl_ghost n r body hb xs _ e (GhostInv.block hi he2 hn') h

mutual
/-- A statement of a ghost update keeps the invariant. -/
theorem step_ghost (hG : GhostRule p) : ∀ (env : Env) (s : Stmt) (own own' : List String) (e : Env),
    Ghost.inGhost p.ghostNames fn own s = .ok own' → GhostInv p e0 n0 own env →
      step ⟨p, t, fn⟩ env s = .ok e → GhostInv p e0 n0 own' e
  | env, .let_ n ty m x, own, own', e, hg, hi, h => by
    simp only [Ghost.inGhost, Except.ok.injEq] at hg
    subst hg
    simp only [step, Except.bind_eq_ok'] at h
    obtain ⟨_, _, _, _, h⟩ := h
    cases h
    exact GhostInv.let_ ⟨n, m, some ty, _⟩ hi
  | env, .assign q x, own, own', e, hg, hi, h => by
    simp only [Ghost.inGhost] at hg
    split at hg
    · rename_i hq
      cases hg
      simp only [step, Except.bind_eq_ok'] at h
      obtain ⟨_, _, h⟩ := h
      have hn := assign_names _ h
      simp only [Ctx.assign, Except.bind_eq_ok'] at h
      obtain ⟨_, _, _, _, a, h, hr⟩ := h
      cases recheck_ok _ hr
      simp only [Bool.or_eq_true, Option.any_eq_true] at hq
      rcases hq with hq | ⟨y, hy, hyo⟩
      · exact GhostInv.same hi (write_ghost _ rfl hG q env _ e hq h) hn
      · have hk := hi.2.2 y (by simpa using hyo)
        obtain ⟨he, hd⟩ := write_own _ y _ q env _ e hy hk h
        exact GhostInv.own hi he hd hn
    · simp [Ghost.fail] at hg
  | env, .ite cnd yes no, own, own', e, hg, hi, h => by
    simp only [Ghost.inGhost, Except.bind_eq_ok'] at hg
    obtain ⟨o1, hyes, o2, hno, hg⟩ := hg
    cases hg
    simp only [step, Except.bind_eq_ok'] at h
    obtain ⟨v, _, h⟩ := h
    split at h
    · simp only [Except.bind_eq_ok'] at h
      obtain ⟨e1, h1, h⟩ := h
      cases h
      obtain ⟨_, hn⟩ := exec_names _ _ _ _ h1
      exact GhostInv.block hi (exec_ghost hG env yes own o1 e1 hyes hi h1) hn
    · simp only [Except.bind_eq_ok'] at h
      obtain ⟨e1, h1, h⟩ := h
      cases h
      obtain ⟨_, hn⟩ := exec_names _ _ _ _ h1
      exact GhostInv.block hi (exec_ghost hG env no own o2 e1 hno hi h1) hn
    · cases h
  | env, .for_ n d body, own, own', e, hg, hi, h => by
    simp only [Ghost.inGhost, Except.bind_eq_ok'] at hg
    obtain ⟨o1, hb, hg⟩ := hg
    cases hg
    simp only [step] at h
    split at h
    · exact foldl_ghost n _ body (fun env e hi h => ⟨o1, exec_ghost hG env body own o1 e hb hi h⟩)
        _ env e hi h
    · cases h
  | env, .emit _, _, _, _, hg, _, _ => by simp [Ghost.inGhost, Ghost.fail] at hg
  | env, .call _ _, _, _, _, hg, _, _ => by simp [Ghost.inGhost, Ghost.fail] at hg
  | env, .match_ x cases, own, own', e, hg, hi, h => by
    simp only [Ghost.inGhost, Except.bind_eq_ok'] at hg
    obtain ⟨_, hc, hg⟩ := hg
    cases hg
    simp only [step, Except.bind_eq_ok'] at h
    obtain ⟨v, _, h⟩ := h
    exact runCases_ghost hG env v cases own e hc hi h
  | env, .ghost body, own, own', e, hg, hi, h => by
    simp only [Ghost.inGhost, Except.bind_eq_ok'] at hg
    obtain ⟨o1, hb, hg⟩ := hg
    cases hg
    simp only [step] at h
    split at h
    · rename_i e1 h1
      cases h
      obtain ⟨_, hn⟩ := exec_names _ _ _ _ h1
      exact GhostInv.block hi (exec_ghost hG env body own o1 e1 hb hi h1) hn
    · cases h

/-- Statements of a ghost update keep the invariant. -/
theorem exec_ghost (hG : GhostRule p) : ∀ (env : Env) (ss : List Stmt) (own own' : List String) (e : Env),
    Ghost.inGhosts p.ghostNames fn own ss = .ok own' → GhostInv p e0 n0 own env →
      exec ⟨p, t, fn⟩ env ss = .ok e → GhostInv p e0 n0 own' e
  | env, [], own, own', e, hg, hi, h => by
    simp only [Ghost.inGhosts, Except.ok.injEq] at hg
    simp only [exec, Except.ok.injEq] at h
    subst hg h
    exact hi
  | env, s :: ss, own, own', e, hg, hi, h => by
    simp only [Ghost.inGhosts, Except.bind_eq_ok'] at hg
    obtain ⟨o1, hs, hss⟩ := hg
    simp only [exec, Except.bind_eq_ok'] at h
    obtain ⟨e1, h1, h⟩ := h
    exact exec_ghost hG e1 ss o1 own' e hss (step_ghost hG env s own o1 e1 hs hi h1) h

/-- A `match` statement in a ghost update keeps the invariant. -/
theorem runCases_ghost (hG : GhostRule p) :
    ∀ (env : Env) (v : Val) (ks : List Case) (own : List String) (e : Env),
    Ghost.inGhostCases p.ghostNames fn own ks = .ok () → GhostInv p e0 n0 own env →
      runCases ⟨p, t, fn⟩ env v ks = .ok e → GhostInv p e0 n0 own e
  | env, v, [], _, e, _, _, h => by simp [runCases] at h
  | env, v, .mk name binds body :: ks, own, e, hg, hi, h => by
    simp only [Ghost.inGhostCases, Except.bind_eq_ok'] at hg
    obtain ⟨o1, hb, hks⟩ := hg
    simp only [runCases, runCase] at h
    split at h
    · rename_i r hr
      cases hbs : armBinds name binds v with
      | none => simp [hbs] at hr
      | some bs =>
        simp only [hbs, Option.map_some, Option.some.injEq] at hr
        subst hr
        simp only [Except.bind_eq_ok'] at h
        obtain ⟨e1, h1, h⟩ := h
        cases h
        obtain ⟨new, hn⟩ := exec_names _ _ _ _ h1
        rw [bindAll_names, ← List.append_assoc] at hn
        exact GhostInv.block hi (exec_ghost hG _ body own o1 e1 hb (GhostInv.bindAll bs hi) h1) hn
    · exact runCases_ghost hG env v ks own e hks hi h
end

/-- A ghost update that ends without a fault, its own locals left out,
leaves the environment's erasure unchanged. -/
theorem ghost_erase (hG : GhostRule p) {env e : Env} {body : List Stmt} {own : List String}
    (hg : Ghost.inGhosts p.ghostNames fn [] body = .ok own) (h : exec ⟨p, t, fn⟩ env body = .ok e) :
    (e.trim env.locals.length).erase p = env.erase p := by
  have hi : GhostInv p (env.erase p) env.locals.length [] env := by
    refine ⟨Nat.le_refl _, ?_, by simp⟩
    simp [Env.trim]
  exact (exec_ghost hG env body [] own e hg hi h).2.1

end GhostRuns

section Statements

variable {t t' : Table} {fn : String}

/-- An environment without a block's locals, and its erasure without them. -/
theorem trim_erased {env e : Env} :
    Erased (Env.erase p) (.ok (e.trim env.locals.length))
      (.ok ((e.erase p).trim (env.erase p).locals.length)) := by
  simp [Erased, Env.trim_erase]

/-- A loop whose body runs as its erasure does: the loop, run as its erasure
does. -/
theorem foldl_erase (n : String) (r : Rep) (body body' : List Stmt)
    (hb : ∀ e, Erased (Env.erase p) (exec ⟨p, t, fn⟩ e body)
      (exec ⟨p.erase, t', fn⟩ (e.erase p) body')) :
    ∀ (xs : List Int) (env : Env), Erased (Env.erase p)
      (xs.foldlM (init := env)
        (fun e x => do .ok ((← exec ⟨p, t, fn⟩ (e.bind n (.int x r)) body).trim e.locals.length)))
      (xs.foldlM (init := env.erase p)
        (fun e x => do .ok ((← exec ⟨p.erase, t', fn⟩ (e.bind n (.int x r)) body').trim e.locals.length)))
  | [], env => rfl
  | x :: xs, env => by
    simp only [List.foldlM_cons]
    refine Erased.bind (Erased.bind ?_ fun e1 => trim_erased (env := env))
      fun e => foldl_erase n r body body' hb xs e
    have := hb (env.bind n (.int x r))
    rwa [← Env.bind_erase, Val.erase_int] at this

mutual
/-- Statements outside a ghost update, run in the erased program without
their ghost updates and from the erased environment, end in the erased
environment. -/
theorem exec_erase (ht : TableErased p t t') (hG : GhostRule p) : ∀ (env : Env) (ss : List Stmt),
    Ghost.stmts p p.ghostNames fn ss = .ok () →
      Erased (Env.erase p) (exec ⟨p, t, fn⟩ env ss)
        (exec ⟨p.erase, t', fn⟩ (env.erase p) (Stmt.eraseAll ss))
  | env, [], _ => by simp [exec, Erased, Stmt.eraseAll]
  | env, .ghost body :: ss, h => by
    simp only [Ghost.stmts, Ghost.stmt, Except.bind_eq_ok'] at h
    obtain ⟨_, ⟨own, hb, _⟩, hss⟩ := h
    simp only [exec, step, Stmt.eraseAll]
    cases hbody : exec ⟨p, t, fn⟩ env body with
    | error f => exact Or.inl rfl
    | ok e1 =>
      simp only [bind, Except.bind]
      rw [← ghost_erase hG hb hbody]
      exact exec_erase ht hG _ ss hss
  | env, .let_ n ty m x :: ss, h => by
    simp only [Ghost.stmts, Ghost.stmt, Checked.bind_ok] at h
    simp only [exec, step, Stmt.eraseAll]
    refine Erased.bind (Erased.bind (evalE_erase ht env x h.1) fun v => ?_) fun e => exec_erase ht hG e ss h.2
    rw [conform_prog]
    refine Erased.bind (Erased.of_eq (conform_erase ⟨p, t, fn⟩ rfl ty v)) fun w => ?_
    simp [Erased, Env.erase]
  | env, .assign q x :: ss, h => by
    simp only [Ghost.stmts, Ghost.stmt, Checked.bind_ok] at h
    simp only [exec, step, Stmt.eraseAll]
    exact Erased.bind (Erased.bind (evalE_erase ht env x h.1.2) fun v => assign_erase ht env q v h.1.1)
      fun e => exec_erase ht hG e ss h.2
  | env, .ite cnd yes no :: ss, h => by
    simp only [Ghost.stmts, Ghost.stmt, Checked.bind_ok] at h
    simp only [exec, step, Stmt.eraseAll]
    refine Erased.bind (Erased.bind (evalE_erase ht env cnd h.1.1) fun v => ?_) fun e => exec_erase ht hG e ss h.2
    cases v <;> simp only [Val.erase_bool, Val.erase_int, Val.erase_record, Val.erase_arr, Val.erase_seq,
      Val.erase_opt, Val.erase_variant] <;> try exact Erased.error _
    case bool b =>
      cases b
      · exact Erased.bind (exec_erase ht hG env no h.1.2.2) fun e => trim_erased
      · exact Erased.bind (exec_erase ht hG env yes h.1.2.1) fun e => trim_erased
  | env, .for_ n d body :: ss, h => by
    simp only [Ghost.stmts, Ghost.stmt, Checked.bind_ok] at h
    simp only [exec, step, Stmt.eraseAll]
    refine Erased.bind ?_ fun e => exec_erase ht hG e ss h.2
    have hd : (p.erase).domain? d = p.domain? d := rfl
    simp only [hd]
    cases p.domain? d with
    | none => exact Erased.error _
    | some dom =>
      cases hr : dom.rep? with
      | none => simp only [Option.bind_some, hr]; exact Erased.error _
      | some r =>
        simp only [Option.bind_some, hr]
        exact foldl_erase n r body _ (fun e => exec_erase ht hG e body h.1) _ env
  | env, .emit x :: ss, h => by
    simp only [Ghost.stmts, Ghost.stmt, Checked.bind_ok] at h
    simp only [exec, step, Stmt.eraseAll]
    exact Erased.bind
      (Erased.bind (evalE_erase ht env x h.1) fun v => Erased.of_eq (emit_erase ⟨p, t, fn⟩ env v))
      fun e => exec_erase ht hG e ss h.2
  | env, .call f args :: ss, h => by
    simp only [Ghost.stmts, Ghost.stmt, Checked.bind_ok] at h
    simp only [exec, step, Stmt.eraseAll, Ctx.sem?]
    refine Erased.bind (Erased.bind (evalEs_erase ht env args h.1) fun vs => ?_) fun e => exec_erase ht hG e ss h.2
    rcases ht f with ⟨h1, h2⟩ | ⟨s, s', h1, h2, hs⟩
    · simp only [h1, h2]
      exact Erased.error _
    · simp only [h1, h2]
      refine Erased.bind (hs env vs) fun r => ?_
      simp [Erased, Env.erase]
  | env, .match_ x cases :: ss, h => by
    simp only [Ghost.stmts, Ghost.stmt, Checked.bind_ok] at h
    simp only [exec, step, Stmt.eraseAll]
    exact Erased.bind (Erased.bind (evalE_erase ht env x h.1.1) fun v => runCases_erase ht hG env v cases h.1.2)
      fun e => exec_erase ht hG e ss h.2

/-- The cases of a `match` outside a ghost update, on an erased value in the
erased program and environment, end in the erased environment. -/
theorem runCases_erase (ht : TableErased p t t') (hG : GhostRule p) : ∀ (env : Env) (v : Val) (ks : List Case),
    Ghost.cases_ p p.ghostNames fn ks = .ok () →
      Erased (Env.erase p) (runCases ⟨p, t, fn⟩ env v ks)
        (runCases ⟨p.erase, t', fn⟩ (env.erase p) (v.erase p) (Case.eraseAll ks))
  | env, v, [], _ => by simp [runCases, Case.eraseAll]; exact Erased.error _
  | env, v, .mk name binds body :: ks, h => by
    simp only [Ghost.cases_, Checked.bind_ok] at h
    simp only [runCases, runCase, Case.eraseAll, armBinds_erase]
    cases armBinds name binds v with
    | none => exact runCases_erase ht hG env v ks h.2
    | some bs =>
      simp only [Option.map_some]
      rw [Env.bindAll_erase]
      exact Erased.bind (exec_erase ht hG (env.bindAll bs) body h.1) fun e => trim_erased
end

end Statements

section Functions

variable {t t' : Table}

/-- Erased arguments bound to parameters in an erased environment: the
environment after, erased. -/
theorem bindParams_erase (fn : String) :
    ∀ (env : Env) (ps : List (String × Ty)) (args : List Val),
      Erased (Env.erase p) (Ctx.bindParams ⟨p, t, fn⟩ env ps args)
        (Ctx.bindParams ⟨p.erase, t', fn⟩ (env.erase p) ps (args.map (Val.erase p)))
  | env, (n, ty) :: ps, a :: as => by
    simp only [Ctx.bindParams, List.map_cons]
    rw [conform_prog]
    refine Erased.bind (Erased.of_eq (conform_erase ⟨p, t, fn⟩ rfl ty a)) fun v => ?_
    rw [Env.bind_erase]
    exact bindParams_erase fn (env.bind n v) ps as
  | env, [], args => by
    cases args <;> simp [Ctx.bindParams, Erased]
  | env, _ :: _, [] => by simp [Ctx.bindParams, Erased]

/-- A function whose ghost fields are read and assigned only in ghost
updates means, without its ghost updates, its meaning with ghost state
erased. -/
theorem sem_erase (ht : TableErased p t t') (hG : GhostRule p) (f : Fn)
    (hf : Ghost.fn p p.ghostNames f = .ok ()) : SemErased p (f.sem p t) (f.erase.sem p.erase t') := by
  intro env args
  simp only [Ghost.fn, Checked.bind_ok] at hf
  obtain ⟨hbody, hres⟩ := hf
  simp only [Fn.sem, Fn.erase, List.length_map]
  split
  · exact Erased.error _
  · have henv : ({ env with locals := [] } : Env).erase p = { env.erase p with locals := [] } := by
      simp [Env.erase]
    rw [← henv]
    refine Erased.bind (bindParams_erase f.name _ f.params args) fun inner => ?_
    refine Erased.bind (exec_erase ht hG inner f.body hbody) fun after => ?_
    have hfin : ∀ r : Option Val, Erased (fun r : Env × Option Val => (r.1.erase p, r.2.map (Val.erase p)))
        (.ok ({ after with locals := env.locals }, r))
        (.ok ({ after.erase p with locals := (env.erase p).locals }, r.map (Val.erase p))) := by
      intro r
      simp [Erased, Env.erase]
    have hres' : ∀ (k : Option Val → Except Fault (Env × Option Val))
        (k' : Option Val → Except Fault (Env × Option Val)),
        (∀ r, Erased (fun r : Env × Option Val => (r.1.erase p, r.2.map (Val.erase p))) (k r)
          (k' (r.map (Val.erase p)))) →
        Erased (fun r : Env × Option Val => (r.1.erase p, r.2.map (Val.erase p)))
          (match f.result with
            | none => do let r ← pure none; k r
            | some (ty, e) => do
              let v ← evalE ⟨p, t, f.name⟩ after e
              let w ← Ctx.conform ⟨p, t, f.name⟩ ty v
              let r ← pure (some w)
              k r)
          (match f.result with
            | none => do let r ← pure none; k' r
            | some (ty, e) => do
              let v ← evalE ⟨p.erase, t', f.name⟩ (after.erase p) e
              let w ← Ctx.conform ⟨p, t, f.name⟩ ty v
              let r ← pure (some w)
              k' r) := by
      intro k k' hk
      rcases hr : f.result with _ | ⟨ty, e⟩
      · exact hk none
      · simp only [hr] at hres
        refine Erased.bind (evalE_erase ht after e hres) fun v => ?_
        exact Erased.bind (Erased.of_eq (conform_erase ⟨p, t, f.name⟩ rfl ty v)) fun w => hk (some w)
    by_cases hk : f.kind = .action
    · simp only [hk, BEq.rfl, ↓reduceIte]
      rw [conform_prog]
      refine Erased.bind (Erased.of_eq (conform_erase ⟨p, t, f.name⟩ rfl _ after.state)) fun _ => ?_
      exact hres' _ _ hfin
    · have hk2 : (f.kind == .action) = false := by simp [hk]
      simp only [hk2, Bool.false_eq_true, ↓reduceIte]
      rw [conform_prog]
      exact hres' _ _ hfin

/-- Tables of meanings built from functions whose ghost fields are read and
assigned only in ghost updates: the erased table, built from the erased
functions. -/
theorem table_erase (hG : GhostRule p) :
    ∀ (fs : List Fn) (t t' : Table), (∀ f ∈ fs, Ghost.fn p p.ghostNames f = .ok ()) →
      TableErased p t t' →
      TableErased p (fs.foldl (fun before f n => if n == f.name then some (f.sem p before) else before n) t)
        ((fs.map Fn.erase).foldl
          (fun before f n => if n == f.name then some (f.sem p.erase before) else before n) t')
  | [], t, t', _, ht => ht
  | f :: fs, t, t', hfs, ht => by
    simp only [List.map_cons, List.foldl_cons]
    refine table_erase hG fs _ _ (fun g hg => hfs g (List.mem_cons_of_mem f hg)) ?_
    intro n
    simp only [Fn.erase]
    by_cases hn : n = f.name
    · subst hn
      exact Or.inr ⟨_, _, by simp, by simp [Fn.erase], sem_erase ht hG f (hfs f (List.mem_cons_self))⟩
    · have hn' : (n == f.name) = false := by simp [hn]
      simp only [hn', Bool.false_eq_true, ↓reduceIte]
      exact ht n

end Functions

section Checks

/-- Each step of an accepted loop is accepted. -/
theorem forM_ok {α : Type} {f : α → Checked Unit} :
    ∀ {l : List α}, l.forM f = .ok () → ∀ a ∈ l, f a = .ok ()
  | [], _, a, ha => by simp at ha
  | b :: l, h, a, ha => by
    have h' : (f b >>= fun _ => l.forM f) = .ok () := h
    simp only [Checked.bind_ok] at h'
    simp only [List.mem_cons] at ha
    rcases ha with rfl | ha
    · exact h'.1
    · exact forM_ok h'.2 a ha

/-- What `Core.check` accepting a program says of its ghost fields: the
global rule, and each function's reads and assignments of them. -/
theorem checks_ghost (h : p.checks = true) :
    GhostRule p ∧ ∀ f ∈ p.fns, Ghost.fn p p.ghostNames f = .ok () := by
  unfold Prog.checks at h
  split at h
  · rename_i hc
    simp only [check, Checked.bind_ok, Prog.checkGhost] at hc
    obtain ⟨_, hrec, hfns⟩ := hc
    refine ⟨?_, forM_ok hfns⟩
    intro d hd f hf hg
    have hr := forM_ok hrec d hd
    simp only [Ghost.record, Checked.bind_ok] at hr
    have hn := forM_ok hr.2.2.2.2 f (by simpa using hf)
    simp only [hg, Bool.true_and] at hn
    cases hgd : d.isGhost f
    · simp [hgd] at hn
    · rfl
  · cases h

end Checks

/-- An erased program's table of meanings is its table with ghost state
erased. -/
theorem table_erased (h : p.checks = true) : TableErased p p.table p.erase.table := by
  obtain ⟨hG, hfns⟩ := checks_ghost h
  exact table_erase hG p.fns _ _ hfns fun _ => Or.inl ⟨rfl, rfl⟩

/-- Erasing ghost fields leaves every other field's run unchanged: for a
program `Core.check` accepts, a call of the erased program on erased inputs
gives the call's outcome with ghost state erased, or the call's fault,
unless the call stopped in a ghost update. -/
theorem eval_erase (h : p.checks = true) (fn : String) (state event : Val) (args : List Val) :
    Erased (Outcome.erase p) (eval p fn state event args)
      (eval p.erase fn (state.erase p) (event.erase p) (args.map (Val.erase p))) := by
  simp only [eval]
  rw [conforms_prog (p := p) (fun _ => none) (fun _ => none) fn]
  rw [conforms_erase ⟨p, fun _ => none, fn⟩ rfl, conforms_erase ⟨p, fun _ => none, fn⟩ rfl]
  have hs : (p.erase).state = p.state := rfl
  have he : (p.erase).event = p.event := rfl
  simp only [hs, he]
  split
  · exact Erased.error _
  · split
    · exact Erased.error _
    · rcases table_erased h fn with ⟨h1, h2⟩ | ⟨s, s', h1, h2, hss⟩
      · simp only [h1, h2]
        exact Erased.error _
      · simp only [h1, h2]
        have := hss { state, event } args
        simp only [Env.erase, List.map_nil] at this
        exact Erased.bind this fun r => by simp [Erased, Outcome.erase]

/-- A call that ends without a fault: the erased call gives its outcome,
ghost state erased. -/
theorem eval_erase_ok (h : p.checks = true) {fn : String} {state event : Val} {args : List Val} {o : Outcome}
    (he : eval p fn state event args = .ok o) :
    eval p.erase fn (state.erase p) (event.erase p) (args.map (Val.erase p)) = .ok (o.erase p) := by
  have := eval_erase h fn state event args
  rw [he] at this
  exact this

/-- A call that stops outside a ghost update: the erased call stops with
the same fault. -/
theorem eval_erase_error (h : p.checks = true) {fn : String} {state event : Val} {args : List Val} {f : Fault}
    (he : eval p fn state event args = .error f) (hf : f.isGhost = false) :
    eval p.erase fn (state.erase p) (event.erase p) (args.map (Val.erase p)) = .error f := by
  have := eval_erase h fn state event args
  rw [he] at this
  rcases this with h' | h'
  · simp [hf] at h'
  · exact h'

end UltrastateGraph.Core
