//! Spike T3: Step's obligations per CASE arm, over the fields the arm reads.
//!
//! usage: obligations <spec dir> <cfg> <budget of evaluations per arm>

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

use tla_tools_checker::load::{self, Library};
use tla_tools_eval::{Evaluator, State, Value, bind_model};
use tla_tools_resolve::{
    DefBody, DefId, ExceptKey, Expr, ExprKind, Local, Pattern, RootName, Scope, Spec,
    is_standard_module,
};
use tla_tools_value::Symbol;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Root {
    S,
    E,
}

/// What an expression's value is, as far as the reads of `s` and `e` go.
#[derive(Clone, PartialEq, Debug)]
enum Src {
    /// `s` or `e`, whole or with some fields replaced.
    Root(Root),
    /// A field of `s` or `e`.
    Field(Root, Symbol),
    Other,
}

type Frame = HashMap<usize, Src>;

#[derive(Default)]
struct Reads {
    fields: BTreeSet<(Root, String)>,
    whole: BTreeSet<Root>,
    unsupported: Vec<&'static str>,
}

struct Analyzer<'a> {
    spec: &'a Spec,
    reads: Reads,
}

impl Analyzer<'_> {
    fn lookup(ctx: &[Frame], local: &Local) -> Src {
        ctx.len()
            .checked_sub(1 + local.hops)
            .and_then(|index| ctx[index].get(&local.slot).cloned())
            .unwrap_or(Src::Other)
    }

    /// The value is read as a whole.
    fn used(&mut self, src: Src) {
        match src {
            Src::Root(root) => {
                self.reads.whole.insert(root);
            }
            Src::Field(root, field) => {
                self.reads.fields.insert((root, field.as_str().to_owned()));
            }
            Src::Other => {}
        }
    }

    fn read(&mut self, expr: &Expr, ctx: &mut Vec<Frame>) {
        let src = self.value(expr, ctx);
        self.used(src);
    }

    fn bind(ctx: &mut [Frame], pattern: &Pattern) {
        let slots = match pattern {
            Pattern::Names(slots) | Pattern::Tuple(slots) => slots,
        };
        if let Some(frame) = ctx.last_mut() {
            for slot in slots {
                frame.insert(*slot, Src::Other);
            }
        }
    }

    /// The source of `expr`'s value; records every read on the way. A whole `s` passed to an
    /// operator, kept by EXCEPT, put in a record or returned by IF/CASE passes through
    /// unread: its fields keep their domains.
    fn value(&mut self, expr: &Expr, ctx: &mut Vec<Frame>) -> Src {
        match &expr.kind {
            ExprKind::Bool(_)
            | ExprKind::Int(_)
            | ExprKind::Str(_)
            | ExprKind::Const(_)
            | ExprKind::Var(_) => Src::Other,
            ExprKind::Local(local) => Self::lookup(ctx, local),
            ExprKind::Dot { record, field } => match self.value(record, ctx) {
                Src::Root(root) => {
                    self.reads.fields.insert((root, field.as_str().to_owned()));
                    Src::Field(root, *field)
                }
                other => {
                    self.used(other);
                    Src::Other
                }
            },
            ExprKind::Call { def, scope, args } => {
                let sources: Vec<Src> = args.iter().map(|arg| self.value(arg, ctx)).collect();
                let info = self.spec.def(*def);
                let module = self.spec.modules[info.module.index()].name.as_str();
                let DefBody::Expr(body) = &info.body else {
                    sources.into_iter().for_each(|src| self.used(src));
                    return Src::Other;
                };
                if is_standard_module(module) {
                    sources.into_iter().for_each(|src| self.used(src));
                    return Src::Other;
                }
                let mut callee: Vec<Frame> = match scope {
                    Scope::Global => Vec::new(),
                    Scope::Up(hops) => ctx[..ctx.len() - hops].to_vec(),
                    Scope::Instance { .. } => {
                        self.reads.unsupported.push("instance");
                        Vec::new()
                    }
                };
                callee.push(sources.into_iter().enumerate().collect());
                self.value(body, &mut callee)
            }
            ExprKind::Builtin { args, .. } => {
                args.iter().for_each(|arg| self.read(arg, ctx));
                Src::Other
            }
            ExprKind::And(items) | ExprKind::Or(items) => {
                items.iter().for_each(|item| self.read(item, ctx));
                Src::Other
            }
            ExprKind::If { cond, then, otherwise } => {
                self.read(cond, ctx);
                let then = self.value(then, ctx);
                let otherwise = self.value(otherwise, ctx);
                self.merge(then, otherwise)
            }
            ExprKind::Case { arms, other } => {
                let mut result: Option<Src> = None;
                for (cond, body) in arms {
                    self.read(cond, ctx);
                    let src = self.value(body, ctx);
                    result = Some(match result {
                        None => src,
                        Some(before) => self.merge(before, src),
                    });
                }
                if let Some(other) = other {
                    let src = self.value(other, ctx);
                    result = Some(match result {
                        None => src,
                        Some(before) => self.merge(before, src),
                    });
                }
                result.unwrap_or(Src::Other)
            }
            ExprKind::Quant { bounds, body, .. } | ExprKind::SetMap { bounds, body } => {
                for bound in bounds {
                    self.read(&bound.set, ctx);
                    Self::bind(ctx, &bound.pattern);
                }
                self.read(body, ctx);
                Src::Other
            }
            ExprKind::Function { bounds, body } => {
                for bound in bounds {
                    self.read(&bound.set, ctx);
                    Self::bind(ctx, &bound.pattern);
                }
                self.read(body, ctx);
                Src::Other
            }
            ExprKind::SetFilter { bound, pred } => {
                self.read(&bound.set, ctx);
                Self::bind(ctx, &bound.pattern);
                self.read(pred, ctx);
                Src::Other
            }
            ExprKind::Choose { pattern, set, body } => {
                if let Some(set) = set {
                    self.read(set, ctx);
                } else {
                    self.reads.unsupported.push("unbounded CHOOSE");
                }
                Self::bind(ctx, pattern);
                self.read(body, ctx);
                Src::Other
            }
            ExprKind::SetEnum(items) | ExprKind::Tuple(items) | ExprKind::Product(items) => {
                items.iter().for_each(|item| self.read(item, ctx));
                Src::Other
            }
            ExprKind::Record(fields) => {
                for (_, value) in fields {
                    // A whole s placed in the result passes through.
                    let src = self.value(value, ctx);
                    if let Src::Field(..) = src {
                        self.used(src);
                    }
                }
                Src::Other
            }
            ExprKind::RecordSet(fields) => {
                fields.iter().for_each(|(_, set)| self.read(set, ctx));
                Src::Other
            }
            ExprKind::FuncSet { domain, range } => {
                self.read(domain, ctx);
                self.read(range, ctx);
                Src::Other
            }
            ExprKind::FuncApp { func, args } => {
                self.read(func, ctx);
                args.iter().for_each(|arg| self.read(arg, ctx));
                Src::Other
            }
            ExprKind::Except { base, updates } => {
                let base = self.value(base, ctx);
                for update in updates {
                    for key in &update.path {
                        if let ExceptKey::Apply(args) = key {
                            args.iter().for_each(|arg| self.read(arg, ctx));
                        }
                    }
                    // `@` is the old value at the path: a read of its first field.
                    let at = match (&base, update.path.first()) {
                        (Src::Root(root), Some(ExceptKey::Field(field))) => Src::Field(*root, *field),
                        (Src::Root(root), _) => Src::Root(*root),
                        _ => Src::Other,
                    };
                    if let Some(frame) = ctx.last_mut() {
                        frame.insert(update.at, at);
                    }
                    let src = self.value(&update.value, ctx);
                    if let Src::Field(..) = src {
                        self.used(src);
                    }
                }
                // The record keeps the other fields of its base.
                base
            }
            _ => {
                self.reads.unsupported.push("construct outside TLA-core");
                self.reads.whole.insert(Root::S);
                self.reads.whole.insert(Root::E);
                Src::Other
            }
        }
    }

    fn merge(&mut self, left: Src, right: Src) -> Src {
        if left == right {
            return left;
        }
        self.used(left);
        self.used(right);
        Src::Other
    }
}

/// Outputs `a` and `b` from inputs `in_a` and `in_b` agree when equal, when each is its own
/// input passed through, or, for functions over one domain, when they agree key by key.
fn agrees(a: &Value, b: &Value, in_a: &Value, in_b: &Value) -> bool {
    let same = |x: &Value, y: &Value| x.equals(y).expect("comparable");
    if same(a, b) || (same(a, in_a) && same(b, in_b)) {
        return true;
    }
    let (Value::Func(fa), Value::Func(fb), Value::Func(ia), Value::Func(ib)) = (a, b, in_a, in_b)
    else {
        return false;
    };
    let domain = |f: &tla_tools_value::Func| f.keys.to_vec();
    if fa.keys.len() != fb.keys.len() || fa.keys.len() != ia.keys.len() || fa.keys.len() != ib.keys.len() {
        return false;
    }
    let keys = domain(fa);
    keys.iter().all(|key| {
        let at = |f: &Value| f.apply(key).expect("in the domain");
        agrees(&at(a), &at(b), &at(in_a), &at(in_b))
    })
}

fn def_id(spec: &Spec, name: &str) -> DefId {
    match spec.lookup(name) {
        Some(RootName::Def(def)) => def,
        _ => panic!("no definition {name}"),
    }
}

fn first_string(expr: &Expr) -> Option<String> {
    match &expr.kind {
        ExprKind::Str(text) => Some(text.as_str().to_owned()),
        ExprKind::Builtin { args, .. } => args.iter().find_map(first_string),
        _ => None,
    }
}

/// The values of one field of Node: a list, or a function set enumerated digit by digit.
enum Domain {
    List(Vec<Value>),
    Funcs { keys: Vec<Value>, range: Vec<Value> },
}

impl Domain {
    fn size(&self) -> u128 {
        match self {
            Domain::List(values) => values.len() as u128,
            Domain::Funcs { keys, range } => (range.len() as u128).pow(keys.len() as u32),
        }
    }

    fn get(&self, mut index: u128) -> Value {
        match self {
            Domain::List(values) => values[index as usize].clone(),
            Domain::Funcs { keys, range } => {
                let radix = range.len() as u128;
                let pairs = keys
                    .iter()
                    .map(|key| {
                        let value = range[(index % radix) as usize].clone();
                        index /= radix;
                        (key.clone(), value)
                    })
                    .collect();
                Value::function(pairs).expect("a function")
            }
        }
    }
}

// ---------------------------------------------------------------- tree walking

fn children(expr: &Expr) -> Vec<&Expr> {
    let mut out: Vec<&Expr> = Vec::new();
    match &expr.kind {
        ExprKind::Call { args, .. }
        | ExprKind::CallParam { args, .. }
        | ExprKind::CallConst { args, .. }
        | ExprKind::Builtin { args, .. } => out.extend(args),
        ExprKind::And(items)
        | ExprKind::Or(items)
        | ExprKind::SetEnum(items)
        | ExprKind::Tuple(items)
        | ExprKind::Product(items) => out.extend(items),
        ExprKind::If { cond, then, otherwise } => out.extend([&**cond, &**then, &**otherwise]),
        ExprKind::Case { arms, other } => {
            for (cond, body) in arms {
                out.extend([cond, body]);
            }
            out.extend(other.as_deref());
        }
        ExprKind::Quant { bounds, body, .. }
        | ExprKind::SetMap { bounds, body }
        | ExprKind::Function { bounds, body } => {
            out.extend(bounds.iter().map(|b| &b.set));
            out.push(body);
        }
        ExprKind::UnboundedQuant { body, .. } => out.push(body),
        ExprKind::Choose { set, body, .. } => {
            out.extend(set.as_deref());
            out.push(body);
        }
        ExprKind::SetFilter { bound, pred } => out.extend([&bound.set, &**pred]),
        ExprKind::Record(fields) | ExprKind::RecordSet(fields) => {
            out.extend(fields.iter().map(|(_, v)| v))
        }
        ExprKind::FuncSet { domain, range } => out.extend([&**domain, &**range]),
        ExprKind::FuncApp { func, args } => {
            out.push(func);
            out.extend(args);
        }
        ExprKind::Dot { record, .. } => out.push(record),
        ExprKind::Except { base, updates } => {
            out.push(base);
            for update in updates {
                for key in &update.path {
                    if let ExceptKey::Apply(args) = key {
                        out.extend(args);
                    }
                }
                out.push(&update.value);
            }
        }
        _ => {}
    }
    out
}

fn children_mut(expr: &mut Expr) -> Vec<&mut Expr> {
    let mut out: Vec<&mut Expr> = Vec::new();
    match &mut expr.kind {
        ExprKind::Call { args, .. }
        | ExprKind::CallParam { args, .. }
        | ExprKind::CallConst { args, .. }
        | ExprKind::Builtin { args, .. } => out.extend(args.iter_mut()),
        ExprKind::And(items)
        | ExprKind::Or(items)
        | ExprKind::SetEnum(items)
        | ExprKind::Tuple(items)
        | ExprKind::Product(items) => out.extend(items.iter_mut()),
        ExprKind::If { cond, then, otherwise } => {
            out.extend([&mut **cond, &mut **then, &mut **otherwise])
        }
        ExprKind::Case { arms, other } => {
            for (cond, body) in arms.iter_mut() {
                out.push(cond);
                out.push(body);
            }
            if let Some(other) = other {
                out.push(other);
            }
        }
        ExprKind::Quant { bounds, body, .. }
        | ExprKind::SetMap { bounds, body }
        | ExprKind::Function { bounds, body } => {
            out.extend(bounds.iter_mut().map(|b| &mut b.set));
            out.push(body);
        }
        ExprKind::UnboundedQuant { body, .. } => out.push(body),
        ExprKind::Choose { set, body, .. } => {
            if let Some(set) = set {
                out.push(set);
            }
            out.push(body);
        }
        ExprKind::SetFilter { bound, pred } => {
            out.push(&mut bound.set);
            out.push(pred);
        }
        ExprKind::Record(fields) | ExprKind::RecordSet(fields) => {
            out.extend(fields.iter_mut().map(|(_, v)| v))
        }
        ExprKind::FuncSet { domain, range } => out.extend([&mut **domain, &mut **range]),
        ExprKind::FuncApp { func, args } => {
            out.push(func);
            out.extend(args.iter_mut());
        }
        ExprKind::Dot { record, .. } => out.push(record),
        ExprKind::Except { base, updates } => {
            out.push(base);
            for update in updates.iter_mut() {
                for key in update.path.iter_mut() {
                    if let ExceptKey::Apply(args) = key {
                        out.extend(args.iter_mut());
                    }
                }
                out.push(&mut update.value);
            }
        }
        _ => {}
    }
    out
}

/// Step's `s` at the arm's own level.
fn is_s(expr: &Expr) -> bool {
    matches!(expr.kind, ExprKind::Local(Local { hops: 0, slot: 0 }))
}

fn root_ctx() -> Vec<Frame> {
    vec![HashMap::from([(0, Src::Root(Root::S)), (1, Src::Root(Root::E))])]
}

/// The fields of `s` an expression of Step reads, and whether it returns `s` passed through.
fn reads_of(spec: &Spec, expr: &Expr) -> (Vec<String>, bool, bool) {
    let mut analyzer = Analyzer { spec, reads: Reads::default() };
    let src = analyzer.value(expr, &mut root_ctx());
    let fields = analyzer.reads.fields.iter().filter(|(r, _)| *r == Root::S).map(|(_, f)| f.clone()).collect();
    (fields, analyzer.reads.whole.contains(&Root::S), src == Src::Root(Root::S))
}

/// Outermost calls whose only arguments are `s` and whose callee reads fields of `s`.
fn candidates<'a>(spec: &Spec, expr: &'a Expr, out: &mut Vec<&'a Expr>) {
    if let ExprKind::Call { def, args, .. } = &expr.kind {
        let info = spec.def(*def);
        let standard = is_standard_module(spec.modules[info.module.index()].name.as_str());
        if !standard && !args.is_empty() && args.iter().all(is_s) {
            let (fields, whole, passes) = reads_of(spec, expr);
            if !fields.is_empty() && !whole && !passes {
                out.push(expr);
                return;
            }
        }
    }
    for child in children(expr) {
        candidates(spec, child, out);
    }
}

fn replace_calls(expr: &mut Expr, by_def: &HashMap<DefId, tla_tools_resolve::VarId>) {
    if let ExprKind::Call { def, args, .. } = &expr.kind
        && args.iter().all(is_s)
        && let Some(var) = by_def.get(def)
    {
        expr.kind = ExprKind::Var(*var);
        return;
    }
    for child in children_mut(expr) {
        replace_calls(child, by_def);
    }
}

// ---------------------------------------------------------------- the model

struct Model {
    spec: Arc<Spec>,
    evaluator: Evaluator,
    constants: Vec<tla_tools_eval::ConstBinding>,
    overrides: Vec<(DefId, tla_tools_eval::ConstBinding)>,
    domains: Vec<(String, Domain)>,
    var_s: usize,
    var_e: usize,
    var_a: Vec<tla_tools_resolve::VarId>,
}

impl Model {
    fn state(&self, node: &Value, event: &Value, abstracted: &[Value]) -> State {
        let mut values = vec![Value::Bool(false); self.spec.variables.len()];
        values[self.var_s] = node.clone();
        values[self.var_e] = event.clone();
        for (var, value) in self.var_a.iter().zip(abstracted) {
            values[var.index()] = value.clone();
        }
        Arc::from(values)
    }

    fn node(&self, base: &[(Symbol, Value)], fields: &[usize], mut index: u128) -> Value {
        let mut record = base.to_vec();
        for &i in fields {
            let size = self.domains[i].1.size();
            record[i].1 = self.domains[i].1.get(index % size);
            index /= size;
        }
        Value::record(record)
    }

    fn base(&self) -> Vec<(Symbol, Value)> {
        self.domains.iter().map(|(name, d)| (Symbol::intern(name), d.get(0))).collect()
    }

    fn field_indices(&self, names: &[String], whole: bool) -> Vec<usize> {
        (0..self.domains.len())
            .filter(|&i| whole || names.contains(&self.domains[i].0))
            .collect()
    }

    fn size(&self, fields: &[usize]) -> u128 {
        fields.iter().map(|&i| self.domains[i].1.size()).product()
    }
}

struct Rng(u64);
impl Rng {
    fn below(&mut self, bound: u128) -> u128 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as u128) % bound
    }
}

/// Runs `check` on 8 threads over `0..count`; the failure at the smallest index, if any.
fn search(count: u128, check: &(dyn Fn(u128) -> Option<String> + Sync)) -> (u128, Option<String>) {
    let failed = AtomicBool::new(false);
    let first: Mutex<Option<(u128, String)>> = Mutex::new(None);
    let counted = AtomicU64::new(0);
    std::thread::scope(|scope| {
        for t in 0..8u128 {
            let (failed, first, counted) = (&failed, &first, &counted);
            scope.spawn(move || {
                let mut index = t;
                let mut local = 0u64;
                while index < count && !failed.load(Ordering::Relaxed) {
                    local += 1;
                    if let Some(why) = check(index) {
                        failed.store(true, Ordering::Relaxed);
                        let mut slot = first.lock().unwrap();
                        if slot.as_ref().is_none_or(|(at, _)| index < *at) {
                            *slot = Some((index, why));
                        }
                    }
                    index += 8;
                }
                counted.fetch_add(local, Ordering::Relaxed);
            });
        }
    });
    (counted.load(Ordering::Relaxed) as u128, first.into_inner().unwrap().map(|(_, why)| why))
}

fn verdict(result: tla_tools_eval::Result<Value>) -> Option<String> {
    match result {
        Ok(Value::Bool(true)) => None,
        Ok(other) => Some(format!("OkStep = {other}")),
        Err(error) => Some(format!("error: {}", error.message)),
    }
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut args = std::env::args().skip(1);
    let spec_dir = PathBuf::from(args.next().expect("spec dir"));
    let cfg = PathBuf::from(args.next().expect("cfg"));
    let budget: u128 = args.next().map_or(200_000_000, |b| b.parse().expect("a number"));
    let joint_limit: u128 =
        std::env::var("JOINT_LIMIT").map_or(1_000_000, |v| v.parse().expect("a number"));

    let library = Library::new(&[spec_dir]);
    let Ok(loaded) = load::load(&root.join("tla/PriestObligations.tla"), &cfg, &library) else {
        panic!("load failed")
    };
    let Ok(bound) = bind_model(&loaded.spec, &loaded.config) else { panic!("bind failed") };
    let spec = Arc::new(loaded.spec);
    let evaluator = Evaluator::new(spec.clone(), bound.constants.clone())
        .with_overrides(bound.overrides.clone());
    let var = |name: &str| match spec.lookup(name) {
        Some(RootName::Var(id)) => id,
        _ => panic!("no variable {name}"),
    };

    let node_def = def_id(&spec, "Node");
    let DefBody::Expr(node_body) = &spec.def(node_def).body else { unreachable!() };
    let ExprKind::RecordSet(node_fields) = &node_body.kind else { panic!("Node is a record set") };
    let frames = evaluator.module_frames(node_def);
    let eval_set = |expr: &Expr| -> Vec<Value> {
        let expr = evaluator.spec_expr(node_def, expr).expect("in Node");
        let set = evaluator.eval_in(&frames, &expr, None, None).expect("a domain");
        set.elements().expect("finite").to_vec()
    };
    let domains: Vec<(String, Domain)> = node_fields
        .iter()
        .map(|(name, set)| {
            let domain = match &set.kind {
                ExprKind::FuncSet { domain, range } => {
                    Domain::Funcs { keys: eval_set(domain), range: eval_set(range) }
                }
                _ => Domain::List(eval_set(set)),
            };
            (name.as_str().to_owned(), domain)
        })
        .collect();
    let model = Model {
        spec: spec.clone(),
        evaluator: evaluator.clone(),
        constants: bound.constants.clone(),
        overrides: bound.overrides.clone(),
        domains,
        var_s: var("s").index(),
        var_e: var("e").index(),
        var_a: ["a1", "a2", "a3", "a4"].iter().map(|n| var(n)).collect(),
    };
    let admitted: u128 = model.domains.iter().map(|(_, d)| d.size()).product();

    let events = evaluator.eval_def(def_id(&spec, "Events"), None).expect("Event");
    let events: Vec<Value> = events.elements().expect("finite").to_vec();
    let tag_of = |event: &Value| match event.field(Symbol::intern("tag")).expect("a tag") {
        Value::Str(tag) => tag.as_str().to_owned(),
        _ => panic!("a string tag"),
    };
    println!(
        "Node admits {admitted} values; {} events; every pair: {}",
        events.len(),
        admitted * events.len() as u128
    );

    let step = def_id(&spec, "Step");
    let DefBody::Expr(step_body) = &spec.def(step).body else { unreachable!() };
    let ExprKind::Case { arms, .. } = &step_body.kind else { panic!("Step is a CASE") };
    let ok = def_id(&spec, "OkStep");
    let step_check = def_id(&spec, "OracleStepCheck");
    let base = model.base();
    let mut total: u128 = 0;
    let started_all = Instant::now();

    for (arm_index, (cond, body)) in arms.iter().enumerate() {
        let tag = first_string(cond).expect("an arm tests e.tag");
        let arm_events: Vec<&Value> = events.iter().filter(|e| tag_of(e) == tag).collect();
        let (mut names, whole, _) = reads_of(&spec, cond);
        let (body_names, body_whole, _) = reads_of(&spec, body);
        names.extend(body_names);
        let support = model.field_indices(&names, whole || body_whole);
        let joint = model.size(&support) * arm_events.len() as u128;

        let mut found = Vec::new();
        candidates(&spec, cond, &mut found);
        candidates(&spec, body, &mut found);
        let mut by_def: Vec<(DefId, &Expr)> = Vec::new();
        for call in found {
            let ExprKind::Call { def, .. } = &call.kind else { unreachable!() };
            if !by_def.iter().any(|(d, _)| d == def) {
                by_def.push((*def, call));
            }
        }

        if joint <= joint_limit || by_def.is_empty() {
            // ---- joint: every value of the fields the arm reads
            let names: Vec<&str> = support.iter().map(|&i| model.domains[i].0.as_str()).collect();
            if joint > budget {
                println!("{tag:<16} joint over {}: {joint} evaluations, over budget", names.join(", "));
                continue;
            }
            let started = Instant::now();
            let count = model.size(&support);
            let (counted, failure) = search(count, &|index| {
                let node = model.node(&base, &support, index);
                arm_events.iter().find_map(|event| {
                    verdict(evaluator.eval_def(ok, Some(&model.state(&node, event, &[]))))
                        .map(|why| format!("{why}\n    s = {node}\n    e = {event}"))
                })
            });
            total += counted * arm_events.len() as u128;
            println!(
                "{tag:<16} joint over [{}]: {} evaluations, {:.2} s, {}",
                names.join(", "),
                counted * arm_events.len() as u128,
                started.elapsed().as_secs_f64(),
                failure.map_or("holds".to_owned(), |why| format!("FAILS: {why}"))
            );
            continue;
        }

        // ---- abstracted: each candidate call becomes a variable over its result set
        println!("{tag:<16} joint would be {joint} evaluations; abstracting:");
        let mut images: Vec<Vec<Value>> = Vec::new();
        let step_frames = evaluator.module_frames(step);
        for (def, call) in &by_def {
            let (fields, _, _) = reads_of(&spec, call);
            let fields = model.field_indices(&fields, false);
            let call_expr = evaluator.spec_expr(step, call).expect("in Step");
            let started = Instant::now();
            let seen: Mutex<std::collections::BTreeMap<String, Value>> = Mutex::new(Default::default());
            let (counted, failure) = search(model.size(&fields), &|index| {
                let node = model.node(&base, &fields, index);
                let frames = evaluator.bind(&step_frames, 0, node.clone());
                let frames = evaluator.bind(&frames, 1, Value::Bool(false));
                match evaluator.eval_in(&frames, &call_expr, None, None) {
                    Ok(value) => {
                        let key = value.to_string();
                        let mut seen = seen.lock().unwrap();
                        seen.entry(key).or_insert(value);
                        None
                    }
                    Err(error) => Some(format!("error: {}\n    s = {node}", error.message)),
                }
            });
            total += counted;
            let image: Vec<Value> = seen.into_inner().unwrap().into_values().collect();
            let names: Vec<&str> = fields.iter().map(|&i| model.domains[i].0.as_str()).collect();
            println!(
                "    {:<12} over [{}]: {counted} evaluations, {:.2} s, {} results{}",
                spec.def(*def).name.as_str(),
                names.join(", "),
                started.elapsed().as_secs_f64(),
                image.len(),
                failure.map_or(String::new(), |why| format!(", FAILS: {why}"))
            );
            images.push(image);
        }

        // The spec with the arm's calls replaced by a1, a2, ...
        let mut rewritten = (*spec).clone();
        let replace: HashMap<DefId, tla_tools_resolve::VarId> =
            by_def.iter().zip(&model.var_a).map(|((d, _), v)| (*d, *v)).collect();
        {
            let DefBody::Expr(body) = &mut rewritten.defs[step.index()].body else { unreachable!() };
            let ExprKind::Case { arms, .. } = &mut body.kind else { unreachable!() };
            let (cond, body) = &mut arms[arm_index];
            replace_calls(cond, &replace);
            replace_calls(body, &replace);
        }
        let rewritten = Arc::new(rewritten);
        let abstracted = Evaluator::new(rewritten.clone(), model.constants.clone())
            .with_overrides(model.overrides.clone());
        let DefBody::Expr(new_body) = &rewritten.def(step).body else { unreachable!() };
        let ExprKind::Case { arms: new_arms, .. } = &new_body.kind else { unreachable!() };
        let (new_cond, new_arm) = &new_arms[arm_index];
        let (mut rest, whole_c, _) = reads_of(&rewritten, new_cond);
        let (rest_body, whole_b, _) = reads_of(&rewritten, new_arm);
        rest.extend(rest_body);
        let rest = model.field_indices(&rest, whole_c || whole_b);
        let image_sizes: Vec<u128> = images.iter().map(|i| i.len() as u128).collect();
        let combos: u128 = image_sizes.iter().product();
        let count = model.size(&rest) * combos;
        let names: Vec<&str> = rest.iter().map(|&i| model.domains[i].0.as_str()).collect();
        let started = Instant::now();
        let (counted, failure) = search(count, &|index| {
            let node = model.node(&base, &rest, index % model.size(&rest));
            let mut pick = index / model.size(&rest);
            let values: Vec<Value> = images
                .iter()
                .map(|image| {
                    let v = image[(pick % image.len() as u128) as usize].clone();
                    pick /= image.len() as u128;
                    v
                })
                .collect();
            arm_events.iter().find_map(|event| {
                verdict(abstracted.eval_def(ok, Some(&model.state(&node, event, &values)))).map(|why| {
                    format!("{why}\n    s = {node}\n    e = {event}\n    abstracted = {values:?}")
                })
            })
        });
        total += counted * arm_events.len() as u128;
        println!(
            "    arm over [{}] x results: {} evaluations, {:.2} s, {}",
            names.join(", "),
            counted * arm_events.len() as u128,
            started.elapsed().as_secs_f64(),
            failure.map_or("holds".to_owned(), |why| format!("FAILS (maybe spurious): {why}"))
        );

        // Cross-checks on random whole nodes: the rewrite is faithful, and the remaining reads
        // are sound.
        let mut rng = Rng(0x5eed ^ arm_index as u64);
        let (mut unfaithful, mut unsound) = (0, 0);
        let samples = 20_000;
        for _ in 0..samples {
            let full: Vec<(Symbol, Value)> = model
                .domains
                .iter()
                .map(|(name, d)| (Symbol::intern(name), d.get(rng.below(d.size()))))
                .collect();
            let event = arm_events[rng.below(arm_events.len() as u128) as usize];
            let node = Value::record(full.clone());
            let actual: Vec<Value> = by_def
                .iter()
                .map(|(_, call)| {
                    let call_expr = evaluator.spec_expr(step, call).expect("in Step");
                    let frames = evaluator.bind(&step_frames, 0, node.clone());
                    let frames = evaluator.bind(&frames, 1, Value::Bool(false));
                    evaluator.eval_in(&frames, &call_expr, None, None).expect("evaluates")
                })
                .collect();
            let concrete = evaluator.eval_def(step_check, Some(&model.state(&node, event, &[])));
            let rewritten_step =
                abstracted.eval_def(step_check, Some(&model.state(&node, event, &actual)));
            match (&concrete, &rewritten_step) {
                (Ok(a), Ok(b)) if a.equals(b).expect("comparable") => {}
                (Err(_), Err(_)) => {}
                _ => unfaithful += 1,
            }
            let mut other = full.clone();
            for (i, (name, d)) in model.domains.iter().enumerate() {
                if !rest.contains(&i) {
                    other[i] = (Symbol::intern(name), d.get(rng.below(d.size())));
                }
            }
            let other_node = Value::record(other.clone());
            let a = abstracted.eval_def(step_check, Some(&model.state(&node, event, &actual)));
            let b = abstracted.eval_def(step_check, Some(&model.state(&other_node, event, &actual)));
            if let (Ok(a), Ok(b)) = (a, b) {
                let field = |v: &Value, f: &str| v.field(Symbol::intern(f)).expect("a field");
                let (na, nb) = (field(&a, "node"), field(&b, "node"));
                let mut agree = field(&a, "out").equals(&field(&b, "out")).expect("comparable");
                for (i, (name, _)) in model.domains.iter().enumerate() {
                    agree &= agrees(&field(&na, name), &field(&nb, name), &full[i].1, &other[i].1);
                }
                if !agree {
                    unsound += 1;
                }
            }
        }
        println!(
            "    cross-check on {samples} random whole nodes: rewrite differs {unfaithful}, remaining reads unsound {unsound}"
        );
    }
    println!(
        "\nevaluations run: {total}, in {:.2} s",
        started_all.elapsed().as_secs_f64()
    );
}
