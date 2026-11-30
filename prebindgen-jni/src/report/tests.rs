use super::*;

const SOURCE: &str = "
    pub type Session = i64;
    pub fn session_open(id: i64) -> Session { id }
    pub fn session_read(session: &Session) -> Result<i64, String> { Ok(*session) }
    pub fn session_close(session: Session) {}
    pub fn encoding_const_zenoh_string() -> &'static str { \"zenoh/string\" }
    pub fn string_to_number(text: String) -> i64 { 0 }
    pub fn read(value: i64) -> Option<i64> { Some(value) }
    pub fn read_encoding_id() -> u16 { 42 }
";

fn items(source: &str) -> impl Iterator<Item = (syn::Item, prebindgen::SourceLocation)> {
    syn::parse_file(source)
        .unwrap()
        .items
        .into_iter()
        .map(|item| (item, Default::default()))
}

fn builder(source: &str) -> JniGenBuilder {
    JniGen::builder()
        .items(items(source))
        .set_package_prefix("test")
        .expand(
            expand_param!(i64)
                .variant(fun!(string_to_number))
                .variant_self(),
        )
        .package(
            DeclJniPackage::new("io")
                .class(
                    ptr_class!(Session)
                        .constructor(fun!(session_open).name("open"))
                        .method(fun!(session_read).name("read")),
                )
                .fun(fun!(read).name("readOptional"))
                .constant(DeclJniConstant::new("ENCODING_ZENOH_STRING").expr(
                    syn::parse_quote!(String),
                    syn::parse_quote!(encoding_const_zenoh_string().to_owned()),
                ))
                .constant(DeclJniConstant::new("ENCODING_ID").fun(fun!(read_encoding_id))),
        )
}

fn exclusions(name: &str) -> bool {
    matches!(name, "session_close" | "read") || name.starts_with("encoding_const_")
}

#[test]
fn resolved_report_preserves_artifacts_and_accounts_for_every_capture() {
    let (actual, report) = builder(SOURCE).build_with_report(exclusions).unwrap();
    let expected = builder(SOURCE).build().unwrap();
    assert_eq!(actual.rust, expected.rust);
    assert_eq!(actual.kotlin, expected.kotlin);
    assert!(report.unbound_functions().is_empty());

    let markdown = report.markdown();
    for expected in [
        "companion `test.io.Session`",
        "method `test.io.Session`",
        "public fun read(onBindingError:",
        "public fun readOptional(",
        "public val ENCODING_ZENOH_STRING: String",
        "encoding_const_zenoh_string () . to_owned ()",
        "handle `test.io.Session`",
        "handle crate :: Session (Shared)",
        "Int selector",
        "alternatives (tag order)(constructor string_to_number(Value), Value)",
        "Option (",
        "Source error (`onError`)",
        "Binding failure (`onBindingError`)",
        "Binding failure (property initializer)",
        "| `session_close` | Intentionally excluded |",
        "| `encoding_const_zenoh_string` | Intentionally excluded |",
        "| `read` | Bound |",
        "| `read_encoding_id` | Bound |",
        "| `string_to_number` | Selected helper |",
    ] {
        assert!(
            markdown.contains(expected),
            "missing {expected}:\n{markdown}"
        );
    }
    // The member signature omits the implicit receiver.
    let method = markdown
        .lines()
        .find(|line| line.starts_with("- method "))
        .unwrap();
    assert!(!method.contains("session:"));
    assert!(actual.kotlin["test/io/Session.kt"].contains(
        method
            .split("`` ")
            .nth(1)
            .unwrap()
            .split(" ``")
            .next()
            .unwrap()
    ));

    let injected = format!("{SOURCE}\npub fn unrelated_new_capture<T>(value: T) -> T {{ value }}");
    let (with_injection, report) = builder(&injected).build_with_report(exclusions).unwrap();
    assert_eq!(report.unbound_functions(), &["unrelated_new_capture"]);
    assert!(report
        .markdown()
        .contains("| `unrelated_new_capture` | Unbound |"));
    assert_eq!(actual.rust, with_injection.rust);
    assert_eq!(actual.kotlin, with_injection.kotlin);

    let other = builder(&injected).build_with_report(exclusions).unwrap();
    assert_eq!(report.markdown(), other.1.markdown());
}

#[test]
fn supplied_flat_model_still_reports_unbound_functions() {
    let flat = JniBindings::parse(items("pub fn unused() {}")).unwrap();
    let (_, report) = JniGen::builder()
        .flat(flat)
        .set_package_prefix("test")
        .build_with_report(|_| false)
        .unwrap();
    assert_eq!(report.unbound_functions(), &["unused"]);
}

#[test]
fn same_shape_helper_swaps_are_visible_on_the_affected_bindings() {
    let source = "
        pub fn first(value: i64) -> i64 { value }
        pub fn second(value: i64) -> i64 { value }
        pub fn from_text_a(value: String) -> i64 { 1 }
        pub fn from_text_b(value: String) -> i64 { 2 }
        pub fn project_a(value: &i64) -> String { value.to_string() }
        pub fn project_b(value: &i64) -> String { (-value).to_string() }
    ";
    let builder = |swap_inputs, swap_outputs| {
        let mut constructors = [fun!(from_text_a), fun!(from_text_b)];
        let mut projections = [fun!(project_a), fun!(project_b)];
        if swap_inputs {
            constructors.swap(0, 1);
        }
        if swap_outputs {
            projections.swap(0, 1);
        }
        let mut package = package!();
        for ((binding, constructor), projection) in [fun!(first), fun!(second)]
            .into_iter()
            .zip(constructors)
            .zip(projections)
        {
            package = package.fun(
                binding
                    .expand_param("value", expand_param!(i64).variant(constructor))
                    .expand_return(expand_return!(i64).field(projection.name("text"))),
            );
        }
        JniGen::builder()
            .items(items(source))
            .set_package_prefix("test")
            .package(package)
    };
    let generate = |swap_inputs, swap_outputs| {
        let ordinary = builder(swap_inputs, swap_outputs).build().unwrap();
        let (reported, report) = builder(swap_inputs, swap_outputs)
            .build_with_report(|_| false)
            .unwrap();
        assert_eq!(ordinary.rust, reported.rust);
        assert_eq!(ordinary.kotlin, reported.kotlin);
        (reported, report)
    };
    let (original, report) = generate(false, false);
    for (swap_inputs, swap_outputs) in [(true, false), (false, true)] {
        let (changed, changed_report) = generate(swap_inputs, swap_outputs);
        assert_ne!(original.rust, changed.rust);
        assert_eq!(original.kotlin, changed.kotlin);
        assert_ne!(report.markdown(), changed_report.markdown());

        for (section, constructor, projection) in [
            (
                "first",
                if swap_inputs {
                    "from_text_b"
                } else {
                    "from_text_a"
                },
                if swap_outputs {
                    "project_b"
                } else {
                    "project_a"
                },
            ),
            (
                "second",
                if swap_inputs {
                    "from_text_a"
                } else {
                    "from_text_b"
                },
                if swap_outputs {
                    "project_a"
                } else {
                    "project_b"
                },
            ),
        ] {
            let entry = changed_report
                .markdown()
                .split_once(&format!("fun {section}("))
                .unwrap()
                .1
                .split("\n- ")
                .next()
                .unwrap();
            assert!(
                entry.contains(&format!("constructor {constructor}(")),
                "{entry}"
            );
            assert!(entry.contains(&format!("getter {projection}(")), "{entry}");
        }
    }
}

#[test]
fn report_resolves_explicit_local_helpers_without_claiming_same_named_captures() {
    let source = "
        pub struct Value { pub payload: i64 }
        pub fn echo(value: Value) -> Value { value }
        pub fn read(unrelated: bool) -> bool { unrelated }
    ";
    let builder = || {
        let conversion = || {
            convert!(Value)
                .input(fun!(crate::helpers::make).sig(sig!((n: i64) -> Value)))
                .output(
                    fun!(crate::helpers::read).sig(sig!((value: &Value) -> Result<i64, String>)),
                )
        };
        JniGen::builder()
            .items(items(source))
            .set_package_prefix("test")
            .package(
                package!().fun(
                    fun!(echo)
                        .expand_param("value", conversion())
                        .expand_return(conversion()),
                ),
            )
    };
    let ordinary = builder().build().unwrap();
    let (generated, report) = builder().build_with_report(|_| false).unwrap();
    assert_eq!(ordinary.rust, generated.rust);
    assert_eq!(ordinary.kotlin, generated.kotlin);
    let markdown = report.markdown();
    assert!(
        markdown.contains("conversion `crate :: helpers :: make(i64) -> crate :: Value"),
        "{markdown}"
    );
    assert!(
        markdown.contains("Output conversion: `crate :: helpers :: read(& crate :: Value) ->"),
        "{markdown}"
    );
    assert_eq!(report.unbound_functions(), &["read"]);
}

#[test]
fn unused_constructor_declaration_does_not_hide_unbound_capture() {
    let source = "
        pub type Item = i64;
        pub type Part = i32;
        pub fn unused_make(value: Part) -> Item { 0 }
        pub fn make_part(value: String) -> Part { 0 }
        pub fn ping() -> i64 { 1 }
        pub fn consume(item: Item) -> i64 { item }
    ";
    let builder = |used| {
        let mut package = package!().fun(fun!(ping));
        if used {
            package = package.fun(fun!(consume));
        }
        JniGen::builder()
            .items(items(source))
            .set_package_prefix("test")
            .expand(expand_param!(Item).variant(fun!(unused_make)))
            .expand(expand_param!(Part).variant(fun!(make_part)))
            .package(package)
    };
    for used in [false, true] {
        let ordinary = builder(used).build().unwrap();
        let (reported, report) = builder(used).build_with_report(|_| false).unwrap();
        assert_eq!(ordinary.rust, reported.rust);
        assert_eq!(ordinary.kotlin, reported.kotlin);
        let status = if used { "Selected helper" } else { "Unbound" };
        for helper in ["unused_make", "make_part"] {
            assert!(report
                .markdown()
                .contains(&format!("| `{helper}` | {status} |")));
        }
        if used {
            assert!(report.unbound_functions().is_empty());
        } else {
            assert_eq!(
                report.unbound_functions(),
                &["consume", "make_part", "unused_make"]
            );
        }
    }

    let (_, report) = builder(true)
        .build_with_report(|name| matches!(name, "consume" | "make_part"))
        .unwrap();
    assert!(report.markdown().contains("| `consume` | Bound |"));
    assert!(report
        .markdown()
        .contains("| `make_part` | Intentionally excluded |"));
}

#[test]
fn coverage_tracks_emitted_conversion_projection_and_error_helpers() {
    let source = "
        pub type Item = i32;
        pub type View = String;
        pub type Error = i64;
        pub fn from_text(value: String) -> Item { 1 }
        pub fn to_number(item: &Item) -> u32 { 1 }
        pub fn view_item(view: &View) -> Item { 1 }
        pub fn message(error: &Error) -> String { String::new() }
        pub fn ping() -> i64 { 1 }
        pub fn render(item: Item) -> Result<View, Error> { Ok(String::new()) }
    ";
    let builder = |used| {
        let mut package = package!().fun(fun!(ping));
        if used {
            package = package.fun(fun!(render));
        }
        JniGen::builder()
            .items(items(source))
            .set_package_prefix("test")
            .convert(
                convert!(Item)
                    .input(fun!(from_text))
                    .output(fun!(to_number)),
            )
            .expand(expand_return!(View).field(fun!(view_item)))
            .error_mapper(syn::parse_quote!(Error), fun!(message))
            .package(package)
    };
    for used in [false, true] {
        let ordinary = builder(used).build().unwrap();
        let (reported, report) = builder(used).build_with_report(|_| false).unwrap();
        assert_eq!(ordinary.rust, reported.rust);
        assert_eq!(ordinary.kotlin, reported.kotlin);
        let status = if used { "Selected helper" } else { "Unbound" };
        for helper in ["from_text", "to_number", "view_item", "message"] {
            assert!(
                report
                    .markdown()
                    .contains(&format!("| `{helper}` | {status} |")),
                "{}",
                report.markdown()
            );
        }
        if used {
            assert!(report.unbound_functions().is_empty());
        }
    }
}

#[test]
fn coverage_keeps_helper_attribution_for_each_export_of_one_source() {
    let source = "
        pub fn read(value: i64) -> i64 { value }
        pub fn from_a(value: String) -> i64 { 1 }
        pub fn from_b(value: String) -> i64 { 2 }
    ";
    let builder =
        || {
            JniGen::builder()
                .items(items(source))
                .set_package_prefix("test")
                .package(DeclJniPackage::new("a").fun(
                    fun!(read).expand_param("value", expand_param!(i64).variant(fun!(from_a))),
                ))
                .package(DeclJniPackage::new("b").fun(
                    fun!(read).expand_param("value", expand_param!(i64).variant(fun!(from_b))),
                ))
        };
    let ordinary = builder().build().unwrap();
    let (reported, report) = builder().build_with_report(|_| false).unwrap();
    assert_eq!(ordinary.rust, reported.rust);
    assert_eq!(ordinary.kotlin, reported.kotlin);
    assert!(report.unbound_functions().is_empty());
    let markdown = report.markdown();
    for (package, helper) in [("a", "from_a"), ("b", "from_b")] {
        let heading = format!("## `test.{package}`");
        let entry = markdown
            .split_once(&heading)
            .unwrap()
            .1
            .split("\n## ")
            .next()
            .unwrap();
        assert!(entry.contains(&format!("constructor {helper}(")), "{entry}");
        assert!(markdown.contains(&format!("| `{helper}` | Selected helper |")));
    }
}

#[test]
fn constant_helper_coverage_resolves_aliases_in_scope() {
    let cases: [(syn::Expr, bool); 4] = [
        (
            syn::parse_quote!({
                use crate::make as selected;
                selected(String::new())
            }),
            true,
        ),
        (
            syn::parse_quote!({
                use crate::make as selected;
                0i64
            }),
            false,
        ),
        (
            syn::parse_quote!({
                use crate::make as selected;
                let selected = |_: String| 7i64;
                selected(String::new())
            }),
            false,
        ),
        (syn::parse_quote!(crate::make(String::new())), true),
    ];
    for (expression, selected) in cases {
        assert_constant_coverage(expression, None, selected);
    }
}

#[test]
fn constant_helper_coverage_respects_module_and_macro_shadowing() {
    let cases: [(syn::Expr, Option<&str>, bool); 5] = [
        (
            syn::parse_quote!({
                mod source_api {
                    pub fn make(_: String) -> i64 {
                        7
                    }
                }
                source_api::make(String::new())
            }),
            Some("source-api"),
            false,
        ),
        (
            syn::parse_quote!({
                mod source_api {
                    pub fn make(_: String) -> i64 {
                        7
                    }
                }
                ::source_api::make(String::new())
            }),
            Some("source-api"),
            true,
        ),
        (
            syn::parse_quote!({
                assert_eq!(crate::make(String::new()), 0);
                0i64
            }),
            None,
            true,
        ),
        (
            syn::parse_quote!({
                macro_rules! assert_eq {
                    ($($tokens:tt)*) => {};
                }
                assert_eq!(crate::make(String::new()), 0);
                0i64
            }),
            None,
            false,
        ),
        (
            syn::parse_quote!({
                assert_eq!("crate::make()", "crate::make()");
                0i64
            }),
            None,
            false,
        ),
    ];
    for (expression, origin, selected) in cases {
        assert_constant_coverage(expression, origin, selected);
    }
}

fn assert_constant_coverage(
    expression: syn::Expr,
    origin: Option<&str>,
    selected: bool,
) -> JniSurfaceReport {
    let report = constant_report(expression, origin);
    let row = if selected {
        "| `make` | Selected helper |"
    } else {
        "| `make` | Unbound |"
    };
    assert!(report.markdown().contains(row), "{}", report.markdown());
    assert_eq!(
        report.unbound_functions().contains(&"make".to_string()),
        !selected
    );
    report
}

fn constant_report(expression: syn::Expr, origin: Option<&str>) -> JniSurfaceReport {
    let source = "
        pub type Item = i64;
        pub fn make(value: String) -> Item { value.len() as i64 }
        pub fn ping() -> i64 { 1 }
    ";
    let builder = || {
        JniGen::builder()
            .items(items(source).map(|(item, mut location)| {
                location.crate_name = origin.map(str::to_owned);
                (item, location)
            }))
            .set_package_prefix("test")
            .expand(expand_param!(Item).variant(fun!(make)))
            .package(
                package!()
                    .fun(fun!(ping))
                    .constant(constant!(value).expr(syn::parse_quote!(i64), expression.clone())),
            )
    };
    let ordinary = builder().build().unwrap();
    let (reported, report) = builder().build_with_report(|_| false).unwrap();
    assert_eq!(ordinary.rust, reported.rust);
    assert_eq!(ordinary.kotlin, reported.kotlin);
    report
}

#[test]
fn match_patterns_shadow_aliases_only_in_their_guard_and_body() {
    assert_pattern_coverage([
        (
            syn::parse_quote!(match Some(|_: String| 7i64) {
                Some(selected) if selected(String::new()) == 7 => selected(String::new()),
                _ => 0i64,
            }),
            false,
        ),
        (
            syn::parse_quote!(match Some(selected(String::new())) {
                Some(selected) => selected,
                None => 0i64,
            }),
            true,
        ),
        (
            syn::parse_quote!(match Some(|_: String| 7i64) {
                Some(selected) => selected(String::new()),
                None => selected(String::new()),
            }),
            true,
        ),
        (
            syn::parse_quote!(match Some(|_: String| 7i64) {
                Some(local) if selected(String::new()) == 0 => local(String::new()),
                _ => 0i64,
            }),
            true,
        ),
    ]);
}

#[test]
fn if_let_patterns_shadow_aliases_only_after_a_successful_binding() {
    assert_pattern_coverage([
        (
            syn::parse_quote!(if let Some(selected) = Some(|_: String| 7i64) {
                selected(String::new())
            } else {
                0i64
            }),
            false,
        ),
        (
            syn::parse_quote!(if let Some(selected) = Some(selected(String::new())) {
                selected
            } else {
                0i64
            }),
            true,
        ),
        (
            syn::parse_quote!(if let Some(selected) = Some(|_: String| 7i64) {
                selected(String::new())
            } else {
                selected(String::new())
            }),
            true,
        ),
    ]);
}

#[test]
fn for_patterns_shadow_aliases_only_in_the_loop_body() {
    assert_pattern_coverage([
        (
            syn::parse_quote!({
                let mut result = 0i64;
                for (selected,) in [(|_: String| 7i64,)] {
                    result = selected(String::new());
                }
                result
            }),
            false,
        ),
        (
            syn::parse_quote!({
                let mut result = 0i64;
                for selected in [selected(String::new())] {
                    result = selected;
                }
                result
            }),
            true,
        ),
        (
            syn::parse_quote!({
                for selected in [|_: String| 7i64] {
                    selected(String::new());
                }
                selected(String::new())
            }),
            true,
        ),
    ]);
}

#[test]
fn while_let_patterns_shadow_aliases_only_after_a_successful_binding() {
    assert_pattern_coverage([
        (
            syn::parse_quote!({
                let mut item = Some(|_: String| 7i64);
                let mut result = 0i64;
                while let Some(selected) = item.take() {
                    result = selected(String::new());
                }
                result
            }),
            false,
        ),
        (
            syn::parse_quote!({
                let mut items = [String::from("abc")].into_iter();
                let mut result = 0i64;
                while let Some(selected) = items.next().map(|value| selected(value)) {
                    result = selected;
                }
                result
            }),
            true,
        ),
        (
            syn::parse_quote!({
                let mut item = Some(|_: String| 7i64);
                while let Some(selected) = item.take() {
                    selected(String::new());
                }
                selected(String::new())
            }),
            true,
        ),
        (
            syn::parse_quote!({
                while selected(String::new()) > 0 {
                    break;
                }
                0i64
            }),
            true,
        ),
    ]);
}

fn assert_pattern_coverage<const N: usize>(cases: [(syn::Expr, bool); N]) {
    for (expression, selected) in cases {
        assert_constant_coverage(
            syn::parse_quote!({
                use crate::make as selected;
                #expression
            }),
            None,
            selected,
        );
    }
}

#[test]
fn methods_resolve_helper_aliases_in_their_own_parameter_scope() {
    assert_pattern_coverage([
        (
            syn::parse_quote!({
                struct Scope;
                impl Scope {
                    fn run((selected,): (fn(String) -> i64,)) -> i64 {
                        selected(String::new())
                    }
                }
                Scope::run((|_| 7,))
            }),
            false,
        ),
        (
            syn::parse_quote!({
                struct Scope;
                impl Scope {
                    fn run() -> i64 {
                        selected(String::new())
                    }
                }
                let selected = |_: String| 7i64;
                Scope::run()
            }),
            true,
        ),
        (
            syn::parse_quote!({
                trait DefaultCall {
                    fn run(selected: fn(String) -> i64) -> i64 {
                        selected(String::new())
                    }
                }
                impl DefaultCall for () {}
                <()>::run(|_| 7)
            }),
            false,
        ),
        (
            syn::parse_quote!({
                trait DefaultCall {
                    fn run() -> i64 {
                        selected(String::new())
                    }
                }
                impl DefaultCall for () {}
                <()>::run()
            }),
            true,
        ),
        (
            syn::parse_quote!({
                fn run() -> i64 {
                    selected(String::new())
                }
                let selected = |_: String| 7i64;
                run()
            }),
            true,
        ),
        (
            syn::parse_quote!({
                let selected = |_: String| 7i64;
                (|| selected(String::new()))()
            }),
            false,
        ),
    ]);
}

#[test]
fn matches_visits_the_scrutinee_and_scopes_the_guard() {
    assert_pattern_coverage([
        (
            syn::parse_quote!(
                if matches!(Some(selected(String::new())), Some(0) | None,) {
                    3i64
                } else {
                    0i64
                }
            ),
            true,
        ),
        (
            syn::parse_quote!(if ::core::matches!(Some(|_: String| 7i64), Some(selected)
                if selected(String::new()) == 7)
            {
                3i64
            } else {
                0i64
            }),
            false,
        ),
        (
            syn::parse_quote!({
                use ::std::matches as check;
                if check!(Some(0), Some(0) if selected(String::new()) == 0) {
                    3i64
                } else {
                    0i64
                }
            }),
            true,
        ),
        (
            syn::parse_quote!({
                macro_rules! matches {
                    ($($tokens:tt)*) => {
                        false
                    };
                }
                {
                    use ::core::matches;
                    if matches!(selected(String::new()), 0) {
                        3i64
                    } else {
                        0i64
                    }
                }
            }),
            false,
        ),
        (
            syn::parse_quote!({
                macro_rules! discard {
                    ($($tokens:tt)*) => {
                        0i64
                    };
                }
                discard!(selected(String::new()))
            }),
            false,
        ),
    ]);
}

#[test]
fn report_attributes_resolved_calls_and_exposes_opaque_sites() {
    let known = assert_constant_coverage(syn::parse_quote!(crate::make(String::new())), None, true);
    assert!(known.unknown_callable_sites().is_empty());
    assert!(known.coverage_is_complete());
    assert!(
        known.markdown().lines().any(|line| {
            line.starts_with("- `crate::make` · constant initializer · ")
                && line.contains("public val `value`:")
        }),
        "{}",
        known.markdown()
    );

    let unknown = assert_constant_coverage(
        syn::parse_quote!({
            macro_rules! discard {
                ($($tokens:tt)*) => {
                    0i64
                };
            }
            discard!(crate::make(String::new()))
        }),
        None,
        false,
    );
    let [site] = unknown.unknown_callable_sites() else {
        panic!("{}", unknown.markdown());
    };
    assert!(site.contains("public val `value`"));
    assert!(site.contains("constant initializer"));
    assert!(site.contains("discard"));
    assert!(site.contains("macro expansion unavailable"));
    assert!(unknown.markdown().contains("## Unknown callable sites"));

    let indirect = constant_report(
        syn::parse_quote!({
            let helper = crate::make;
            helper(String::new())
        }),
        None,
    );
    assert!(indirect.unknown_callable_sites()[0].contains("no resolved invocation"));
    assert!(indirect.unbound_functions().contains(&"make".to_owned()));
    assert!(indirect.markdown().contains("| `make` | Unknown |"));
}

#[test]
fn opaque_sites_prevent_complete_coverage_with_no_unbound_functions() {
    let builder = || {
        JniGen::builder()
            .items(items("pub fn ping() -> i64 { 1 }"))
            .set_package_prefix("test")
            .package(package!().fun(fun!(ping)).constant(constant!(value).expr(
                syn::parse_quote!(i64),
                syn::parse_quote!(configured_macro!()),
            )))
    };
    let ordinary = builder().build().unwrap();
    let (reported, report) = builder().build_with_report(|_| false).unwrap();
    assert_eq!(ordinary.rust, reported.rust);
    assert_eq!(ordinary.kotlin, reported.kotlin);
    assert!(report.unbound_functions().is_empty());
    assert_eq!(report.unknown_callable_sites().len(), 1);
    assert!(!report.coverage_is_complete());
}

#[test]
fn glob_imports_cannot_prove_a_relative_external_callable() {
    let report = |expression: syn::Expr| {
        constant_report(
            syn::parse_quote!({
                mod local {
                    pub mod source_api {
                        pub fn make(_: String) -> i64 { 7 }
                    }
                }
                use local::*;
                #expression
            }),
            Some("source-api"),
        )
    };
    let relative = report(syn::parse_quote!(source_api::make(String::new())));
    assert!(relative.markdown().contains("| `make` | Unknown |"));
    assert_eq!(relative.unbound_functions(), &["make"]);
    assert!(!relative.coverage_is_complete());
    let [site] = relative.unknown_callable_sites() else {
        panic!("{}", relative.markdown());
    };
    assert!(site.contains("public val `value`"));
    assert!(site.contains("constant initializer"));
    assert!(site.contains("source_api :: make"));
    assert!(site.contains("glob import may supply a different callable path root"));

    let nearer_glob = constant_report(
        syn::parse_quote!({
            mod source_api {
                pub fn make(_: String) -> i64 {
                    7
                }
            }
            mod imported {
                pub use ::source_api;
            }
            {
                use imported::*;
                source_api::make(String::new())
            }
        }),
        Some("source-api"),
    );
    assert!(nearer_glob.markdown().contains("| `make` | Unknown |"));
    assert!(!nearer_glob.coverage_is_complete());

    for expression in [
        syn::parse_quote!(::source_api::make(String::new())),
        syn::parse_quote!({
            use ::source_api as selected;
            selected::make(String::new())
        }),
    ] {
        let known = report(expression);
        assert!(known.markdown().contains("| `make` | Selected helper |"));
        assert!(known.coverage_is_complete(), "{}", known.markdown());
    }
}

#[test]
fn generic_type_parameters_shadow_relative_callable_roots() {
    let bound = constant_report(
        syn::parse_quote!({
            trait Local {
                fn make(_: String) -> i64;
            }
            struct Concrete;
            impl Local for Concrete {
                fn make(_: String) -> i64 {
                    7
                }
            }
            fn run<source_api: Local>() -> i64 {
                source_api::make(String::new())
            }
            run::<Concrete>()
        }),
        Some("source-api"),
    );
    assert!(bound.markdown().contains("| `make` | Unbound |"));
    assert!(!bound.coverage_is_complete());

    let absolute = constant_report(
        syn::parse_quote!({
            fn run<source_api>() -> i64 {
                ::source_api::make(String::new())
            }
            run::<()>()
        }),
        Some("source-api"),
    );
    assert!(absolute.markdown().contains("| `make` | Selected helper |"));
    assert!(absolute.coverage_is_complete());
}

#[test]
fn a_glob_call_with_no_matching_spelling_is_uncertain() {
    let relative = constant_report(
        syn::parse_quote!({
            mod local {
                pub use ::source_api::make as selected;
            }
            use local::*;
            selected(String::new())
        }),
        Some("source-api"),
    );
    assert!(relative.markdown().contains("| `make` | Unknown |"));
    assert!(relative.markdown().contains("| `ping` | Bound |"));
    assert_eq!(relative.unbound_functions(), &["make"]);
    assert!(!relative.coverage_is_complete());
    let [site] = relative.unknown_callable_sites() else {
        panic!("{}", relative.markdown());
    };
    assert!(site.contains("constant initializer"));
    assert!(site.contains("public val `value`"));
    assert!(site.contains("selected"));
    assert!(site.contains("glob import"));

    let explicit = constant_report(
        syn::parse_quote!({
            use ::source_api::make as selected;
            selected(String::new())
        }),
        Some("source-api"),
    );
    assert!(explicit.markdown().contains("| `make` | Selected helper |"));
    assert!(explicit.coverage_is_complete());
}

#[test]
fn a_glob_can_supply_a_renamed_qualified_callable_root() {
    let glob = constant_report(
        syn::parse_quote!({
            mod local {
                pub mod renamed {
                    pub use ::source_api::make as invoke;
                }
            }
            use local::*;
            renamed::invoke(String::from("abc"))
        }),
        Some("source-api"),
    );
    assert!(glob.markdown().contains("| `make` | Unknown |"));
    assert!(!glob.coverage_is_complete());
    let [site] = glob.unknown_callable_sites() else {
        panic!("{}", glob.markdown());
    };
    assert!(site.contains("constant initializer"));
    assert!(site.contains("renamed :: invoke"));
    assert!(site.contains("glob import"));

    let explicit = constant_report(
        syn::parse_quote!({
            use ::source_api as renamed;
            renamed::make(String::from("abc"))
        }),
        Some("source-api"),
    );
    assert!(explicit.markdown().contains("| `make` | Selected helper |"));
    assert!(explicit.coverage_is_complete());
}

#[test]
fn conditional_calls_do_not_prove_coverage() {
    for expression in [
        syn::parse_quote!({
            #[cfg(any())]
            let _: i64 = ::source_api::make(String::from("abc"));
            7i64
        }),
        syn::parse_quote!({
            #[cfg_attr(all(), cfg(any()))]
            assert_eq!(::source_api::make(String::from("abc")), 3);
            7i64
        }),
        syn::parse_quote!({
            match 0 {
                #[cfg(any())]
                1 => ::source_api::make(String::from("abc")),
                _ => 7i64,
            }
        }),
    ] {
        let report = constant_report(expression, Some("source-api"));
        assert!(report.markdown().contains("| `make` | Unknown |"));
        assert!(!report.coverage_is_complete());
        let [site] = report.unknown_callable_sites() else {
            panic!("{}", report.markdown());
        };
        assert!(site.contains("constant initializer"));
        assert!(site.contains("public val `value`"));
        assert!(site.contains("callable presence unresolved"));
    }

    let unconditional = constant_report(
        syn::parse_quote!(::source_api::make(String::from("abc"))),
        Some("source-api"),
    );
    assert!(unconditional
        .markdown()
        .contains("| `make` | Selected helper |"));
    assert!(unconditional.coverage_is_complete());
}

#[test]
fn conditional_bindings_do_not_prove_helper_identity() {
    for expression in [
        syn::parse_quote!({
            #[cfg(all())]
            use ::source_api::make as selected;
            selected(String::from("abc"))
        }),
        syn::parse_quote!({
            use ::source_api::make as selected;
            #[cfg_attr(all(), cfg(any()))]
            let selected = |_: String| 7i64;
            selected(String::from("abc"))
        }),
        syn::parse_quote!({
            #[cfg(any())]
            mod source_api {
                pub fn make(_: String) -> i64 {
                    7
                }
            }
            source_api::make(String::from("abc"))
        }),
    ] {
        let report = constant_report(expression, Some("source-api"));
        assert!(report.markdown().contains("| `make` | Unknown |"));
        assert!(!report.coverage_is_complete());
        assert!(report.unknown_callable_sites().iter().any(|site| {
            site.contains("constant initializer") && site.contains("callable presence unresolved")
        }));
    }

    let absolute = constant_report(
        syn::parse_quote!({
            #[cfg(any())]
            mod source_api {
                pub fn make(_: String) -> i64 {
                    7
                }
            }
            ::source_api::make(String::from("abc"))
        }),
        Some("source-api"),
    );
    assert!(absolute.markdown().contains("| `make` | Selected helper |"));
}

#[test]
fn local_module_forwarders_do_not_prove_callable_identity() {
    for expression in [
        syn::parse_quote!({
            mod local {
                pub use ::source_api::make as renamed;
            }
            local::renamed(String::from("abc"))
        }),
        syn::parse_quote!({
            mod local {
                pub use ::source_api::make as renamed;
            }
            use local::renamed as selected;
            selected(String::from("abc"))
        }),
    ] {
        let report = constant_report(expression, Some("source-api"));
        assert!(report.markdown().contains("| `make` | Unknown |"));
        assert!(!report.coverage_is_complete());
        let [site] = report.unknown_callable_sites() else {
            panic!("{}", report.markdown());
        };
        assert!(site.contains("constant initializer"));
        assert!(site.contains("public val `value`"));
        assert!(site.contains("local module or re-export"));
    }
}

#[test]
fn opaque_item_macros_prevent_relative_spelling_credit() {
    let with_macro = |expression: syn::Expr| {
        constant_report(
            syn::parse_quote!({
                macro_rules! define {
                    () => { mod source_api { pub fn make(_: String) -> i64 { 7 } } }
                }
                let actual = #expression;
                define!();
                actual
            }),
            Some("source-api"),
        )
    };
    let relative = with_macro(syn::parse_quote!(source_api::make(String::from("abc"))));
    assert!(relative.markdown().contains("| `make` | Unknown |"));
    assert!(!relative.coverage_is_complete());
    assert!(relative.unknown_callable_sites().iter().any(|site| {
        site.contains("source_api :: make")
            && site.contains("constant initializer")
            && site.contains("opaque item macro expansion")
    }));

    for expression in [
        syn::parse_quote!(::source_api::make(String::from("abc"))),
        syn::parse_quote!({
            use ::source_api::make as selected;
            selected(String::from("abc"))
        }),
    ] {
        let proven = with_macro(expression);
        assert!(proven.markdown().contains("| `make` | Selected helper |"));
        assert!(!proven.coverage_is_complete());
    }
}

#[test]
fn opaque_reexported_callable_values_remain_unknown() {
    for expression in [
        syn::parse_quote!({
            mod local {
                pub use ::source_api::make as renamed;
            }
            let callback = local::renamed;
            callback(String::from("abc"))
        }),
        syn::parse_quote!({
            let callback = ::source_api::make;
            callback(String::from("abc"))
        }),
    ] {
        let report = constant_report(expression, Some("source-api"));
        assert!(report.markdown().contains("| `make` | Unknown |"));
        assert!(!report.coverage_is_complete());
        let [site] = report.unknown_callable_sites() else {
            panic!("{}", report.markdown());
        };
        assert!(site.contains("constant initializer"));
        assert!(site.contains("public val `value`"));
        assert!(site.contains("local :: renamed") || site.contains("source_api :: make"));
    }
}

#[test]
fn debug_assertion_operands_do_not_prove_coverage() {
    for expression in [
        syn::parse_quote!({
            debug_assert!(::source_api::make(String::from("abc")) == 3);
            7i64
        }),
        syn::parse_quote!({
            debug_assert_eq!(::source_api::make(String::from("abc")), 3);
            7i64
        }),
        syn::parse_quote!({
            use ::core::debug_assert_ne as check;
            check!(::source_api::make(String::from("abc")), 0);
            7i64
        }),
    ] {
        let report = constant_report(expression, Some("source-api"));
        assert!(report.markdown().contains("| `make` | Unknown |"));
        assert!(!report.coverage_is_complete());
        let [site] = report.unknown_callable_sites() else {
            panic!("{}", report.markdown());
        };
        assert!(site.contains("constant initializer"));
        assert!(site.contains("debug-assertions configuration"));
    }

    let unconditional = constant_report(
        syn::parse_quote!({
            assert_eq!(source_api::make(String::from("abc")), 3);
            7i64
        }),
        Some("source-api"),
    );
    assert!(unconditional
        .markdown()
        .contains("| `make` | Selected helper |"));
    assert!(unconditional.coverage_is_complete());

    let mixed = constant_report(
        syn::parse_quote!({
            debug_assert_eq!(source_api::make(String::from("abc")), 3);
            assert_eq!(source_api::make(String::from("abc")), 3);
            7i64
        }),
        Some("source-api"),
    );
    assert!(mixed.markdown().contains("| `make` | Selected helper |"));
    assert!(!mixed.coverage_is_complete());
}

#[test]
fn glob_supplied_callable_values_prevent_complete_coverage() {
    for (expression, site_path, expected) in [
        (
            syn::parse_quote!({
                mod local {
                    pub use ::source_api::make as renamed;
                }
                use local::*;
                let callback = renamed;
                callback(String::from("abc"))
            }),
            "renamed",
            "Unknown",
        ),
        (
            syn::parse_quote!({
                mod local {
                    pub use ::source_api as renamed;
                }
                use local::*;
                let callback = renamed::make;
                callback(String::from("abc"))
            }),
            "renamed :: make",
            "Unknown",
        ),
        (
            syn::parse_quote!({
                mod local {
                    pub use ::source_api::make as renamed;
                }
                use local::*;
                let callback = renamed;
                callback(String::from("abc")) + ::source_api::make(String::from("abc"))
            }),
            "renamed",
            "Selected helper",
        ),
    ] {
        let report = constant_report(expression, Some("source-api"));
        assert!(report
            .markdown()
            .contains(&format!("| `make` | {expected} |")));
        assert!(!report.coverage_is_complete());
        let [site] = report.unknown_callable_sites() else {
            panic!("{}", report.markdown());
        };
        assert!(site.contains("constant initializer"));
        assert!(site.contains("public val `value`"));
        assert!(site.contains(site_path));
        assert!(site.contains("callable identity unresolved through glob import"));
        if expected == "Selected helper" {
            assert!(report.unbound_functions().is_empty());
        }
    }
}

#[test]
fn test_only_items_do_not_prove_ordinary_callable_presence() {
    let conditional = constant_report(
        syn::parse_quote!({
            #[test]
            fn only_in_tests() {
                let _ = ::source_api::make(String::from("abc"));
            }
            7i64
        }),
        Some("source-api"),
    );
    assert!(conditional.markdown().contains("| `make` | Unknown |"));
    assert!(!conditional.coverage_is_complete());
    assert!(conditional.unknown_callable_sites().iter().any(|site| {
        site.contains("constant initializer")
            && site.contains("test")
            && site.contains("callable presence unresolved")
    }));

    let unconditional = constant_report(
        syn::parse_quote!({
            fn available() -> i64 {
                ::source_api::make(String::from("abc"))
            }
            available()
        }),
        Some("source-api"),
    );
    assert!(unconditional
        .markdown()
        .contains("| `make` | Selected helper |"));
    assert!(unconditional.coverage_is_complete());
}

#[test]
fn format_operands_keep_uncertainty_on_mentioned_captures() {
    for expression in [
        syn::parse_quote!(format!("{}", ::source_api::make(String::from("abc")))
            .parse::<i64>()
            .unwrap()),
        syn::parse_quote!({
            use ::source_api::make as selected;
            use ::std::format as render;
            render!("{value}", value = selected(String::from("abc")))
                .parse::<i64>()
                .unwrap()
        }),
    ] {
        let report = constant_report(expression, Some("source-api"));
        assert!(report.markdown().contains("| `make` | Unknown |"));
        assert!(!report.coverage_is_complete());
        assert!(report.unknown_callable_sites().iter().any(|site| {
            site.contains("constant initializer") && site.contains("macro expansion unavailable")
        }));
    }

    let literal = constant_report(
        syn::parse_quote!(format!("make").len() as i64),
        Some("source-api"),
    );
    assert!(literal.markdown().contains("| `make` | Unbound |"));
    assert!(!literal.coverage_is_complete());
}
