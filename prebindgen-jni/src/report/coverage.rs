use prebindgen_flat::Result;
use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet};
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::visit_mut::VisitMut;
use syn::{Expr, Item, Stmt, Token};

mod presence;
mod scope;
use scope::{Path, Scope};

#[derive(Default)]
pub(super) struct CapturedFunctions(BTreeMap<String, Vec<Vec<String>>>);

impl CapturedFunctions {
    pub(super) fn record(&mut self, items: &[(syn::Item, prebindgen::SourceLocation)]) {
        for (item, location) in items {
            let syn::Item::Fn(function) = item else {
                continue;
            };
            let name = &function.sig.ident;
            let module = location.crate_name.as_deref().unwrap_or("crate");
            let paths = self.0.entry(name.to_string()).or_default();
            // Keep unused captures in the inventory without adding validation
            // requirements for declarations Flat does not select.
            if let Ok(path) =
                syn::parse_str::<syn::Path>(&format!("{}::{name}", module.replace('-', "_")))
            {
                paths.push(Path::from_syn(&path).parts);
            }
        }
    }

    pub(super) fn record_path(&mut self, name: &str, path: &syn::Path) {
        self.0
            .entry(name.to_owned())
            .or_default()
            .push(Path::from_syn(path).parts);
    }

    pub(super) fn names(&self) -> impl Iterator<Item = &String> {
        self.0.keys()
    }

    pub(super) fn emitted_references<'a>(
        &'a self,
        rust: &str,
        locations: &'a BTreeMap<String, Location>,
    ) -> Result<References<'a>> {
        let mut file = syn::parse_file(rust).map_err(|error| format!("generated Rust: {error}"))?;
        let mut scan = EmittedReferences {
            captures: &self.0,
            location: None,
            references: References::default(),
            scopes: Vec::new(),
        };
        scan.scopes.push(Scope::items(file.items.iter()));
        let file_configuration = presence::conditional(&file.attrs);
        for item in &mut file.items {
            if let Item::Fn(function) = item {
                scan.location = locations.get(&function.sig.ident.to_string());
                if scan.location.is_some() {
                    if let Some(attr) = file_configuration {
                        scan.unknown_configuration(attr);
                    } else {
                        scan.visit_item_mut(item);
                    }
                }
            }
        }
        Ok(scan.references)
    }
}

#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct Location {
    pub(super) export: String,
    pub(super) role: &'static str,
}

const CONSTANT_GETTER: &str = "constant initializer";

impl Location {
    pub(super) fn getter(export: String) -> Self {
        Self {
            export,
            role: CONSTANT_GETTER,
        }
    }
}

#[derive(Default)]
pub(super) struct References<'a> {
    pub(super) found: BTreeMap<String, BTreeSet<(String, &'a Location)>>,
    pub(super) unknown: BTreeSet<String>,
    uncertain: BTreeSet<String>,
    unattributed_call: bool,
}

impl References<'_> {
    pub(super) fn is_uncertain(&self, name: &str) -> bool {
        self.unattributed_call || self.uncertain.contains(name)
    }
}

struct EmittedReferences<'a> {
    captures: &'a BTreeMap<String, Vec<Vec<String>>>,
    location: Option<&'a Location>,
    references: References<'a>,
    scopes: Vec<Scope>,
}

impl EmittedReferences<'_> {
    fn resolve(&self, path: &syn::Path, is_macro: bool) -> Option<Path> {
        scope::resolve(Path::from_syn(path), &self.scopes, is_macro)
    }

    fn unknown(&mut self, name: Option<&str>, syntax: impl ToTokens, reason: &str) {
        if let Some(location) = self
            .location
            .filter(|location| location.role == CONSTANT_GETTER)
        {
            self.unknown_at(location, name, syntax, reason);
        }
    }

    fn unknown_at(
        &mut self,
        location: &Location,
        name: Option<&str>,
        syntax: impl ToTokens,
        reason: &str,
    ) {
        if let Some(name) = name {
            self.references.uncertain.insert(name.to_owned());
        }
        self.references.unknown.insert(format!(
            "`{}` ({}), `` {} `` — {reason}",
            location.export,
            location.role,
            syntax.into_token_stream()
        ));
    }

    fn unknown_unattributed(&mut self, syntax: impl ToTokens, reason: &str) {
        if let Some(location) = self.location {
            self.references.unattributed_call = true;
            self.unknown_at(location, None, syntax, reason);
        }
    }

    fn unknown_configuration(&mut self, syntax: impl ToTokens) {
        self.unknown_unattributed(
            syntax,
            "callable presence unresolved under cfg, cfg_attr or test",
        );
    }

    fn skip_conditional(&mut self, attrs: &[syn::Attribute]) -> bool {
        let Some(attr) = presence::conditional(attrs) else {
            return false;
        };
        self.unknown_configuration(attr);
        true
    }

    fn unknown_glob_call(&mut self, location: &Location, path: &syn::Path) {
        // A glob may have renamed the callable or its root. The unresolved
        // call can affect any otherwise uncovered capture.
        self.references.unattributed_call = true;
        self.unknown_at(
            location,
            None,
            path,
            "callable identity unresolved through glob import",
        );
    }

    fn note_format_operand_mentions(&mut self, tokens: TokenStream) {
        // Operand tokens can mention a capture, but are not evidence that
        // the macro invokes it. Literal text is not an identifier.
        for token in tokens {
            match token {
                TokenTree::Group(group) => self.note_format_operand_mentions(group.stream()),
                TokenTree::Ident(ident) => {
                    let name = ident.to_string();
                    if self.captures.contains_key(&name) {
                        self.references.uncertain.insert(name);
                    } else if let Some(path) = self.resolve(&syn::Path::from(ident), false) {
                        if let Some(name) = path.parts.last() {
                            if self
                                .captures
                                .get(name)
                                .is_some_and(|captures| captures.contains(&path.parts))
                            {
                                self.references.uncertain.insert(name.clone());
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn block_has_opaque_item_macro(&self, block: &syn::Block) -> bool {
        let mut local_macros = BTreeSet::new();
        for statement in &block.stmts {
            match statement {
                Stmt::Item(Item::Macro(item)) => {
                    if let Some(name) = &item.ident {
                        local_macros.insert(name.to_string());
                    } else {
                        return true;
                    }
                }
                Stmt::Macro(item) => {
                    let path = &item.mac.path;
                    let locally_shadowed = path
                        .get_ident()
                        .is_some_and(|name| local_macros.contains(&name.to_string()));
                    if locally_shadowed
                        || presence::conditional(&item.attrs).is_some()
                        || self
                            .resolve(path, true)
                            .as_ref()
                            .and_then(ExpressionMacro::from_path)
                            .is_none()
                    {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }

    fn reference(&mut self, expr: &syn::ExprPath, direct_call: bool) {
        let Some(location) = self.location else {
            return;
        };
        if expr.qself.is_some() {
            if let Some(name) = expr.path.segments.last().map(|part| part.ident.to_string()) {
                if self.captures.contains_key(&name) {
                    self.unknown(Some(&name), expr, "associated callable identity unresolved");
                }
            }
            return;
        }
        let Some(path) = self.resolve(&expr.path, false) else {
            return;
        };
        if path.conditional_binding {
            self.unknown_configuration(&expr.path);
            return;
        }
        if let Some(opaque) = path.opaque_root {
            // An opaque path may also escape as a callable value.
            self.unknown_unattributed(&expr.path, opaque.reason());
            return;
        }
        let [root, .., name] = path.parts.as_slice() else {
            if let Some(name) = path
                .parts
                .last()
                .filter(|name| self.captures.contains_key(*name))
            {
                self.unknown(
                    Some(name),
                    &expr.path,
                    "unqualified callable path unresolved",
                );
            } else if path.glob_ambiguous {
                self.unknown_glob_call(location, &expr.path);
            }
            return;
        };
        let paths = self.captures.get(name);
        let matches_capture = paths.is_some_and(|paths| paths.contains(&path.parts));
        if path.glob_ambiguous && !matches_capture {
            self.unknown_glob_call(location, &expr.path);
        } else if matches_capture {
            if path.glob_ambiguous {
                self.unknown_at(
                    location,
                    Some(name),
                    &expr.path,
                    "glob import may supply a different callable path root",
                );
            } else if direct_call {
                self.references
                    .found
                    .entry(name.clone())
                    .or_default()
                    .insert((path.parts.join("::"), location));
            } else {
                self.unknown(
                    Some(name),
                    expr,
                    "callable value has no resolved invocation",
                );
            }
        } else if paths.is_some() && matches!(root.as_str(), "self" | "super" | "Self") {
            self.unknown(Some(name), &expr.path, "relative callable path unresolved");
        }
    }

    fn visit_items(&mut self, items: &mut [Item]) {
        // Rust modules have their own lexical imports.
        let outer = std::mem::replace(&mut self.scopes, vec![Scope::items(items.iter())]);
        for item in items {
            self.visit_item_mut(item);
        }
        self.scopes = outer;
    }

    fn visit_condition(&mut self, condition: &mut Expr) {
        if self.skip_conditional(presence::expr(condition)) {
            if let Expr::Let(binding) = condition {
                self.scopes
                    .last_mut()
                    .unwrap()
                    .bind_conditional_pattern(&mut binding.pat);
            }
            return;
        }
        match condition {
            Expr::Let(binding) => {
                // The initializer sees the outer name. The rest of a successful
                // condition and its body can see the new pattern bindings.
                self.visit_expr_mut(&mut binding.expr);
                self.visit_pat_mut(&mut binding.pat);
                self.scopes
                    .last_mut()
                    .unwrap()
                    .bind_pattern(&mut binding.pat);
            }
            Expr::Binary(chain) if matches!(chain.op, syn::BinOp::And(_)) => {
                self.visit_condition(&mut chain.left);
                self.visit_condition(&mut chain.right);
            }
            _ => self.visit_expr_mut(condition),
        }
    }

    fn visit_condition_body(&mut self, condition: &mut Expr, body: &mut syn::Block) {
        self.scopes.push(Scope::default());
        self.visit_condition(condition);
        self.visit_block_mut(body);
        self.scopes.pop();
    }
}

impl VisitMut for EmittedReferences<'_> {
    fn visit_item_mut(&mut self, item: &mut Item) {
        if self.skip_conditional(presence::item(item)) {
            // A conditional import or named item is already recorded by
            // Scope::items. A textual macro starts shadowing at its definition.
            if let Item::Macro(item) = item {
                if let Some(name) = &item.ident {
                    self.scopes.last_mut().unwrap().bind_conditional_macro(name);
                }
            }
        } else {
            syn::visit_mut::visit_item_mut(self, item);
        }
    }

    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        if !self.skip_conditional(presence::expr(expr)) {
            syn::visit_mut::visit_expr_mut(self, expr);
        }
    }

    fn visit_impl_item_mut(&mut self, item: &mut syn::ImplItem) {
        if !self.skip_conditional(presence::impl_item(item)) {
            syn::visit_mut::visit_impl_item_mut(self, item);
        }
    }

    fn visit_trait_item_mut(&mut self, item: &mut syn::TraitItem) {
        if !self.skip_conditional(presence::trait_item(item)) {
            syn::visit_mut::visit_trait_item_mut(self, item);
        }
    }

    fn visit_stmt_macro_mut(&mut self, invocation: &mut syn::StmtMacro) {
        if !self.skip_conditional(&invocation.attrs) {
            syn::visit_mut::visit_stmt_macro_mut(self, invocation);
        }
    }

    fn visit_field_value_mut(&mut self, field: &mut syn::FieldValue) {
        if !self.skip_conditional(&field.attrs) {
            syn::visit_mut::visit_field_value_mut(self, field);
        }
    }

    fn visit_item_mod_mut(&mut self, item: &mut syn::ItemMod) {
        if let Some((_, items)) = &mut item.content {
            self.visit_items(items);
        }
    }

    fn visit_block_mut(&mut self, block: &mut syn::Block) {
        self.scopes.push(Scope::items(block.stmts.iter().filter_map(
            |statement| match statement {
                Stmt::Item(item) => Some(item),
                _ => None,
            },
        )));
        // Item-producing statements can affect lookup throughout the block,
        // including calls that textually precede the invocation.
        if self.block_has_opaque_item_macro(block) {
            self.scopes.last_mut().unwrap().mark_opaque_item_macro();
        }
        syn::visit_mut::visit_block_mut(self, block);
        self.scopes.pop();
    }

    fn visit_local_mut(&mut self, local: &mut syn::Local) {
        if self.skip_conditional(&local.attrs) {
            self.scopes
                .last_mut()
                .unwrap()
                .bind_conditional_pattern(&mut local.pat);
        } else {
            syn::visit_mut::visit_local_mut(self, local);
            self.scopes.last_mut().unwrap().bind_pattern(&mut local.pat);
        }
    }

    fn visit_arm_mut(&mut self, arm: &mut syn::Arm) {
        if self.skip_conditional(&arm.attrs) {
            return;
        }
        self.visit_pat_mut(&mut arm.pat);
        let mut scope = Scope::default();
        scope.bind_pattern(&mut arm.pat);
        self.scopes.push(scope);
        if let Some((_, guard)) = &mut arm.guard {
            self.visit_condition(guard);
        }
        self.visit_expr_mut(&mut arm.body);
        self.scopes.pop();
    }

    fn visit_expr_if_mut(&mut self, expr: &mut syn::ExprIf) {
        self.visit_condition_body(&mut expr.cond, &mut expr.then_branch);
        if let Some((_, otherwise)) = &mut expr.else_branch {
            self.visit_expr_mut(otherwise);
        }
    }

    fn visit_expr_while_mut(&mut self, expr: &mut syn::ExprWhile) {
        self.visit_condition_body(&mut expr.cond, &mut expr.body);
    }

    fn visit_expr_for_loop_mut(&mut self, expr: &mut syn::ExprForLoop) {
        self.visit_expr_mut(&mut expr.expr);
        self.visit_pat_mut(&mut expr.pat);
        let mut scope = Scope::default();
        scope.bind_pattern(&mut expr.pat);
        self.scopes.push(scope);
        self.visit_block_mut(&mut expr.body);
        self.scopes.pop();
    }

    fn visit_item_fn_mut(&mut self, function: &mut syn::ItemFn) {
        self.scopes.push(Scope::function(&mut function.sig));
        syn::visit_mut::visit_item_fn_mut(self, function);
        self.scopes.pop();
    }

    fn visit_item_impl_mut(&mut self, item: &mut syn::ItemImpl) {
        self.scopes.push(Scope::generics(&item.generics));
        syn::visit_mut::visit_item_impl_mut(self, item);
        self.scopes.pop();
    }

    fn visit_item_trait_mut(&mut self, item: &mut syn::ItemTrait) {
        self.scopes.push(Scope::generics(&item.generics));
        syn::visit_mut::visit_item_trait_mut(self, item);
        self.scopes.pop();
    }

    fn visit_impl_item_fn_mut(&mut self, method: &mut syn::ImplItemFn) {
        self.scopes.push(Scope::function(&mut method.sig));
        syn::visit_mut::visit_impl_item_fn_mut(self, method);
        self.scopes.pop();
    }

    fn visit_trait_item_fn_mut(&mut self, method: &mut syn::TraitItemFn) {
        self.scopes.push(Scope::function(&mut method.sig));
        syn::visit_mut::visit_trait_item_fn_mut(self, method);
        self.scopes.pop();
    }

    fn visit_expr_closure_mut(&mut self, closure: &mut syn::ExprClosure) {
        let mut scope = Scope::default();
        for argument in &mut closure.inputs {
            scope.bind_pattern(argument);
        }
        self.scopes.push(scope);
        syn::visit_mut::visit_expr_closure_mut(self, closure);
        self.scopes.pop();
    }

    fn visit_item_macro_mut(&mut self, item: &mut syn::ItemMacro) {
        if let Some(name) = &item.ident {
            self.scopes.last_mut().unwrap().bind_macro(name);
        } else {
            self.visit_macro_mut(&mut item.mac);
        }
    }

    fn visit_macro_mut(&mut self, invocation: &mut syn::Macro) {
        let path = self.resolve(&invocation.path, true);
        if path.as_ref().is_some_and(|path| path.conditional_binding) {
            self.unknown_configuration(&invocation.path);
            return;
        }
        match path.as_ref().and_then(ExpressionMacro::from_path) {
            Some(ExpressionMacro::Matches) => {
                if let Ok(mut args) = syn::parse2::<Matches>(invocation.tokens.clone()) {
                    self.visit_expr_mut(&mut args.scrutinee);
                    self.visit_pat_mut(&mut args.pattern);
                    if let Some(mut guard) = args.guard {
                        let mut scope = Scope::default();
                        scope.bind_pattern(&mut args.pattern);
                        self.scopes.push(scope);
                        self.visit_condition(&mut guard);
                        self.scopes.pop();
                    }
                    return;
                }
            }
            Some(ExpressionMacro::Format) => {
                self.note_format_operand_mentions(invocation.tokens.clone());
            }
            Some(ExpressionMacro::DebugAssertion) => {
                self.unknown_unattributed(
                    &invocation.path,
                    "callable presence unresolved under debug-assertions configuration",
                );
                return;
            }
            Some(ExpressionMacro::Assertion) => {
                if let Ok(mut args) = Punctuated::<Expr, Token![,]>::parse_terminated
                    .parse2(invocation.tokens.clone())
                {
                    for arg in &mut args {
                        self.visit_expr_mut(arg);
                    }
                    return;
                }
            }
            _ => {}
        }
        // Opaque invocations can discard, synthesize or reinterpret tokens.
        self.unknown(
            None,
            &invocation.path,
            "macro expansion unavailable for callable attribution",
        );
    }

    fn visit_expr_call_mut(&mut self, call: &mut syn::ExprCall) {
        let mut callee = &mut *call.func;
        loop {
            if self.skip_conditional(presence::expr(callee)) {
                return;
            }
            match callee {
                Expr::Paren(paren) => callee = &mut paren.expr,
                Expr::Group(group) => callee = &mut group.expr,
                _ => break,
            }
        }
        if let Expr::Path(path) = callee {
            self.reference(path, true);
            syn::visit_mut::visit_expr_path_mut(self, path);
            for arg in &mut call.args {
                self.visit_expr_mut(arg);
            }
        } else {
            syn::visit_mut::visit_expr_call_mut(self, call);
        }
    }

    fn visit_expr_path_mut(&mut self, expr: &mut syn::ExprPath) {
        self.reference(expr, false);
        syn::visit_mut::visit_expr_path_mut(self, expr);
    }

    fn visit_expr_method_call_mut(&mut self, expr: &mut syn::ExprMethodCall) {
        let name = expr.method.to_string();
        if self.captures.contains_key(&name) {
            self.unknown(
                Some(&name),
                &expr.method,
                "method receiver type and callable identity unresolved",
            );
        }
        syn::visit_mut::visit_expr_method_call_mut(self, expr);
    }
}

enum ExpressionMacro {
    Matches,
    Assertion,
    DebugAssertion,
    Format,
}

impl ExpressionMacro {
    fn from_path(path: &Path) -> Option<Self> {
        if path.glob_ambiguous || path.conditional_binding || path.opaque_root.is_some() {
            return None;
        }
        let name = match path.parts.as_slice() {
            [name] => name.as_str(),
            [root, name] if root == "std" || root == "core" => name.as_str(),
            _ => return None,
        };
        match name {
            "matches" => Some(Self::Matches),
            "format" => Some(Self::Format),
            "assert" | "assert_eq" | "assert_ne" => Some(Self::Assertion),
            "debug_assert" | "debug_assert_eq" | "debug_assert_ne" => Some(Self::DebugAssertion),
            _ => None,
        }
    }
}

struct Matches {
    scrutinee: Expr,
    pattern: syn::Pat,
    guard: Option<Expr>,
}

impl Parse for Matches {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let scrutinee = input.parse()?;
        input.parse::<Token![,]>()?;
        let pattern = syn::Pat::parse_multi_with_leading_vert(input)?;
        let guard = if input.peek(Token![if]) {
            input.parse::<Token![if]>()?;
            Some(input.parse()?)
        } else {
            None
        };
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }
        Ok(Self {
            scrutinee,
            pattern,
            guard,
        })
    }
}
