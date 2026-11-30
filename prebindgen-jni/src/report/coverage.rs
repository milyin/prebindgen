use prebindgen_flat::Result;
use std::collections::{BTreeMap, BTreeSet};
use syn::visit_mut::VisitMut;

#[derive(Default)]
pub(super) struct CapturedFunctions(BTreeMap<String, Vec<syn::Path>>);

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
            if let Ok(path) = syn::parse_str(&format!("{}::{name}", module.replace('-', "_"))) {
                paths.push(path);
            }
        }
    }

    pub(super) fn record_path(&mut self, name: &str, path: &syn::Path) {
        self.0
            .entry(name.to_owned())
            .or_default()
            .push(path.clone());
    }

    pub(super) fn names(&self) -> impl Iterator<Item = &String> {
        self.0.keys()
    }

    pub(super) fn emitted_references(&self, rust: &str) -> Result<BTreeSet<String>> {
        let mut file = syn::parse_file(rust).map_err(|error| format!("generated Rust: {error}"))?;
        let mut scan = EmittedReferences {
            captures: &self.0,
            found: BTreeSet::new(),
        };
        scan.visit_file_mut(&mut file);
        Ok(scan.found)
    }
}

struct EmittedReferences<'a> {
    captures: &'a BTreeMap<String, Vec<syn::Path>>,
    found: BTreeSet<String>,
}

impl VisitMut for EmittedReferences<'_> {
    fn visit_expr_path_mut(&mut self, expr: &mut syn::ExprPath) {
        // Compiled constructors, nested conversions, callbacks and error mappers
        // all emit qualified callable paths. Match those paths in expression
        // position, independently of which declaration made Flat select them.
        if expr.qself.is_none() && expr.path.segments.len() > 1 {
            if let Some(segment) = expr.path.segments.last() {
                let name = segment.ident.to_string();
                if self.captures.get(&name).is_some_and(|paths| {
                    paths.iter().any(|path| path.segments == expr.path.segments)
                }) {
                    self.found.insert(name);
                }
            }
        }
        syn::visit_mut::visit_expr_path_mut(self, expr);
    }
}
