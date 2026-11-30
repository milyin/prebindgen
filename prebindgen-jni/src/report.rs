//! Generation-time diagnostics for the resolved JNI surface.
use super::*;
use prebindgen_conversions::{BoundFunction, ValueSource, Wire, WireNode};
use std::borrow::Cow;
use std::fmt::{Debug, Write};

mod coverage;
mod plans;

/// Deterministic diagnostics produced by [`JniGenBuilder::build_with_report`].
pub struct JniSurfaceReport {
    unbound: Vec<String>,
    unknown: Vec<String>,
    markdown: String,
}

impl JniSurfaceReport {
    /// Rendered Markdown, including source-function coverage.
    pub fn markdown(&self) -> &str {
        &self.markdown
    }

    /// Captured functions with no proven exported or selected helper use and
    /// no explicit exclusion. For coverage checks, also check
    /// [`Self::unknown_callable_sites`].
    pub fn unbound_functions(&self) -> &[String] {
        &self.unbound
    }

    /// Whether every capture has proven coverage or an explicit exclusion
    /// and there are no unknown callable sites.
    pub fn coverage_is_complete(&self) -> bool {
        self.unbound.is_empty() && self.unknown.is_empty()
    }

    /// Emitted sites where callable identity could not be established.
    /// Each entry gives the export, role, relevant syntax and reason.
    pub fn unknown_callable_sites(&self) -> &[String] {
        &self.unknown
    }
}

#[derive(Default)]
pub(crate) struct ReportBuilder {
    captures: coverage::CapturedFunctions,
    pub(crate) constant_sources: BTreeSet<String>,
    exports: BTreeMap<String, Vec<String>>,
    plans: plans::Plans,
    locations: BTreeMap<String, coverage::Location>,
}

impl ReportBuilder {
    pub(crate) fn capture_functions(&mut self, items: &[(syn::Item, prebindgen::SourceLocation)]) {
        self.captures.record(items);
    }

    pub(crate) fn capture_plans(&mut self, flat: &JniBindings) {
        self.plans.capture(flat);
    }

    pub(crate) fn export<I: KotlinInputConversion, O: KotlinOutputConversion>(
        &mut self,
        binding: &BoundFunction<'_, I, O, JniFunction>,
        symbol: &syn::Ident,
        signature: &str,
        typed_signatures: &[String],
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
        let signature = signature.replace('\n', " ");
        let export = format!("{destination} · {signature}");
        self.locations.insert(
            symbol.to_string(),
            coverage::Location {
                export: export.clone(),
                role: "native binding",
            },
        );
        if metadata.constant && path.segments.len() == 1 {
            self.locations.insert(
                path.segments[0].ident.to_string(),
                coverage::Location::getter(export),
            );
        }
        let mut entry =
            format!("- {scope} `{destination}` · `` {signature} `` · Rust `{source}`\n");
        for signature in typed_signatures {
            let signature = signature.replace('\n', " ");
            writeln!(entry, "  - Typed overload: `` {signature} ``").unwrap();
        }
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
        rust: &str,
        excluded: impl Fn(&str) -> bool,
    ) -> Result<JniSurfaceReport> {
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
        for (name, function) in &flat.functions {
            if !constant_getters.contains_key(name) {
                self.captures.record_path(name, &function.path);
            }
        }
        let referenced = self.captures.emitted_references(rust, &self.locations)?;
        let mut unbound = Vec::new();
        for name in self.captures.names() {
            let function = flat.functions.get(name);
            let status = if function.is_some_and(|f| !f.metadata.is_empty())
                || self.constant_sources.contains(name)
            {
                "Bound"
            } else if excluded(name) {
                "Intentionally excluded"
            } else if referenced.found.contains_key(name) {
                "Selected helper"
            } else {
                unbound.push(name.clone());
                if referenced.is_uncertain(name) {
                    "Unknown"
                } else {
                    "Unbound"
                }
            };
            writeln!(markdown, "| `{name}` | {status} |").unwrap();
        }
        if !referenced.found.is_empty() {
            markdown.push_str("\n## Emitted callable references\n\n");
            for entries in referenced.found.values() {
                for (path, location) in entries {
                    writeln!(
                        markdown,
                        "- `{path}` · {} · {}",
                        location.role, location.export
                    )
                    .unwrap();
                }
            }
        }
        let unknown: Vec<_> = referenced.unknown.into_iter().collect();
        if !unknown.is_empty() {
            markdown.push_str("\n## Unknown callable sites\n\nThese sites do not establish source-function coverage.\n\n");
            for site in &unknown {
                writeln!(markdown, "- {site}").unwrap();
            }
        }
        Ok(JniSurfaceReport {
            unbound,
            unknown,
            markdown,
        })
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
