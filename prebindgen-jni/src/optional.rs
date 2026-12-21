//! Nullable JNI occurrence metadata and emission.
use super::*;
pub(crate) fn absent(w: &JniWire, niche: Option<&JniNiche>, input: bool) -> Result<TokenStream> {
    if matches!(
        w,
        JniWire::FrameBytes | JniWire::FrameUtf8 | JniWire::FrameRowRange { .. }
    ) {
        return Ok(quote!(None));
    }
    if matches!(w, JniWire::FrameInt128 { .. }) {
        return Ok(quote!([0u8; 16]));
    }
    // Prepared text/bytes already are JVM references. Null means absent;
    // an empty buffer is a non-null JVM object, with no Rust Option wrapper.
    if matches!(
        w,
        JniWire::KString { .. } | JniWire::KByteArray { .. } | JniWire::KBulkBytes { .. }
    ) {
        return Ok(if input {
            quote!(Default::default())
        } else {
            quote!(::prebindgen_jni_runtime::jni::objects::JObject::null())
        });
    }
    if matches!(w, JniWire::KRowArray { .. }) {
        return Ok(if input {
            quote!(Default::default())
        } else {
            quote!(None)
        });
    }
    if !input && matches!(w, JniWire::RHandle { .. }) {
        return Ok(quote!(std::ptr::null_mut()));
    }
    if let Some(n) = niche {
        return Ok(n.integer_value());
    }
    Ok(match w {
        JniWire::RScalar {
            primitive: Primitive::F32 | Primitive::F64,
            ..
        } => quote!(0.0),
        JniWire::RScalar {
            primitive: Primitive::I128 | Primitive::U128,
            ..
        } if !input => quote!([0u8; 16]),
        JniWire::RScalar {
            primitive: Primitive::I128 | Primitive::U128,
            ..
        } => {
            quote!(Default::default())
        }
        _ => quote!(0),
    })
}
pub(crate) fn default_kt(w: &JniWire, niche: Option<&JniNiche>) -> String {
    if matches!(niche, Some(JniNiche::Null))
        && matches!(
            w,
            JniWire::KRowArray { .. }
                | JniWire::KString { .. }
                | JniWire::KByteArray { .. }
                | JniWire::KBulkBytes { .. }
        )
    {
        return "null".into();
    }
    if let Some(n) = niche {
        let v = match n {
            JniNiche::Null => 0,
            JniNiche::Integer(n) => *n,
        };
        return w.kotlin_integer(v);
    }
    w.kotlin_default().into()
}
// Replace generated identifiers only, not substrings of other generated names.
pub(crate) fn replace(s: &str, from: &str, to: &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    for c in s.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_alphanumeric() || c == '_' {
            word.push(c)
        } else {
            if word == from && !out.trim_end().ends_with('.') && !out.trim_end().ends_with('`') {
                out.push_str(to)
            } else {
                out.push_str(&word)
            }
            word.clear();
            out.push(c);
        }
    }
    out.pop();
    out
}
pub(crate) fn input_kotlin(
    nodes: &JniInputWireNode,
    o: &JniPresence,
    context: &KotlinContext<'_>,
    active: &str,
) -> Result<KotlinInput> {
    let root = &o.presence().to_string();
    let inner = kotlin::leaf_wires(nodes);
    let mut out = KotlinInput::default();
    // A single optional value is evaluated only in its present branch. Build
    // that converter as required, then expose T? and validate it once below.
    let mut c = kotlin::input_kotlin(nodes, context)?;
    let single = c.parameters.len() == 1 && !kotlin::has_optional(nodes);
    if !single {
        let present = format!("{root} == 1");
        let present = if active == "true" {
            present
        } else {
            format!("({active}) && ({present})")
        };
        c = kotlin::input_kotlin_when(nodes, context, &present)?;
    }
    c.prepare_arguments(kotlin::has_handles(nodes, false))?;
    // A single converted value is idiomatic T?. Multiple views retain an
    // explicit presence argument so Some with nullable components is distinct.
    let presence = if single {
        let (name, ty) = c.parameters[0].split_once(": ").unwrap();
        let name = name.to_string();
        let ty = ty.trim_end_matches('?');
        out.parameters.push(format!("{name}: {ty}?"));
        out.parameter_paths = c.parameter_paths.clone();
        for a in c
            .arguments
            .iter_mut()
            .chain(c.prepared_arguments.iter_mut())
            .chain(c.locks.iter_mut())
            .chain(c.consumed.iter_mut())
            .chain(c.lock_groups.iter_mut())
            .chain(
                c.handle_inputs
                    .iter_mut()
                    .flatten()
                    .flat_map(|h| std::iter::once(&mut h.value).chain(h.consumed.iter_mut())),
            )
            .chain(c.setup.iter_mut().map(|b| &mut b.expression))
        {
            *a = a
                .replace(&format!("{name}?.raw ?: 0L"), &format!("{name}.raw"))
                .replace(&format!("{name}?."), &format!("{name}."))
                .replace(&format!("{name}!!"), &name);
            *a = replace(a, &name, &format!("requireNotNull({name})"));
        }
        if active == "true" {
            format!("{name} != null")
        } else {
            format!("({active}) && ({name} != null)")
        }
    } else {
        out.parameters.push(format!("{}: Boolean", root));
        out.parameters.extend(c.parameters.clone());
        out.parameter_paths
            .push(prebindgen_declarations::ComponentPath(vec![
                prebindgen_declarations::ComponentSegment::Named("present".into()),
            ]));
        let mut payload_paths = c.parameter_paths.clone();
        if kotlin::has_optional(nodes) {
            for path in &mut payload_paths {
                path.prepend(prebindgen_declarations::ComponentSegment::Named(
                    "some".into(),
                ));
            }
        }
        out.parameter_paths.extend(payload_paths);
        root.to_string()
    };
    let tag = format!("(if ({presence}) 1 else 0)");
    for a in c
        .arguments
        .iter_mut()
        .chain(c.prepared_arguments.iter_mut())
        .chain(c.locks.iter_mut())
        .chain(c.consumed.iter_mut())
        .chain(c.lock_groups.iter_mut())
        .chain(
            c.handle_inputs
                .iter_mut()
                .flatten()
                .flat_map(|h| std::iter::once(&mut h.value).chain(h.consumed.iter_mut())),
        )
        .chain(c.setup.iter_mut().map(|b| &mut b.expression))
    {
        // Every payload expression below runs only in the present branch.
        *a = a.replace(&format!("{} == 1", root), "true");
        *a = replace(a, root, "1");
    }
    if matches!(o, JniPresence::Flag(_)) {
        out.arguments.push(tag.clone());
        out.prepared_arguments.push(tag);
    }
    for (j, a) in c.arguments.into_iter().enumerate() {
        let niche = o.niche().filter(|_| inner[j].name == *o.discriminator());
        let default = default_kt(&inner[j].kind, niche);
        let a = match niche {
            Some(JniNiche::Integer(_)) => format!("run {{ val value = {a}; require(value != {default}) {{ \"invalid option payload\" }}; value }}"),
            Some(JniNiche::Null) if matches!(inner[j].kind, JniWire::KRowArray { .. } | JniWire::KString { .. } | JniWire::KByteArray { .. } | JniWire::KBulkBytes { .. }) => {
                // An explicit presence parameter must not silently become None
                // when a nullable raw reference is passed for its discriminator.
                format!("requireNotNull({a}) {{ \"invalid option payload\" }}")
            }
            _ => a,
        };
        out.arguments
            .push(format!("if ({presence}) {a} else {default}"));
    }
    let offset = usize::from(matches!(o, JniPresence::Flag(_)));
    for (j, a) in c.prepared_arguments.into_iter().enumerate() {
        if !matches!(
            inner[j].kind,
            JniWire::RHandle { .. } | JniWire::KRowArray { .. } | JniWire::KBulkBytes { .. }
        ) {
            out.prepared_arguments
                .push(out.arguments[j + offset].clone());
            continue;
        }
        let a = if o
            .niche()
            .is_some_and(|_| inner[j].name == *o.discriminator())
            && matches!(
                inner[j].kind,
                JniWire::RHandle { .. } | JniWire::KRowArray { .. } | JniWire::KBulkBytes { .. }
            ) {
            format!("requireNotNull({a}) {{ \"invalid option payload\" }}")
        } else {
            a
        };
        out.prepared_arguments
            .push(format!("if ({presence}) {a} else null"));
    }
    out.setup.extend(c.setup.into_iter().map(|mut b| {
        b.expression = format!("if ({presence}) ({}) else ({})", b.expression, b.absent);
        b
    }));
    out.lock_groups.extend(
        c.lock_groups
            .into_iter()
            .map(|s| format!("if ({presence}) ({s}) else kotlin.collections.emptyList()")),
    );
    out.locks.extend(
        c.locks
            .into_iter()
            .map(|s| format!("if ({presence}) {s} else null")),
    );
    out.handle_inputs = c.handle_inputs.map(|sources| {
        sources
            .into_iter()
            .map(|mut source| {
                if let Some(index) = &mut source.argument {
                    *index += offset;
                }
                source.consumed = source
                    .consumed
                    .map(|s| format!("if ({presence}) {{ {s} }}"));
                source.value = if source.many {
                    format!(
                        "if ({presence}) ({}) else kotlin.collections.emptyList()",
                        source.value
                    )
                } else {
                    format!("if ({presence}) ({}) else null", source.value)
                };
                source
            })
            .collect()
    });
    out.consumed.extend(
        c.consumed
            .into_iter()
            .map(|s| format!("if ({presence}) {{ {s} }}")),
    );
    Ok(out)
}
fn output_payload(
    nodes: &JniOutputWireNode,
    o: &JniPresence,
    context: &KotlinContext<'_>,
    owners: Option<&str>,
) -> Result<(String, KotlinOutput)> {
    let wires = kotlin::leaf_wires(nodes);
    let flag = usize::from(matches!(o, JniPresence::Flag(_)));
    let p = if let Some(n) = o.niche() {
        let i = wires
            .iter()
            .position(|w| w.name == *o.discriminator())
            .ok_or("missing optional discriminator")?;
        let absent = default_kt(&wires[i].kind, Some(n));
        format!("{}[{i}] != {absent}", context.result)
    } else {
        format!("{}[0] == 1", context.result)
    };
    let local = format!("{}_payload", context.result);
    let ctx = KotlinContext {
        result: &local,
        ..*context
    };
    let mut c = kotlin::output_kotlin_scoped(nodes, &ctx, owners)?;
    kotlin::remap_output(&mut c, &local, context.result, flag, wires.len());
    // Discard after a failed transfer can run without materialization.
    if !c.cleanup.is_empty() {
        c.cleanup = format!("            if ({p}) {{\n{}            }}\n", c.cleanup);
    }
    Ok((p, c))
}

/// Only the outer successful return can skip a builder. A nested Option
/// still describes fields of its parent, including any presence argument
/// needed to distinguish None from Some(None).
pub(crate) fn return_kotlin(
    nodes: &JniOutputWireNode,
    presence: &JniPresence,
    context: &KotlinContext<'_>,
) -> Result<KotlinOutput> {
    let (present, mut payload) = output_payload(nodes, presence, context, None)?;
    if payload.delivered.len() > 1 {
        // This runs after any enclosing frame initializes its reader and
        // before any payload owner is materialized. Discard has its own guard.
        payload.nullable_builder = true;
        payload
            .materialize
            .insert_str(0, &format!("if (!({present})) return@run null\n"));
        Ok(payload)
    } else {
        Ok(nullable_fields(nodes, present, payload))
    }
}

pub(crate) fn output_kotlin(
    nodes: &JniOutputWireNode,
    o: &JniPresence,
    context: &KotlinContext<'_>,
    owners: Option<&str>,
) -> Result<KotlinOutput> {
    let (p, c) = output_payload(nodes, o, context, owners)?;
    Ok(nullable_fields(nodes, p, c))
}

fn nullable_fields(nodes: &JniOutputWireNode, p: String, mut c: KotlinOutput) -> KotlinOutput {
    let mut out = KotlinOutput {
        output_locals: c.output_locals,
        cleanup: c.cleanup,
        ..Default::default()
    };
    if c.delivered.is_empty() || kotlin::has_optional(nodes) {
        out.delivered.push(p.clone());
        out.result_types.push("Boolean".into());
        out.result_names.push(None);
    }
    out.materialize = format!("            if ({p}) {{\n{}            }}\n", c.materialize);
    c.result_names.resize(c.result_types.len(), None);
    out.result_names.extend(c.result_names);
    for (v, t) in c.delivered.into_iter().zip(c.result_types) {
        out.delivered.push(format!("if ({p}) {v} else null"));
        out.result_types
            .push(format!("{}?", t.trim_end_matches('?')));
    }
    out
}

/// A wire value excluded from the representation of a present value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JniNiche {
    /// Null reference or address (including integer-encoded handles).
    Null,
    /// An invalid integer representation, within the wire's integer range.
    Integer(i64),
}
impl JniNiche {
    /// Expression recognizing the present case without decoding the payload.
    pub(crate) fn present(&self, wire: &JniWire, value: TokenStream) -> TokenStream {
        match self {
            Self::Null
                if matches!(
                    wire,
                    JniWire::KRowArray { .. }
                        | JniWire::KString { .. }
                        | JniWire::KByteArray { .. }
                        | JniWire::KBulkBytes { .. }
                ) =>
            {
                quote!(!#value.is_null())
            }
            Self::Null => quote!((#value as usize) != 0),
            Self::Integer(n) => {
                let n = syn::parse_str::<syn::Expr>(&n.to_string()).unwrap();
                quote!(#value != #n)
            }
        }
    }
    /// Absence expression for a numeric wire. Pointer codecs supply a null pointer.
    pub(crate) fn integer_value(&self) -> TokenStream {
        match self {
            Self::Null => quote!(0),
            Self::Integer(n) => syn::parse_str::<TokenStream>(&n.to_string()).unwrap(),
        }
    }
}

pub(crate) fn remaining(wire: &JniWire, niche: &JniNiche) -> Option<JniNiche> {
    wire.validate_niche(niche).ok()?;
    let JniNiche::Integer(n) = niche else {
        return None;
    };
    if let JniWire::REnumTag { enum_type, .. } = wire {
        return i32::try_from(*n)
            .ok()?
            .checked_sub(1)
            .and_then(|n| enum_type.mapping.unused_at_or_below(n))
            .map(|n| JniNiche::Integer(n.into()));
    }
    let next = JniNiche::Integer(n.checked_sub(1)?);
    // Stop at the carrier boundary or the next valid payload value. Do not
    // advertise a reserved range's neighbour merely because it fits an integer.
    wire.validate_niche(&next).ok().map(|()| next)
}

#[cfg(test)]
mod replacement_tests {
    #[test]
    fn optional_replacement_keeps_member_and_property_identifiers() {
        assert_eq!(
            super::replace(
                "pkg.InputValidation.value { value } + row.`value` + value.raw",
                "value",
                "checked"
            ),
            "pkg.InputValidation.value { checked } + row.`value` + checked.raw"
        );
    }
}
