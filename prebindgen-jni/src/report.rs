//! Generation-time diagnostics for the resolved JNI surface.
use super::*;
use prebindgen_conversions::{BoundFunction, ValueSource, Wire, WireNode};
use std::borrow::Cow;
use std::fmt::{Debug, Write};

mod plans;

/// Deterministic diagnostics produced by [`JniGenBuilder::build_with_report`].
pub struct JniSurfaceReport {
    unbound: Vec<String>,
    markdown: String,
}

impl JniSurfaceReport {
    /// Rendered Markdown, including source-function coverage.
    pub fn markdown(&self) -> &str {
        &self.markdown
    }

    /// Captured functions with no export, selected helper use or explicit exclusion.
    pub fn unbound_functions(&self) -> &[String] {
        &self.unbound
    }
}

#[derive(Default)]
pub(crate) struct ReportBuilder {
    captures: BTreeSet<String>,
    pub(crate) helper_candidates: BTreeSet<String>,
    pub(crate) constant_sources: BTreeSet<String>,
    exports: BTreeMap<String, Vec<String>>,
    plans: plans::Plans,
}

impl ReportBuilder {
    pub(crate) fn capture_functions(&mut self, items: &[(syn::Item, prebindgen::SourceLocation)]) {
        self.captures.extend(items.iter().filter_map(|(item, _)| {
            if let syn::Item::Fn(function) = item {
                Some(function.sig.ident.to_string())
            } else {
                None
            }
        }));
    }

    pub(crate) fn capture_plans(&mut self, flat: &JniBindings) {
        self.plans.capture(flat);
    }

    pub(crate) fn export<I: KotlinInputConversion, O: KotlinOutputConversion>(
        &mut self,
        binding: &BoundFunction<'_, I, O, JniFunction>,
        signature: &str,
        delivery: JniReturnDelivery,
    ) {
        let metadata = binding.metadata;
        let (scope, class) = metadata.placement.identity();
        let mut destination = metadata.package.clone();
        if !class.is_empty() {
            write!(destination, ".{class}").unwrap();
        }
        let path = binding.path;
        let source = quote!(#path);
        let mut entry = format!(
            "- {scope} `{destination}` · `` {} `` · Rust `{source}`\n",
            signature.replace('\n', " ")
        );
        let plan = self.plans.get(path, binding.name);
        for (index, param) in binding.params.iter().enumerate() {
            let conversion = plan.map_or("supplied converter", |call| call.inputs[index].as_str());
            writeln!(
                entry,
                "  - Input `{}: {}`: `{}` · conversion `{conversion}`",
                param.name,
                type_key(param.ty.ty),
                shape(param.ty.slot.input_node())
            )
            .unwrap();
        }
        let outcomes = binding.ret.slot.output_outcomes();
        let delivery = match delivery {
            JniReturnDelivery::Packet => "object-array packet",
            JniReturnDelivery::Direct => "direct or unit return with status capture",
            JniReturnDelivery::Capture => "typed return capture",
        };
        let conversion = plan.map_or("supplied converter", |call| call.output.as_str());
        writeln!(entry, "  - Output conversion: `{conversion}`").unwrap();
        writeln!(
            entry,
            "  - Success (Rust `{}`): `{}` via {delivery}",
            type_key(binding.ret.ty),
            shape(&outcomes.success)
        )
        .unwrap();
        if let Some(error) = &outcomes.source_error {
            writeln!(entry, "  - Source error (`onError`): `{}`", shape(error)).unwrap();
        }
        if let Some(error) = &outcomes.binding_failure {
            let receiver = if metadata.constant {
                "property initializer"
            } else if outcomes.source_error.is_some() {
                "`onBindingError`"
            } else {
                "`onError`"
            };
            writeln!(
                entry,
                "  - Binding failure ({receiver}): `{}`",
                shape(error)
            )
            .unwrap();
        }
        self.exports.entry(destination).or_default().push(entry);
    }

    pub(crate) fn finish(
        mut self,
        flat: &JniBindings,
        excluded: impl Fn(&str) -> bool,
    ) -> JniSurfaceReport {
        let mut markdown = format!(
            "# Resolved JNI surface\n\nBase package: `{}`\n",
            flat.metadata.package
        );
        for (destination, entries) in &mut self.exports {
            entries.sort();
            write!(markdown, "\n## `{destination}`\n\n").unwrap();
            for entry in entries {
                markdown.push_str(entry);
            }
        }

        markdown.push_str("\n## Type representations and canonical conversions\n\n");
        for ty in flat.types.values() {
            let source = type_key(&ty.ty);
            if let Some(class) = &ty.metadata.class {
                let representation = match &class.representation {
                    ClassRepresentation::Handle { gc_managed: true } => "GC-managed handle",
                    ClassRepresentation::Handle { gc_managed: false } => "handle",
                    ClassRepresentation::Data { .. } => "data class",
                    ClassRepresentation::Enum(_) => "enum",
                    ClassRepresentation::Sealed { .. } => "sealed class",
                    _ => unreachable!("emission requires resolved classes"),
                };
                writeln!(
                    markdown,
                    "- `{source}` → {representation} `{}.{}`",
                    class.pkg, class.name
                )
                .unwrap();
            }
            let conversion = &ty.metadata.conversion;
            for (direction, value) in [("input", &conversion.input), ("output", &conversion.output)]
            {
                if let Some(value) = value {
                    let operation = value_operation(&value.source);
                    writeln!(
                        markdown,
                        "- `{source}` {direction}: `{}` via `{operation}`",
                        type_key(&value.representation)
                    )
                    .unwrap();
                }
            }
        }

        let constant_getters = flat
            .metadata
            .constant_getters
            .iter()
            .map(|getter| (getter.sig.ident.to_string(), &getter.block))
            .collect::<BTreeMap<_, _>>();
        if !constant_getters.is_empty() {
            markdown.push_str("\n## Constant value sources\n\n");
            for (getter, body) in &constant_getters {
                writeln!(markdown, "- `{getter}`: `` {} ``", quote!(#body)).unwrap();
            }
        }

        markdown.push_str("\n## Source function coverage\n\n");
        markdown.push_str("| Function | Status |\n| --- | --- |\n");
        self.captures.extend(
            flat.functions
                .keys()
                .filter(|name| !constant_getters.contains_key(*name))
                .cloned(),
        );
        let mut unbound = Vec::new();
        for name in &self.captures {
            let function = flat.functions.get(name);
            let status = if function.is_some_and(|f| !f.metadata.is_empty())
                || self.constant_sources.contains(name)
            {
                "Bound"
            } else if excluded(name) {
                "Intentionally excluded"
            } else if function.is_some() && self.helper_candidates.contains(name) {
                "Selected helper"
            } else {
                unbound.push(name.clone());
                "Unbound"
            };
            writeln!(markdown, "| `{name}` | {status} |").unwrap();
        }
        JniSurfaceReport { unbound, markdown }
    }
}

fn value_operation(source: &ValueSource) -> Cow<'_, str> {
    match source {
        ValueSource::Function(name) => name.as_str().into(),
        ValueSource::LocalFunction(helper) => {
            let path = &helper.path;
            format!(
                "{}({}) -> {}",
                quote!(#path),
                type_key(&helper.param),
                type_key(&helper.ret),
            )
            .into()
        }
        ValueSource::Into { fallible: true } => "TryInto".into(),
        ValueSource::Into { fallible: false } => "Into".into(),
    }
}

fn wires(wires: &[Wire<JniWire>]) -> String {
    wires
        .iter()
        .map(|wire| match &wire.kind {
            JniWire::RHandle { handle, .. } => {
                format!("handle {} ({:?})", type_key(&handle.ty), handle.access)
            }
            JniWire::RScalar { primitive, .. } => {
                format!("{primitive:?} as {}", wire.kind.kotlin_type())
            }
            JniWire::KCallback { callback } => format!("callback {}", callback.fqn()),
            JniWire::SelectorTag { .. } => "Int selector".into(),
            JniWire::FrameBytes => "packed bytes".into(),
            JniWire::FrameUtf8 => "packed UTF-8".into(),
            JniWire::FrameRowRange { .. } => "packed row range".into(),
            JniWire::FrameInt128 { primitive, .. } => format!("packed {primitive:?}"),
            _ => wire.kind.kotlin_type().into(),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn shape<C: group::ChainMetadata, B: Debug, A: group::AnnotationMetadata, T: Debug>(
    node: &JniWireNode<C, B, A, T>,
) -> String {
    match node {
        WireNode::Leaf(leaves) => format!("[{}]", wires(leaves)),
        WireNode::Annotation { meta, child } => {
            let child = shape(child);
            if let Some(field) = meta.field() {
                format!("{field}: {child}")
            } else if let Some(name) = meta.output_name() {
                format!("{name}: {child}")
            } else {
                child
            }
        }
        WireNode::Chain { meta, child, .. } => {
            let presence = meta.optional().expect("JNI option encoding");
            let encoding = presence.niche().map_or_else(
                || "presence flag".to_owned(),
                |niche| format!("niche {niche:?} in {}", presence.discriminator()),
            );
            format!("Option ({encoding}) {}", shape(child))
        }
        WireNode::Container {
            meta,
            child,
            wires: carrier,
        } => {
            format!("{meta:?} [{}] of {}", wires(carrier), shape(child))
        }
        WireNode::Branch {
            meta,
            controls,
            children,
        } => {
            let children = children.iter().map(shape).collect::<Vec<_>>().join(", ");
            format!("{meta:?} [{}] ({children})", wires(controls))
        }
    }
}

#[cfg(test)]
mod tests;
