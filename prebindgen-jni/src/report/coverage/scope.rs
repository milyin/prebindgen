use std::collections::{BTreeMap, BTreeSet};
use syn::visit_mut::VisitMut;

use super::presence;

#[derive(Clone, Copy)]
pub(super) enum OpaqueRoot {
    LocalModule,
    ItemMacro,
}

impl OpaqueRoot {
    pub(super) fn reason(self) -> &'static str {
        match self {
            Self::LocalModule => "callable identity unresolved through local module or re-export",
            Self::ItemMacro => {
                "callable identity unresolved in a scope with opaque item macro expansion"
            }
        }
    }
}

#[derive(Clone)]
pub(super) struct Path {
    absolute: bool,
    pub(super) glob_ambiguous: bool,
    pub(super) conditional_binding: bool,
    pub(super) opaque_root: Option<OpaqueRoot>,
    pub(super) parts: Vec<String>,
}

impl Path {
    pub(super) fn from_syn(path: &syn::Path) -> Self {
        Self {
            absolute: path.leading_colon.is_some(),
            glob_ambiguous: false,
            conditional_binding: false,
            opaque_root: None,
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
    forwarding_modules: BTreeSet<String>,
    opaque_item_macro: bool,
    type_parameters: BTreeSet<String>,
    values: BTreeSet<String>,
    bindings: BTreeSet<String>,
    glob_names: BTreeSet<String>,
    opaque_glob: bool,
    conditional_names: BTreeSet<String>,
    conditional_glob: bool,
    macros: BTreeSet<String>,
}

impl Scope {
    pub(super) fn items<'a>(items: impl Iterator<Item = &'a syn::Item>) -> Self {
        let mut scope = Self::default();
        let mut glob_sources = Vec::new();
        let mut inline_modules = BTreeMap::new();
        let mut conditional_scope = Self::default();
        let mut conditional_globs = Vec::new();
        for item in items {
            let is_conditional = presence::conditional(presence::item(item)).is_some();
            let (scope, glob_sources) = if is_conditional {
                (&mut conditional_scope, &mut conditional_globs)
            } else {
                (&mut scope, &mut glob_sources)
            };
            match item {
                syn::Item::Use(item) => scope.import(
                    &item.tree,
                    item.leading_colon.is_some(),
                    &mut Vec::new(),
                    glob_sources,
                ),
                syn::Item::ExternCrate(item) => {
                    let local = item.rename.as_ref().map_or(&item.ident, |(_, name)| name);
                    scope.imports.insert(
                        local.to_string(),
                        Path {
                            absolute: true,
                            glob_ambiguous: false,
                            conditional_binding: false,
                            opaque_root: None,
                            parts: vec![item.ident.to_string()],
                        },
                    );
                }
                syn::Item::Mod(item) => {
                    let name = item.ident.to_string();
                    if let Some((_, items)) = item
                        .content
                        .as_ref()
                        .filter(|_| !is_conditional && item.attrs.is_empty())
                    {
                        inline_modules.insert(name.clone(), items);
                    }
                    // Only recognize the possibility of forwarding. Do not
                    // resolve imports or follow a nested module's export graph.
                    if !item.attrs.is_empty()
                        || item.content.as_ref().is_none_or(|(_, items)| {
                            items.iter().any(|item| match item {
                                syn::Item::Fn(item) => !item.attrs.is_empty(),
                                _ => true,
                            })
                        })
                    {
                        scope.forwarding_modules.insert(name.clone());
                    }
                    scope.modules.insert(name);
                }
                syn::Item::Macro(item) if item.ident.is_none() => {
                    scope.opaque_item_macro = true;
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
                syn::Item::TraitAlias(item) => {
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
        scope.conditional_names.extend(
            conditional_scope
                .modules
                .into_iter()
                .chain(conditional_scope.values)
                .chain(conditional_scope.imports.into_keys()),
        );
        scope.conditional_glob = !conditional_globs.is_empty();
        scope.opaque_item_macro |= conditional_scope.opaque_item_macro;
        for source in glob_sources {
            let names = source
                .filter(|source| !scope.conditional_names.contains(source))
                .and_then(|source| inline_modules.get(&source))
                .and_then(|items| Self::inline_binding_names(items));
            if let Some(names) = names {
                scope.glob_names.extend(names);
            } else {
                scope.opaque_glob = true;
            }
        }
        scope
    }

    fn inline_binding_names(items: &[syn::Item]) -> Option<BTreeSet<String>> {
        // A simple inline module can prove the absence of a competing root
        // from its explicitly written bindings. Re-export targets, nested
        // globs, attributes, and other item forms remain opaque.
        let mut scope = Self::default();
        let mut glob_sources = Vec::new();
        for item in items {
            match item {
                syn::Item::Mod(item) if item.attrs.is_empty() => {
                    scope.modules.insert(item.ident.to_string());
                }
                syn::Item::Use(item) if item.attrs.is_empty() => {
                    scope.import(
                        &item.tree,
                        item.leading_colon.is_some(),
                        &mut Vec::new(),
                        &mut glob_sources,
                    );
                }
                _ => return None,
            }
        }
        if !glob_sources.is_empty() {
            return None;
        }
        scope.modules.extend(scope.imports.into_keys());
        Some(scope.modules)
    }

    fn import(
        &mut self,
        tree: &syn::UseTree,
        absolute: bool,
        prefix: &mut Vec<String>,
        glob_sources: &mut Vec<Option<String>>,
    ) {
        match tree {
            syn::UseTree::Path(path) => {
                prefix.push(path.ident.to_string());
                self.import(&path.tree, absolute, prefix, glob_sources);
                prefix.pop();
            }
            syn::UseTree::Group(group) => {
                for tree in &group.items {
                    self.import(tree, absolute, prefix, glob_sources);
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
            syn::UseTree::Glob(_) => {
                let source = match prefix.as_slice() {
                    [root] if !absolute => Some(root.clone()),
                    _ => None,
                };
                glob_sources.push(source);
            }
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
                    conditional_binding: false,
                    opaque_root: None,
                    parts,
                },
            );
        }
    }

    pub(super) fn bind_pattern(&mut self, pattern: &mut syn::Pat) {
        let bindings = Bindings::collect(pattern);
        if bindings.conditional {
            self.conditional_names.extend(bindings.names);
        } else {
            self.bindings.extend(bindings.names);
        }
    }

    pub(super) fn bind_conditional_pattern(&mut self, pattern: &mut syn::Pat) {
        self.conditional_names
            .extend(Bindings::collect(pattern).names);
    }

    pub(super) fn bind_conditional_macro(&mut self, name: &syn::Ident) {
        self.conditional_names.insert(name.to_string());
    }

    pub(super) fn generics(generics: &syn::Generics) -> Self {
        let mut scope = Self::default();
        for param in generics.type_params() {
            let bindings = if presence::conditional(&param.attrs).is_some() {
                &mut scope.conditional_names
            } else {
                &mut scope.type_parameters
            };
            bindings.insert(param.ident.to_string());
        }
        scope
    }

    pub(super) fn function(signature: &mut syn::Signature) -> Self {
        let mut scope = Self::generics(&signature.generics);
        for argument in &mut signature.inputs {
            if let syn::FnArg::Typed(argument) = argument {
                if presence::conditional(&argument.attrs).is_some() {
                    scope.bind_conditional_pattern(&mut argument.pat);
                } else {
                    scope.bind_pattern(&mut argument.pat);
                }
            }
        }
        scope
    }

    pub(super) fn mark_opaque_item_macro(&mut self) {
        self.opaque_item_macro = true;
    }

    pub(super) fn bind_macro(&mut self, name: &syn::Ident) {
        self.macros.insert(name.to_string());
    }
}

#[derive(Default)]
struct Bindings {
    names: BTreeSet<String>,
    conditional: bool,
}

impl Bindings {
    fn collect(pattern: &mut syn::Pat) -> Self {
        let mut bindings = Self::default();
        bindings.visit_pat_mut(pattern);
        bindings
    }
}

impl VisitMut for Bindings {
    fn visit_expr_mut(&mut self, _expr: &mut syn::Expr) {}

    fn visit_attribute_mut(&mut self, attr: &mut syn::Attribute) {
        self.conditional |= presence::conditional(std::slice::from_ref(attr)).is_some();
    }

    fn visit_pat_ident_mut(&mut self, binding: &mut syn::PatIdent) {
        self.names.insert(binding.ident.to_string());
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
    let mut competing_item_macro = false;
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
            if scope.conditional_names.contains(root) {
                path.conditional_binding = true;
                return Some(path);
            }
            let shadowed = if single {
                !is_macro
                    && (scope.values.contains(root) || !importing && scope.bindings.contains(root))
            } else {
                scope.modules.contains(root)
            };
            if shadowed {
                if competing_glob || competing_item_macro {
                    break 'resolve;
                }
                if !single && scope.forwarding_modules.contains(root) {
                    path.opaque_root = Some(OpaqueRoot::LocalModule);
                    return Some(path);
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
            if scope.conditional_glob {
                path.conditional_binding = true;
                return Some(path);
            }
            competing_glob |= scope.opaque_glob || scope.glob_names.contains(root);
            competing_item_macro |= scope.opaque_item_macro;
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
    if competing_item_macro {
        path.opaque_root = Some(OpaqueRoot::ItemMacro);
    }
    Some(path)
}
