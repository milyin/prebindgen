//! Kotlin class placement for ordinary JNI function bindings.
use super::*;

pub(crate) const WRAPPER_SUPPRESS: &str =
    "@file:Suppress(\"UNUSED_VARIABLE\", \"UNCHECKED_CAST\", \"UNNECESSARY_NOT_NULL_ASSERTION\")\n";

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Method,
    Companion,
}

pub(crate) fn class_types<I, O>(
    flat: &JniBindings<I, O>,
) -> BTreeMap<(&str, &str), (&syn::Type, &Class)> {
    flat.types
        .values()
        .filter_map(|ty| {
            let class = ty.metadata.class.as_ref()?;
            matches!(
                class.representation,
                ClassRepresentation::Handle { .. }
                    | ClassRepresentation::ConfiguredData
                    | ClassRepresentation::Data { .. }
            )
            .then_some((
                (class.pkg.as_str(), class.name.as_str()),
                (&ty.ty, class.as_ref()),
            ))
        })
        .collect()
}

pub(crate) fn receiver<'a>(
    class: &syn::Type,
    parameters: impl Iterator<Item = &'a syn::Type>,
    name: &str,
) -> Result<usize> {
    let mut parameters = parameters;
    parameters
        .position(|ty| {
            let ty = match ty {
                syn::Type::Reference(reference) => &reference.elem,
                _ => ty,
            };
            prebindgen_flat::same_type(ty, class)
        })
        .ok_or_else(|| {
            format!(
                "method `{name}` needs a receiver of type `{}`",
                type_key(class)
            )
        })
}

// A Kotlin record has no native allocation to borrow. Reuse the existing
// temporary input recipe only for shared record receivers with default inputs.
pub(crate) fn shared_record_receiver(
    flat: &JniBindings,
    source: &str,
    binding: &JniFunction,
) -> Result<Option<usize>> {
    let JniPlacement::Method(class) = &binding.placement else {
        return Ok(None);
    };
    let record = flat.types.values().find(|ty| {
        ty.metadata.class.as_ref().is_some_and(|c| {
            c.pkg == binding.package
                && c.name == *class
                && matches!(c.representation, ClassRepresentation::Data { .. })
        })
    });
    let Some(record) = record else {
        return Ok(None);
    };
    let params = &flat.function(source)?.params;
    let index = receiver(&record.ty, params.iter().map(|p| &p.ty.ty), &binding.name)?;
    Ok(
        matches!(&params[index].ty.ty, syn::Type::Reference(r) if r.mutability.is_none())
            .then_some(index),
    )
}

#[derive(Default)]
pub(crate) struct KotlinMembers {
    pub(crate) contract: String,
    methods: String,
    companion: String,
    wrappers: String,
}

fn indent_lines(out: &mut String, indent: &str, text: &str) {
    for line in text.lines() {
        out.push_str(indent);
        out.push_str(line);
        out.push('\n');
    }
}

impl KotlinMembers {
    pub(crate) fn push(
        &mut self,
        class: &Class,
        function: KotlinFunction<'_>,
        wrapper_name: &str,
        receiver: Option<usize>,
        overloads: &[overloads::Overload],
    ) -> Result<()> {
        let KotlinFunction {
            throws,
            generic,
            name,
            params,
            ret,
            body,
        } = function;
        let arguments = params
            .iter()
            .enumerate()
            .map(|(index, param)| {
                if receiver == Some(index) {
                    "this"
                } else {
                    param
                        .split_once(": ")
                        .expect("generated Kotlin parameter")
                        .0
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        // File scope keeps both default expressions and conversion code outside
        // the implicit receiver scope, where a property can shadow a package.
        let mut wrapper_params = Vec::new();
        let mut public_params = Vec::new();
        for (index, param) in params.iter().enumerate() {
            let (declaration, default) = param
                .split_once(" = ")
                .map_or((param.as_str(), None), |(declaration, default)| {
                    (declaration, Some(default))
                });
            wrapper_params.push(declaration);
            if receiver == Some(index) {
                continue;
            }
            public_params.push(if let Some(default) = default {
                let (_, ty) = declaration
                    .split_once(": ")
                    .expect("generated Kotlin parameter");
                let default_name = format!("{wrapper_name}_default_{index}");
                self.wrappers.push_str(&format!(
                    "\nprivate fun {generic}{default_name}(): {ty} = {default}\n"
                ));
                format!("{declaration} = {default_name}()")
            } else {
                declaration.to_owned()
            });
        }
        let name = kotlin_identifier(name);
        let (scope, indent, interface) = if receiver.is_some() {
            (
                &mut self.methods,
                "    ",
                class.interfaces.generated.as_deref(),
            )
        } else {
            (&mut self.companion, "        ", None)
        };
        // One signature for both sides, after receiver removal, overload selection
        // and return conversion. Kotlin overrides inherit defaults from the interface.
        let mut push_member = |mut params: Vec<String>, call: String| -> Result<()> {
            let signature = |params: &[String], modifier: &str| {
                format!(
                    "{throws}public {modifier}fun {generic}{name}({}): {ret}",
                    params.join(", ")
                )
            };
            let modifier = if let Some(api) = interface {
                interfaces::validate_method(api, &name, &params)?;
                indent_lines(&mut self.contract, "    ", &signature(&params, ""));
                for param in &mut params {
                    if let Some(at) = param.find(" = ") {
                        param.truncate(at);
                    }
                }
                "override "
            } else {
                ""
            };
            scope.push('\n');
            indent_lines(
                scope,
                indent,
                &format!("{} = {call}", signature(&params, modifier)),
            );
            Ok(())
        };
        push_member(public_params, format!("{wrapper_name}({arguments})"))?;
        for overload in overloads {
            let params = overload
                .params
                .iter()
                .enumerate()
                .filter_map(|(index, param)| {
                    if overload.receiver == Some(index) {
                        return None;
                    }
                    Some(match param.split_once(" = ") {
                        Some((declaration, _)) => {
                            // Defaults are the identical suffix of the selector wrapper.
                            let index = wrapper_params.len() + index - overload.params.len();
                            format!("{declaration} = {wrapper_name}_default_{index}()")
                        }
                        None => param.clone(),
                    })
                })
                .collect();
            push_member(params, format!("this.{name}({})", overload.arguments))?;
        }
        let wrapper_params = wrapper_params.join(", ");
        self.wrappers.push_str(&format!(
            "\nprivate fun {generic}{wrapper_name}({wrapper_params}): {ret} = run {{\n    {body}\n}}\n"
        ));
        Ok(())
    }

    pub(crate) fn body(&self) -> String {
        let mut body = self.methods.clone();
        if !self.companion.is_empty() {
            body.push_str(&format!(
                "\n    public companion object {{\n{}    }}\n",
                self.companion.trim_start_matches('\n')
            ));
        }
        body
    }

    pub(crate) fn write_class(
        &self,
        files: &mut BTreeMap<String, String>,
        class: &Class,
        file: String,
    ) -> Result<()> {
        let file = if self.wrappers.is_empty() {
            file
        } else {
            format!("{WRAPPER_SUPPRESS}{file}{}", self.wrappers)
        };
        let path = format!("{}/{}.kt", class.pkg.replace('.', "/"), class.name);
        if files.insert(path.clone(), file).is_some() {
            return Err(format!("Kotlin class file collision at `{path}`"));
        }
        Ok(())
    }
}

pub(crate) struct KotlinFunction<'a> {
    pub(crate) throws: &'a str,
    pub(crate) generic: &'a str,
    pub(crate) name: &'a str,
    pub(crate) params: &'a [String],
    pub(crate) ret: &'a str,
    pub(crate) body: &'a str,
}
