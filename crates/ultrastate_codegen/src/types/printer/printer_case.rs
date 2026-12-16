// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Builtin, DefId, Expr, ExprKind, Local};

use super::{Printed, Printer};
use crate::types::arm_scope::ArmScope;
use crate::types::env::Env;
use crate::types::top_case::TopCase;
use crate::utils::code::{bare, field as field_code, unblock, uses, variant};
use crate::utils::hoist::hoist;
use crate::utils::names::{cite, snake, variant_name};
use crate::utils::tidy::tidy;
use crate::{FnGroup, FnItem, GenError, RustType, TypeField};

impl Printer<'_> {
    /// `CASE x.tag = "A" -> ... [] x.tag = "B" -> ...` as a `match` on `x`'s variant. The arms
    /// of a function's top-level `CASE` become functions of their own. Each arm takes the type
    /// the context expects, or else the type of the arms before it. Where the context expects
    /// none and that fails, as for a first arm that is a sequence literal of two elements, the
    /// arms that print alone fix the type every arm then takes, as if the context expected it.
    pub(crate) fn case(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        let saved = self.snapshot(env);
        match self.case_arms(ctx, expr, env, want, false) {
            Err(first) if want.is_none() => {
                self.restore(&saved, env);
                let probed = self.case_arms(ctx, expr, env, None, true);
                self.restore(&saved, env);
                match probed {
                    Ok((_, ty)) if ty.is_fixed() => {
                        self.case_arms(ctx, expr, env, Some(&ty), false)
                    }
                    _ => Err(first),
                }
            }
            printed => printed,
        }
    }

    /// [`Printer::case`] with each arm taking `want`, or else the type of the arms before it.
    /// When `probe`, an arm that fails is left out, and the result is the type of the others.
    fn case_arms(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
        want: Option<&RustType>,
        probe: bool,
    ) -> Result<Printed, GenError> {
        let ExprKind::Case { arms, other } = &expr.kind else {
            return Err(GenError::Internal("a CASE expected".to_owned()));
        };
        let tags: Option<Vec<(Local, String)>> = arms.iter().map(|(c, _)| tag_of(c)).collect();
        let Some(tags) = tags.filter(|t| t.windows(2).all(|w| w[0].0 == w[1].0)) else {
            return Err(self.refuse(ctx, expr, "a CASE on other than one record's tag"));
        };
        let Some((local, _)) = tags.first() else {
            return Err(self.refuse(ctx, expr, "a CASE without arms"));
        };
        let (scrutinee, sty) = env.local(local)?;
        let RustType::Union(union, _) = sty else {
            return Err(self.refuse(ctx, expr, "a CASE on the tag of other than a union"));
        };
        let variants = self.table.union_variants(&union)?.to_vec();
        let covered = variants
            .iter()
            .all(|v| tags.iter().any(|(_, t)| t == v.tag()));
        if !covered && other.is_none() {
            return Err(self.refuse(
                ctx,
                expr,
                &format!("a CASE whose tags do not cover {union}"),
            ));
        }
        let top = self.top.take();
        let mut ty = want.cloned().unwrap_or(RustType::Unknown);
        let mut code = format!("match {scrutinee} {{\n");
        for ((_, tag), (cond, body)) in tags.iter().zip(arms) {
            let Some(v) = variants.iter().find(|v| v.tag() == tag) else {
                return Err(self.refuse(
                    ctx,
                    cond,
                    &format!("the tag {tag:?}, which {union} lacks"),
                ));
            };
            let scope = ArmScope {
                union: &union,
                scrutinee: &scrutinee,
                tag,
                fields: v.fields(),
                cond,
                body,
            };
            let arm = self.case_arm(ctx, &scope, env, top.as_ref(), &ty);
            match arm.and_then(|(arm, bt)| Ok((arm, ty.merge(&bt)?))) {
                Ok((arm, merged)) => {
                    ty = merged;
                    code.push_str(&arm);
                }
                Err(_) if probe => {}
                Err(error) => return Err(error),
            }
        }
        if let (false, Some(rest)) = (covered, other) {
            self.case_other(ctx, rest, env, (&mut code, &mut ty), probe)?;
        }
        self.top = top;
        code.push_str("    }");
        Ok((code, ty))
    }

    /// The `OTHER` arm `rest` appended to `code`, its type merged into `ty`; when `probe`, an
    /// `OTHER` that fails is left out.
    fn case_other(
        &mut self,
        ctx: DefId,
        rest: &Expr,
        env: &mut Env,
        (code, ty): (&mut String, &mut RustType),
        probe: bool,
    ) -> Result<(), GenError> {
        match self.branch(ctx, rest, None, env, Some(ty)) {
            Ok((rest, rt)) => {
                *ty = ty.merge(&rt)?;
                code.push_str(&format!("        _ => {},\n", bare(&rest)));
                Ok(())
            }
            Err(_) if probe => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// The `match` arm for one tag, and the type of its body. Each field of the variant is
    /// bound to a fresh local, `{scrutinee}_{field}`, that no other local of the function or the
    /// arm's function shadows.
    fn case_arm(
        &mut self,
        ctx: DefId,
        scope: &ArmScope<'_>,
        env: &mut Env,
        top: Option<&TopCase>,
        ty: &RustType,
    ) -> Result<(String, RustType), GenError> {
        let scrutinee = scope.scrutinee;
        let _previous = env.variant.insert(
            scrutinee.to_owned(),
            (scope.union.to_owned(), scope.tag.to_owned()),
        );
        let saved_used = top.map(|t| {
            let params = t.params.iter().map(|(n, _)| n.clone()).collect();
            std::mem::replace(&mut self.used, params)
        });
        let mut bound = Vec::new();
        for field in scope.fields {
            let local = self.fresh(&format!("{scrutinee}_{}", snake(field.name())));
            let key = (scrutinee.to_owned(), field.name().to_owned());
            let _shadowed = env.fields.insert(key, local.clone());
            bound.push((field, local));
        }
        let want = if *ty == RustType::Unknown {
            None
        } else {
            Some(ty)
        };
        let printed = self.branch(ctx, scope.body, None, env, want);
        for (field, local) in &bound {
            let _was = env
                .fields
                .remove(&(scrutinee.to_owned(), field.name().to_owned()));
            self.release(local);
        }
        if let Some(saved) = saved_used {
            self.used = saved;
        }
        let _matched = env.variant.remove(scrutinee);
        let (b, bt) = printed?;
        let used: Vec<(&TypeField, String)> = bound
            .into_iter()
            .filter(|(_, local)| uses(&b, local))
            .collect();
        let mut binds: Vec<String> = used
            .iter()
            .map(|(f, local)| field_code(&snake(f.name()), local))
            .collect();
        if used.len() < scope.fields.len() {
            binds.push("..".to_owned());
        }
        let pattern = variant(scope.union, scope.tag, &binds.join(", "));
        let arm = match top {
            Some(t) => self.arm_function(t, scope, (&b, &bt), &used, env)?,
            None => bare(&b),
        };
        Ok((format!("        {pattern} => {arm},\n"), bt))
    }

    /// The arm `b` of the top-level `CASE` of `t` as a function of its own, named after its
    /// caller and its tag, taking the parameters and variant fields it uses; returns its call.
    fn arm_function(
        &mut self,
        t: &TopCase,
        scope: &ArmScope<'_>,
        (b, bt): (&str, &RustType),
        used: &[(&TypeField, String)],
        env: &Env,
    ) -> Result<String, GenError> {
        let helper = format!("{}_{}", t.name, snake(&variant_name(scope.tag)));
        let at = self.location(env.module, scope.cond.span.start);
        let what = format!(
            "the arm `{}.tag = \"{}\"` of {}",
            scope.scrutinee, scope.tag, t.def_name
        );
        self.claim_fn(&helper, &what, Some(at.clone()))?;
        // The arm reads its variant's fields through their bindings; it takes the matched value
        // itself only when it uses it whole, as in `Send(s, e)`.
        let mut params = Vec::new();
        for (n, ty) in t.params.iter().filter(|(n, _)| uses(b, n)) {
            params.push((n.clone(), ty.compute_type()?));
        }
        for (f, local) in used {
            params.push((local.clone(), f.ty().storage_type()?));
        }
        let sig: Vec<String> = params.iter().map(|(n, ty)| format!("{n}: {ty}")).collect();
        let args: Vec<String> = params.iter().map(|(n, _)| n.clone()).collect();
        let at = cite(&at);
        let fn_names: Vec<String> = self.fns.iter().map(|f| f.name().to_owned()).collect();
        let body = unblock(&bare(&tidy(&hoist(b, &args, &fn_names))?));
        let code = format!(
            "/// From the arm `{}.tag = \"{}\"` of `{}` ({at}).\nfn {helper}({}) -> {} {{\n    {body}\n}}\n",
            scope.scrutinee,
            scope.tag,
            t.def_name,
            sig.join(", "),
            bt.compute_type()?,
        );
        self.fns
            .push(FnItem::new(&helper, code, FnGroup::Arm, false));
        Ok(format!("{helper}({})", args.join(", ")))
    }
}

/// The local and tag of a `CASE` condition `x.tag = "A"`.
pub(super) fn tag_of(cond: &Expr) -> Option<(Local, String)> {
    let ExprKind::Builtin {
        op: Builtin::Eq,
        args,
    } = &cond.kind
    else {
        return None;
    };
    let [left, right] = args.as_slice() else {
        return None;
    };
    let (ExprKind::Dot { record, field }, ExprKind::Str(tag)) = (&left.kind, &right.kind) else {
        return None;
    };
    let ExprKind::Local(local) = &record.kind else {
        return None;
    };
    (field.as_str() == "tag").then(|| (*local, tag.as_str().to_owned()))
}
