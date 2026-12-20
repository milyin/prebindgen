//! Kotlin-only overloads of the prepared selector surface.
use super::*;
use prebindgen_conversions::WireNode;
use prebindgen_declarations::ComponentSegment;

struct Alternative {
    index: usize,
    positions: Vec<usize>,
    input: KotlinInput,
}

struct Selector {
    optional: bool,
    arms: Vec<Alternative>,
}

/// Render from the same prepared arm trees as the selector wrapper. In
/// particular, a borrowed handle exposes its public class, not its wire Long.
fn selector(
    node: &JniInputWireNode,
    input: &KotlinInput,
    context: &KotlinContext<'_>,
    site: &str,
    requested: bool,
) -> Result<Option<Selector>> {
    let mut node = node;
    let mut scoped = KotlinContext { ..*context };
    let mut optional = false;
    // A bulk carrier preserves the same public parameters while packing the
    // native wires. An Option adds a presence argument outside its selector.
    loop {
        match node {
            WireNode::Container {
                meta: JniInputWireContainer::BulkFrame,
                child,
                ..
            } => {
                scoped.bulk = true;
                node = child;
            }
            WireNode::Chain {
                meta: JniInputWireChain::ROption { .. },
                child,
                ..
            } if !optional => {
                optional = true;
                node = child;
            }
            _ => break,
        }
    }
    let WireNode::Branch { meta, children, .. } = node else {
        return Ok(None);
    };
    let check_declaration = match meta {
        JniInputWireBranch::RExpansionChoices {
            skip_split_check: false,
        } => true,
        JniInputWireBranch::RExpansionChoices { .. } | JniInputWireBranch::RChoices
            if requested =>
        {
            false
        }
        _ => return Ok(None),
    };
    if children.len() < 2 {
        return Ok(None);
    }
    let candidates = children
        .iter()
        .map(|child| kotlin::input_kotlin(child, &scoped))
        .collect::<Result<Vec<_>>>()?;
    // Declaration validation covers every arm in its original form. Option
    // only limits which arms can be emitted as nullable Kotlin overloads.
    if check_declaration {
        check_arm_signatures(
            candidates.iter().enumerate(),
            site,
            "; use .no_split() to keep the explicit selector",
        )?;
    }
    if !requested {
        return Ok(None);
    }
    if input
        .parameter_paths
        .get(usize::from(optional))
        .is_none_or(|path| path.0.as_slice() != [ComponentSegment::Selector])
    {
        return Err(format!(
            "{site}: cannot locate the explicit selector argument"
        ));
    }
    let mut arms = Vec::new();
    for (index, mut arm) in candidates.into_iter().enumerate() {
        let positions = input
            .parameter_paths
            .iter()
            .enumerate()
            .filter_map(|(pos, path)| {
                (path.0.first() == Some(&ComponentSegment::Alternative(index))).then_some(pos)
            })
            .collect::<Vec<_>>();
        if positions.len() != arm.parameters.len() {
            return Err(format!(
                "{site}: cannot match alternative {index} to its selector arguments"
            ));
        }
        if optional && positions.len() != 1 {
            continue;
        }
        if arm
            .parameter_paths
            .iter()
            .any(|path| path.0.contains(&ComponentSegment::Selector))
        {
            return Err(format!(
                "{site}: alternative {index} exposes a nested selector"
            ));
        }
        if optional {
            let ty = parameter_type(&arm.parameters[0]);
            if ty.ends_with('?') {
                return Err(format!(
                    "{site}: alternative {index} already accepts null as a payload"
                ));
            }
            arm.parameters[0].push('?');
        }
        arms.push(Alternative {
            index,
            positions,
            input: arm,
        });
    }
    if optional || !check_declaration {
        check_arm_signatures(arms.iter().map(|arm| (arm.index, &arm.input)), site, "")?;
    }
    Ok(Some(Selector { optional, arms }))
}

fn check_arm_signatures<'a>(
    arms: impl Iterator<Item = (usize, &'a KotlinInput)>,
    site: &str,
    hint: &str,
) -> Result<()> {
    let mut signatures = BTreeMap::new();
    for (index, arm) in arms {
        let signature = signature(&arm.parameters, "");
        if let Some(previous) = signatures.insert(signature.clone(), index) {
            return Err(format!("{site}: alternatives {previous} and {index} have the same erased JVM signature ({}){hint}", signature.erased));
        }
    }
    Ok(())
}

pub(crate) struct Overload {
    pub(crate) params: Vec<String>,
    pub(crate) arguments: String,
    pub(crate) receiver: Option<usize>,
}

pub(crate) struct Inputs<'a> {
    lengths: Vec<usize>,
    selectors: Vec<Option<Selector>>,
    source_names: &'a [String],
    roots: BTreeSet<String>,
    site: String,
}

impl<'a> Inputs<'a> {
    pub(crate) fn new<I: KotlinInputConversion>(
        function: &JniFunction,
        inputs: &[&I],
        explicit: &[KotlinInput],
        source_names: &'a [String],
        roots: &BTreeSet<String>,
        context: &KotlinContext<'_>,
        receiver: Option<usize>,
    ) -> Result<Self> {
        let scope = function.placement.class().map_or_else(
            || function.package.clone(),
            |class| format!("{}.{class}", function.package),
        );
        let site = format!("Kotlin function `{scope}.{}`", function.name);
        let mut requested = BTreeSet::new();
        for name in &function.split_parameters {
            let index = source_names
                .iter()
                .position(|p| p.trim_start_matches("r#") == name.trim_start_matches("r#"))
                .ok_or_else(|| {
                    format!("{site}: .split_on_param() names unknown Rust parameter `{name}`")
                })?;
            if !requested.insert(index) {
                return Err(format!("{site}: duplicate .split_on_param() for `{name}`"));
            }
            if receiver == Some(index) {
                return Err(format!("{site}: cannot split the receiver `{name}`"));
            }
        }
        let selectors = inputs.iter().zip(explicit).zip(source_names).enumerate()
            .map(|(index, ((converter, input), name))| {
                let split = requested.contains(&index);
                let parameter = format!("{site} parameter `{name}`");
                let selector = selector(converter.input_node(), input, context, &parameter, split)?;
                if split {
                    match selector {
                        Some(selector) if !selector.arms.is_empty() => Ok(Some(selector)),
                        _ => Err(format!("{parameter}: .split_on_param() requires an exposed multi-alternative selector with a supported typed arm")),
                    }
                } else {
                    Ok(None)
                }
            })
            .collect::<Result<Vec<_>>>()?;
        let mut roots = roots.clone();
        // Use named delegation to select the existing wrapper even when another
        // typed overload takes the same number of arguments.
        roots.extend(
            explicit
                .iter()
                .flat_map(|input| &input.parameters)
                .map(|param| parameter_name(param).trim_matches('`').to_owned()),
        );
        Ok(Self {
            lengths: explicit
                .iter()
                .map(|input| input.parameters.len())
                .collect(),
            selectors,
            source_names,
            roots,
            site,
        })
    }

    pub(crate) fn render(
        &self,
        explicit_params: &[String],
        receiver: Option<usize>,
        generic: &str,
    ) -> Result<Vec<Overload>> {
        if self.selectors.iter().all(Option::is_none) {
            return Ok(Vec::new());
        }
        let suffix_start = self.lengths.iter().sum();
        let tail = &explicit_params[suffix_start..];
        let mut products = vec![Vec::new()];
        for selector in &self.selectors {
            let Some(selector) = selector else { continue };
            products = products
                .into_iter()
                .flat_map(|product| {
                    selector.arms.iter().map(move |arm| {
                        let mut product = product.clone();
                        product.push(arm);
                        product
                    })
                })
                .collect();
        }
        let public_signature = |params: &[String], receiver: Option<usize>| {
            signature(
                &params
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| receiver != Some(*i))
                    .map(|(_, param)| param.clone())
                    .collect::<Vec<_>>(),
                generic,
            )
        };
        let mut signatures = BTreeMap::from([(
            public_signature(explicit_params, receiver),
            "explicit selector".to_owned(),
        )]);
        let mut overloads = Vec::new();
        for product in products {
            let mut arms = product.into_iter();
            let selected = self
                .selectors
                .iter()
                .map(|s| s.as_ref().map(|_| arms.next().unwrap()))
                .collect::<Vec<_>>();
            let mut named = selected
                .iter()
                .map(|arm| {
                    let Some(arm) = arm else {
                        return KotlinInput::default();
                    };
                    KotlinInput {
                        parameters: arm.input.parameters.clone(),
                        parameter_paths: arm.input.parameter_paths.clone(),
                        ..Default::default()
                    }
                })
                .collect::<Vec<_>>();
            parameter_names::apply(self.source_names, &mut named, &self.roots)?;

            let mut params = Vec::new();
            let mut arguments = Vec::new();
            let mut public_receiver = None;
            let mut offset = 0;
            let mut label = Vec::new();
            for (i, ((&length, selected), named)) in
                self.lengths.iter().zip(selected).zip(named).enumerate()
            {
                let raw = &explicit_params[offset..offset + length];
                let Some(arm) = selected else {
                    for (j, param) in raw.iter().enumerate() {
                        if receiver == Some(offset + j) {
                            public_receiver = Some(params.len());
                        } else {
                            let name = parameter_name(param);
                            arguments.push(format!("{name} = {name}"));
                        }
                        params.push(param.clone());
                    }
                    offset += raw.len();
                    continue;
                };
                let selector = self.selectors[i].as_ref().unwrap();
                label.push(format!("{}={}", self.source_names[i], arm.index));
                let mut values = named.parameters.iter().map(|param| parameter_name(param));
                let present = selector
                    .optional
                    .then(|| format!("{} != null", parameter_name(&named.parameters[0])));
                for (j, param) in raw.iter().enumerate() {
                    let value = if j == 0 && selector.optional {
                        present.clone().unwrap()
                    } else if j == usize::from(selector.optional) {
                        arm.index.to_string()
                    } else if arm.positions.contains(&j) {
                        let value = values.next().unwrap();
                        if selector.optional && !parameter_type(param).ends_with('?') {
                            format!("{value} ?: {}", inactive(param)?)
                        } else {
                            value.to_owned()
                        }
                    } else {
                        inactive(param)?.to_owned()
                    };
                    arguments.push(format!("{} = {value}", parameter_name(param)));
                }
                params.extend(named.parameters);
                offset += raw.len();
            }
            params.extend_from_slice(tail);
            arguments.extend(tail.iter().map(|param| {
                let name = parameter_name(param);
                format!("{name} = {name}")
            }));
            let signature = public_signature(&params, public_receiver);
            let label = label.join(", ");
            if let Some(previous) = signatures.insert(signature.clone(), label.clone()) {
                return Err(format!("{}: selector overloads [{previous}] and [{label}] have the same erased JVM signature ({})", self.site, signature.erased));
            }
            overloads.push(Overload {
                params,
                arguments: arguments.join(", "),
                receiver: public_receiver,
            });
        }
        Ok(overloads)
    }
}

fn parameter_name(parameter: &str) -> &str {
    parameter
        .split_once(": ")
        .expect("rendered Kotlin parameter")
        .0
}

pub(crate) fn parameter_type(parameter: &str) -> &str {
    let ty = parameter
        .split_once(": ")
        .expect("rendered Kotlin parameter")
        .1;
    ty.split_once(" = ").map_or(ty, |(ty, _)| ty)
}

fn inactive(parameter: &str) -> Result<&'static str> {
    let ty = parameter_type(parameter);
    Ok(match ty {
        ty if ty.ends_with('?') => "null",
        "Boolean" => "false",
        "Byte" => "0.toByte()",
        "Short" => "0.toShort()",
        "Int" => "0",
        "Long" => "0L",
        "UByte" => "0u.toUByte()",
        "UShort" => "0u.toUShort()",
        "UInt" => "0u",
        "ULong" => "0uL",
        "Float" => "0f",
        "Double" => "0.0",
        ty => {
            return Err(format!(
                "cannot synthesize an inactive selector argument of Kotlin type `{ty}`"
            ))
        }
    })
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct JvmSignature {
    erased: String,
    // Kotlin's JVM name mangling encodes top-level value classes and their
    // nullability at each parameter position. Ordinary parameters contribute
    // the same placeholder, including containers of unsigned elements.
    unsigned_parameters: Vec<(usize, &'static str, bool)>,
}

fn signature(params: &[String], generic: &str) -> JvmSignature {
    let types = params.iter().map(|param| parameter_type(param).trim());
    let unsigned_parameters = types
        .clone()
        .enumerate()
        .filter_map(|(index, ty)| {
            let nullable = ty.ends_with('?');
            let ty = ty.strip_suffix('?').unwrap_or(ty);
            unsigned_value_class(ty).map(|(name, _)| (index, name, nullable))
        })
        .collect();
    let erased = types
        .map(|ty| erase(ty, generic, false))
        .collect::<Vec<_>>()
        .join(", ");
    JvmSignature {
        erased,
        unsigned_parameters,
    }
}

fn unsigned_value_class(ty: &str) -> Option<(&'static str, &'static str)> {
    Some(match ty.strip_prefix("kotlin.").unwrap_or(ty) {
        "UByte" => ("kotlin.UByte", "Byte"),
        "UShort" => ("kotlin.UShort", "Short"),
        "UInt" => ("kotlin.UInt", "Int"),
        "ULong" => ("kotlin.ULong", "Long"),
        "UByteArray" => ("kotlin.UByteArray", "ByteArray"),
        "UShortArray" => ("kotlin.UShortArray", "ShortArray"),
        "UIntArray" => ("kotlin.UIntArray", "IntArray"),
        "ULongArray" => ("kotlin.ULongArray", "LongArray"),
        _ => return None,
    })
}

// Erase the rendered public types, using the wire type only for native entry
// points. For example, List<Handle> and List<String> both erase to List.
fn erase(ty: &str, generic: &str, boxed: bool) -> String {
    let ty = ty.trim();
    let nullable = ty.ends_with('?');
    let ty = ty.trim_end_matches('?');
    let fun = ty
        .strip_prefix('(')
        .and_then(|args| args.rsplit_once(") -> "));
    if let Some((args, _)) = fun {
        // Separate the parameter list from its result, which can itself be
        // a function. Ignore commas in nested function and generic types.
        let mut depth = 0;
        let mut arity = usize::from(!args.is_empty());
        let mut previous = ' ';
        for c in args.chars() {
            match c {
                '(' | '<' => depth += 1,
                ')' if depth == 0 => break,
                ')' => depth -= 1,
                '>' if previous != '-' && depth > 0 => depth -= 1,
                ',' if depth == 0 => arity += 1,
                _ => {}
            }
            previous = c;
        }
        return if arity <= 22 {
            format!("kotlin.jvm.functions.Function{arity}")
        } else {
            "kotlin.jvm.functions.FunctionN".into()
        };
    }
    if generic
        .trim()
        .trim_start_matches('<')
        .trim_end_matches('>')
        .split(", ")
        .any(|g| g == ty)
    {
        return "java.lang.Object".into();
    }
    let (base, args) = ty.split_once('<').map_or((ty, ""), |(base, args)| {
        (base, args.strip_suffix('>').unwrap_or(args))
    });
    let base = base
        .strip_prefix("kotlin.collections.")
        .or_else(|| base.strip_prefix("kotlin."))
        .unwrap_or(base);
    if let Some((class, carrier)) = unsigned_value_class(ty) {
        // An unsigned array can use a null array reference for absence.
        let boxed = boxed || (nullable && !carrier.ends_with("Array"));
        return if boxed { class } else { carrier }.into();
    }
    let boxed = boxed || nullable;
    match base {
        "Boolean" if boxed => "java.lang.Boolean".into(),
        "Byte" if boxed => "java.lang.Byte".into(),
        "Short" if boxed => "java.lang.Short".into(),
        "Int" if boxed => "java.lang.Integer".into(),
        "Long" if boxed => "java.lang.Long".into(),
        "Float" if boxed => "java.lang.Float".into(),
        "Double" if boxed => "java.lang.Double".into(),
        "Char" if boxed => "java.lang.Character".into(),
        "String" => "java.lang.String".into(),
        "Any" | "*" => "java.lang.Object".into(),
        "List" | "MutableList" => "java.util.List".into(),
        "Set" | "MutableSet" => "java.util.Set".into(),
        "Map" | "MutableMap" => "java.util.Map".into(),
        "Collection" | "MutableCollection" => "java.util.Collection".into(),
        "Array" if args.starts_with("in ") => "java.lang.Object[]".into(),
        "Array" => format!(
            "{}[]",
            erase(args.strip_prefix("out ").unwrap_or(args), generic, true)
        ),
        _ => base.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsigned_jvm_signatures_keep_carriers_and_mangling_separate() {
        let single = |ty| signature(&[format!("value: {ty}")], "");
        for (signed, unsigned) in [
            ("Byte", "UByte"),
            ("Short", "UShort"),
            ("Int", "UInt"),
            ("Long", "ULong"),
            ("LongArray", "ULongArray"),
            ("LongArray?", "ULongArray?"),
        ] {
            let signed = single(signed);
            let unsigned = single(unsigned);
            assert_eq!(signed.erased, unsigned.erased);
            assert!(signed != unsigned);
        }
        assert_eq!(single("ULong?").erased, "kotlin.ULong");
        let wrapped = single("Array<ULong>");
        assert_eq!(wrapped.erased, "kotlin.ULong[]");
        assert!(wrapped.unsigned_parameters.is_empty());
    }
}
