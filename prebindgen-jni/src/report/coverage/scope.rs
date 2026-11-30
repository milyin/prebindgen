use std::collections::{BTreeMap, BTreeSet};
use syn::visit_mut::VisitMut;

#[derive(Clone)]
pub(super) struct Path {
    absolute: bool,
    pub(super) glob_ambiguous: bool,
    pub(super) parts: Vec<String>,
}

impl Path {
    pub(super) fn from_syn(path: &syn::Path) -> Self {
        Self {
            absolute: path.leading_colon.is_some(),
            glob_ambiguous: false,
            parts: path
                .segments
                .iter()
                .map(|segment| segment.ident.to_string())
                .collect(),
        }
    }

    fn rooted(&self) -> bool {
        self.absolute || self.parts.first().is_some_and(|part| part == "crate")
    }
}

#[derive(Default)]
pub(super) struct Scope {
    imports: BTreeMap<String, Path>,
    modules: BTreeSet<String>,
    type_parameters: BTreeSet<String>,
    values: BTreeSet<String>,
    bindings: BTreeSet<String>,
    has_glob: bool,
    macros: BTreeSet<String>,
}

impl Scope {
    pub(super) fn items<'a>(items: impl Iterator<Item = &'a syn::Item>) -> Self {
        let mut scope = Self::default();
        for item in items {
            match item {
                syn::Item::Use(item) => {
                    scope.import(&item.tree, item.leading_colon.is_some(), &mut Vec::new())
                }
                syn::Item::ExternCrate(item) => {
                    let local = item.rename.as_ref().map_or(&item.ident, |(_, name)| name);
                    scope.imports.insert(
                        local.to_string(),
                        Path {
                            absolute: true,
                            glob_ambiguous: false,
                            parts: vec![item.ident.to_string()],
                        },
                    );
                }
                syn::Item::Mod(item) => {
                    scope.modules.insert(item.ident.to_string());
                }
                syn::Item::Enum(item) => {
                    scope.modules.insert(item.ident.to_string());
                }
                syn::Item::Struct(item) => {
                    scope.modules.insert(item.ident.to_string());
                    if !matches!(item.fields, syn::Fields::Named(_)) {
                        scope.values.insert(item.ident.to_string());
                    }
                }
                syn::Item::Union(item) => {
                    scope.modules.insert(item.ident.to_string());
                }
                syn::Item::Trait(item) => {
                    scope.modules.insert(item.ident.to_string());
                }
                syn::Item::Type(item) => {
                    scope.modules.insert(item.ident.to_string());
                }
                syn::Item::Fn(item) => {
                    scope.values.insert(item.sig.ident.to_string());
                }
                syn::Item::Const(item) => {
                    scope.values.insert(item.ident.to_string());
                }
                syn::Item::Static(item) => {
                    scope.values.insert(item.ident.to_string());
                }
                _ => {}
            }
        }
        scope
    }

    fn import(&mut self, tree: &syn::UseTree, absolute: bool, prefix: &mut Vec<String>) {
        match tree {
            syn::UseTree::Path(path) => {
                prefix.push(path.ident.to_string());
                self.import(&path.tree, absolute, prefix);
                prefix.pop();
            }
            syn::UseTree::Group(group) => {
                for tree in &group.items {
                    self.import(tree, absolute, prefix);
                }
            }
            syn::UseTree::Name(name) => {
                let name = name.ident.to_string();
                if name == "self" {
                    if let Some(local) = prefix.last() {
                        self.bind_import(local.clone(), &name, absolute, prefix);
                    }
                } else {
                    self.bind_import(name.clone(), &name, absolute, prefix);
                }
            }
            syn::UseTree::Rename(rename) if rename.rename != "_" => {
                self.bind_import(
                    rename.rename.to_string(),
                    &rename.ident.to_string(),
                    absolute,
                    prefix,
                );
            }
            syn::UseTree::Glob(_) => self.has_glob = true,
            _ => {}
        }
    }

    fn bind_import(&mut self, local: String, name: &str, absolute: bool, prefix: &[String]) {
        let mut parts = prefix.to_vec();
        if name != "self" {
            parts.push(name.to_owned());
        }
        if !parts.is_empty() {
            self.imports.insert(
                local,
                Path {
                    absolute,
                    glob_ambiguous: false,
                    parts,
                },
            );
        }
    }

    pub(super) fn bind_pattern(&mut self, pattern: &mut syn::Pat) {
        Bindings(&mut self.bindings).visit_pat_mut(pattern);
    }

    pub(super) fn generics(generics: &syn::Generics) -> Self {
        Self {
            type_parameters: generics
                .type_params()
                .map(|param| param.ident.to_string())
                .collect(),
            ..Self::default()
        }
    }

    pub(super) fn function(signature: &mut syn::Signature) -> Self {
        let mut scope = Self::generics(&signature.generics);
        for argument in &mut signature.inputs {
            if let syn::FnArg::Typed(argument) = argument {
                scope.bind_pattern(&mut argument.pat);
            }
        }
        scope
    }

    pub(super) fn bind_macro(&mut self, name: &syn::Ident) {
        self.macros.insert(name.to_string());
    }
}

struct Bindings<'a>(&'a mut BTreeSet<String>);
impl VisitMut for Bindings<'_> {
    fn visit_expr_mut(&mut self, _expr: &mut syn::Expr) {}

    fn visit_pat_ident_mut(&mut self, binding: &mut syn::PatIdent) {
        self.0.insert(binding.ident.to_string());
        syn::visit_mut::visit_pat_ident_mut(self, binding);
    }
}

pub(super) fn resolve(mut path: Path, mut scopes: &[Scope], is_macro: bool) -> Option<Path> {
    // For bare macro calls Rust resolves textual scope before path imports.
    if is_macro
        && !path.rooted()
        && path.parts.len() == 1
        && scopes
            .iter()
            .any(|scope| scope.macros.contains(&path.parts[0]))
    {
        return None;
    }
    let mut seen = BTreeSet::new();
    let mut importing = false;
    let mut competing_glob = false;
    'resolve: while !path.rooted() {
        let root = path.parts.first()?;
        let single = path.parts.len() == 1;
        let mut imported = None;
        for (index, scope) in scopes.iter().enumerate().rev() {
            // A generic type root is a type, rather than a module or extern crate.
            // Imports resolve item paths and cannot bind a generic parameter.
            if !single && !importing && scope.type_parameters.contains(root) {
                return None;
            }
            let shadowed = if single {
                !is_macro
                    && (scope.values.contains(root) || !importing && scope.bindings.contains(root))
            } else {
                scope.modules.contains(root)
            };
            if shadowed {
                if competing_glob {
                    break 'resolve;
                }
                return None;
            }
            if let Some(target) = scope.imports.get(root) {
                // An import binding its own crate name can resolve in the enclosing scope.
                if !seen.insert((index, root.clone())) {
                    continue;
                }
                imported = Some((index, target.clone()));
                break;
            }
            // A closer glob can supply the root. An explicit import in the
            // same scope takes precedence over that scope's glob imports.
            competing_glob |= scope.has_glob;
        }
        let Some((index, mut target)) = imported else {
            break;
        };
        target.parts.extend(path.parts.into_iter().skip(1));
        path = target;
        scopes = &scopes[..=index];
        importing = true;
    }
    path.glob_ambiguous = competing_glob;
    Some(path)
}
