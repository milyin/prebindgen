//! Typed Rust paths supplied by the binding crate.
use crate::DeclFunction;
use prebindgen_flat::{Flat, Function, Param, Result, Schema, TypeUse};
use quote::{format_ident, ToTokens};
use std::collections::BTreeSet;
use syn::{Ident, Type, TypeBareFn};

pub(crate) fn signature_return(signature: &TypeBareFn) -> Type {
    match &signature.output {
        syn::ReturnType::Type(_, ty) => *ty.clone(),
        syn::ReturnType::Default => syn::parse_quote!(()),
    }
}

pub(crate) struct LocalCallable {
    pub path: syn::Path,
    pub params: Vec<(Ident, Type)>,
    pub ret: Type,
}

impl LocalCallable {
    pub fn resolve<S: Schema>(flat: &Flat<S>, name: &str, signature: &TypeBareFn) -> Result<Self> {
        if signature.unsafety.is_some()
            || signature.abi.is_some()
            || signature.variadic.is_some()
            || signature.lifetimes.is_some()
        {
            return Err(format!(
                "`{name}` requires a safe Rust signature without explicit lifetime binders"
            ));
        }
        let path = syn::parse_str(name).map_err(|e| format!("callable path `{name}`: {e}"))?;
        let diagnostic = |e: String| format!("`{name}` signature: {e}");
        let mut names = BTreeSet::new();
        let mut params = Vec::new();
        for (index, arg) in signature.inputs.iter().enumerate() {
            let id = arg
                .name
                .as_ref()
                .map(|(id, _)| id.clone())
                .filter(|id| id != "_")
                .unwrap_or_else(|| format_ident!("arg{index}"));
            if !names.insert(id.to_string().trim_start_matches("r#").to_owned()) {
                return Err(format!("`{name}`: duplicate parameter `{id}`"));
            }
            if matches!(arg.ty, Type::ImplTrait(_)) {
                return Err(diagnostic(
                    "impl Trait cannot appear in a function pointer type".into(),
                ));
            }
            params.push((
                id,
                flat.resolve_parameter_type(&arg.ty).map_err(diagnostic)?,
            ));
        }
        Ok(Self {
            path,
            params,
            ret: flat
                .resolve_type(&signature_return(signature))
                .map_err(diagnostic)?,
        })
    }
}

impl<I, O, E> DeclFunction<I, O, E> {
    /// Include types mentioned only in a local signature when selecting captured items.
    pub fn signature_types(&self) -> impl Iterator<Item = Type> + '_ {
        self.signature.iter().flat_map(|sig| {
            sig.inputs
                .iter()
                .map(|p| p.ty.clone())
                .chain(std::iter::once(signature_return(sig)))
        })
    }

    /// Prepare a callable before configuring its exports. Return the Rust identifier
    /// for naming and leave the Flat lookup key in `self.name`. Local paths have
    /// independent owners even when their last segments match a captured function.
    pub fn prepare_callable<S: Schema>(&mut self, flat: &mut Flat<S>) -> Result<String> {
        let Some(signature) = &self.signature else {
            if syn::parse_str::<Ident>(&self.name).is_err() {
                return Err(format!(
                    "binding-local callable `{}` requires an explicit signature",
                    self.name
                ));
            }
            return Ok(self.name.clone());
        };
        let LocalCallable { path, params, ret } =
            LocalCallable::resolve(flat, &self.name, signature)?;
        let name = path.segments.last().unwrap().ident.clone();
        let key = format!("local:{}", path.to_token_stream());
        if let Some(existing) = flat.functions.get(&key) {
            if existing.ret.ty != ret
                || !existing
                    .params
                    .iter()
                    .map(|p| (&p.name, &p.ty.ty))
                    .eq(params.iter().map(|(id, ty)| (id, ty)))
            {
                return Err(format!("conflicting signatures for `{}`", self.name));
            }
        } else {
            let types = params.iter().map(|(_, ty)| ty);
            // Reject even mismatches hidden by argument coercions. Runtime calls
            // still use the original path directly.
            flat.guards
                .push(syn::parse_quote!(const _: fn(#(#types),*) -> #ret = #path;));
            flat.register_results_in(
                params
                    .iter()
                    .map(|(_, ty)| ty.clone())
                    .chain(std::iter::once(ret.clone())),
            );
            flat.functions.insert(
                key.clone(),
                Function {
                    metadata: Default::default(),
                    path,
                    name: name.clone(),
                    params: params
                        .into_iter()
                        .map(|(name, ty)| Param {
                            name,
                            ty: TypeUse {
                                ty,
                                slot: Default::default(),
                            },
                        })
                        .collect(),
                    ret: TypeUse {
                        ty: ret,
                        slot: Default::default(),
                    },
                    location: Default::default(),
                },
            );
        }
        self.signature = None;
        self.name = key;
        Ok(name.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fun, sig};
    use quote::quote;

    #[test]
    fn binding_local_guard_rejects_wrong_arguments_and_return_types() {
        let mut flat = Flat::<()>::parse([]).unwrap();
        let mut decl: DeclFunction<(), ()> = fun!(crate::read).sig(sig!((s: &String) -> i64));
        decl.prepare_callable(&mut flat).unwrap();
        let guards = &flat.guards;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("check.rs");
        for (definition, valid) in [
            ("fn read(_: &String) -> i64 { 1 }", true),
            // A direct call alone would allow &String to coerce to &str.
            ("fn read(_: &str) -> i64 { 1 }", false),
            ("fn read(_: &String) -> u64 { 1 }", false),
        ] {
            std::fs::write(&file, format!("{definition}\n{}", quote!(#(#guards) *))).unwrap();
            let output = std::process::Command::new("rustc")
                .args(["--crate-type=lib", "--emit=metadata", "--out-dir"])
                .arg(dir.path())
                .arg(&file)
                .output()
                .unwrap();
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.success(), valid, "{definition}: {stderr}");
            assert!(valid || stderr.contains("E0308"), "{stderr}");
        }
    }
}
