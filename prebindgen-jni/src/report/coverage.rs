use prebindgen_flat::Result;
use std::collections::{BTreeMap, BTreeSet};
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::visit_mut::VisitMut;
use syn::{Expr, Item, Stmt, Token};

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
                if let Some(path) = Path::from_syn(&path) {
                    paths.push(path.parts);
                }
            }
        }
    }

    pub(super) fn record_path(&mut self, name: &str, path: &syn::Path) {
        let captures = self.0.entry(name.to_owned()).or_default();
        if let Some(path) = Path::from_syn(path) {
            captures.push(path.parts);
        }
    }

    pub(super) fn names(&self) -> impl Iterator<Item = &String> {
        self.0.keys()
    }

    pub(super) fn emitted_references(&self, rust: &str) -> Result<BTreeSet<String>> {
        let mut file = syn::parse_file(rust).map_err(|error| format!("generated Rust: {error}"))?;
        let mut scan = EmittedReferences {
            captures: &self.0,
            found: BTreeSet::new(),
            scopes: Vec::new(),
        };
        scan.visit_file_mut(&mut file);
        Ok(scan.found)
    }
}

struct EmittedReferences<'a> {
    captures: &'a BTreeMap<String, Vec<Vec<String>>>,
    found: BTreeSet<String>,
    scopes: Vec<Scope>,
}

impl EmittedReferences<'_> {
    fn resolve(&self, path: &syn::Path, is_macro: bool) -> Option<Path> {
        scope::resolve(Path::from_syn(path)?, &self.scopes, is_macro)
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
    fn visit_file_mut(&mut self, file: &mut syn::File) {
        self.visit_items(&mut file.items);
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
        syn::visit_mut::visit_block_mut(self, block);
        self.scopes.pop();
    }

    fn visit_local_mut(&mut self, local: &mut syn::Local) {
        syn::visit_mut::visit_local_mut(self, local);
        self.scopes.last_mut().unwrap().bind_pattern(&mut local.pat);
    }

    fn visit_arm_mut(&mut self, arm: &mut syn::Arm) {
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
        let mut scope = Scope::default();
        for argument in &mut function.sig.inputs {
            if let syn::FnArg::Typed(argument) = argument {
                scope.bind_pattern(&mut argument.pat);
            }
        }
        self.scopes.push(scope);
        syn::visit_mut::visit_item_fn_mut(self, function);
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
        let Some(path) = self.resolve(&invocation.path, true) else {
            return;
        };
        // Assertion macros have expression operands. Other macros may discard
        // or reinterpret their token trees and require expansion to inspect.
        let name = match path.parts.as_slice() {
            [name] => name,
            [root, name] if root == "std" || root == "core" => name,
            _ => return,
        };
        if matches!(
            name.as_str(),
            "assert"
                | "assert_eq"
                | "assert_ne"
                | "debug_assert"
                | "debug_assert_eq"
                | "debug_assert_ne"
        ) {
            if let Ok(mut args) =
                Punctuated::<Expr, Token![,]>::parse_terminated.parse2(invocation.tokens.clone())
            {
                for arg in &mut args {
                    self.visit_expr_mut(arg);
                }
            }
        }
    }

    fn visit_expr_path_mut(&mut self, expr: &mut syn::ExprPath) {
        if expr.qself.is_none() {
            if let Some(path) = self.resolve(&expr.path, false) {
                if path.parts.len() > 1 {
                    let name = path.parts.last().unwrap();
                    if self
                        .captures
                        .get(name)
                        .is_some_and(|paths| paths.contains(&path.parts))
                    {
                        self.found.insert(name.clone());
                    }
                }
            }
        }
        syn::visit_mut::visit_expr_path_mut(self, expr);
    }
}
