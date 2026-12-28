use super::*;
use syn::parse_quote as pq;

fn builder(source: &str) -> Cbindgen {
    let items = syn::parse_file(source).unwrap().items;
    Cbindgen::new(
        CBindings::parse(items.into_iter().map(|item| (item, Default::default()))).unwrap(),
    )
}

#[test]
fn mirrors_require_an_exact_source_representation() {
    for attr in [
        "",
        "#[repr(transparent)]",
        "#[repr(C,packed)]",
        "#[repr(C)] #[repr(align(8))]",
    ] {
        let err = builder(&format!("{attr} pub struct Row {{ pub id:u32 }}"))
            .repr_c_struct("row", pq!(Row))
            .build()
            .err()
            .unwrap();
        assert!(err.contains("plain #[repr(C)]"), "{err}");
    }
    for field in [
        "String",
        "Option<String>",
        "Box<String>",
        "Vec<u8>",
        "char",
        "u128",
        "Flag",
        "&u32",
    ] {
        let source =
            format!("pub enum Flag {{ A,B }} #[repr(C)] pub struct Row {{pub bad:{field}}}");
        let err = builder(&source)
            .enum_type("flag", pq!(Flag))
            .repr_c_struct("row", pq!(Row))
            .build()
            .err()
            .unwrap();
        assert!(err.contains("row.bad"), "{err}");
    }
    let source = "pub struct Row {pub count:u32}";
    let duplicate = builder(source)
        .opaque_ptr("row", pq!(Row))
        .data_struct("row", pq!(Row))
        .build();
    assert!(duplicate.err().unwrap().contains("conflicting"));
    let err = builder("pub struct Row {pub r#struct:u32}")
        .data_struct("row", pq!(Row))
        .build()
        .err()
        .unwrap();
    assert!(err.contains("row.struct"), "{err}");
}

#[test]
fn nested_record_and_canonical_value_use_one_prepared_layout() {
    let source = "pub struct Time(pub u64);
        pub fn raw(t:&Time)->u64{} pub fn time(v:u64)->Time{}
        pub struct Entry { pub at:Time, pub title:String }
        pub struct Album { pub entry:Entry }
        pub fn echo(v:Album)->Album{}";
    let api = builder(source)
        .data_struct("album", pq!(Album))
        .data_struct("entry", pq!(Entry))
        .convert(convert!(Time).input(fun!(time)).output(fun!(raw)))
        .function(fun!(echo))
        .panic();
    let configured = api.configure().unwrap();
    assert!(generate(&configured).is_err());
    let resolved = crate::resolve(configured).unwrap();
    assert!(generate(&resolved).is_err());
    let prepared = crate::compile(resolved).unwrap();
    let generated = generate(&prepared).unwrap();
    assert!(generated.header.contains("uint64_t at;"));
    assert!(generated.header.contains("pb_owned_string title;"));
    assert!(generated.header.contains("pb_entry entry;"));
    assert!(generated.header.contains("pb_album pb_echo(pb_album *"));
    assert!(generated.rust.contains("crate::time("));
    assert!(generated.rust.contains("crate::raw("));
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn converted_storage_cannot_be_reinterpreted_as_a_loan() {
    for function in [
        "pub fn f(v:&Row){}",
        "pub fn f(v:&mut Row){}",
        "pub fn f()->&'static Row{}",
    ] {
        let err = builder(&format!("pub struct Row{{pub id:u32}} {function}"))
            .data_struct("row", pq!(Row))
            .function(fun!(f))
            .panic()
            .build()
            .err()
            .unwrap();
        assert!(err.contains("cannot lend storage"), "{err}");
    }
}

#[test]
fn shared_record_slices_require_a_direct_element_without_conversion() {
    let source = "#[repr(C)] pub struct Row { pub id:u32, pub label:Option<Box<String>> }
        pub fn make(id:u32)->Row{}
        pub fn put(rows:&[Row]){}";
    let missing_owner = builder(source)
        .repr_c_struct("row", pq!(Row))
        .function(fun!(put))
        .panic()
        .build()
        .err()
        .unwrap();
    assert!(missing_owner.contains("row.label"), "{missing_owner}");

    let converted = builder("pub struct Row { pub id:u32 } pub fn put(rows:&[Row]){}")
        .data_struct("row", pq!(Row))
        .function(fun!(put))
        .panic()
        .build()
        .err()
        .unwrap();
    assert!(converted.contains("reconstruct"), "{converted}");

    let direct = || {
        builder(source)
            .opaque_ptr("string", pq!(String))
            .repr_c_struct("row", pq!(Row))
    };
    let api = direct().function(fun!(put)).panic().build().unwrap();
    assert!(api.header.contains("pb_put(pb_row_slice_view "));
    assert!(api.rust.contains("from_raw_parts"));
    assert!(!api.rust.contains("crate::make("));

    let constructor = direct()
        .expand(expand_param!(Row).variant(fun!(make)))
        .function(fun!(put))
        .panic()
        .build()
        .err()
        .unwrap();
    assert!(constructor.contains("reconstruct"), "{constructor}");
    let rebuilt = direct()
        .expand(expand_param!(Row).variant(fun!(make)))
        .function(fun!(put).expand_param("rows", expand_param!(&[Row]).reconstruct()))
        .panic()
        .build()
        .unwrap();
    assert!(rebuilt.rust.contains("crate::make("));
    assert!(!rebuilt.header.contains("pb_put(pb_row_slice_view "));
}

#[test]
fn mirrors_are_addressable_in_callbacks_and_uninitialized_slots() {
    let source = "#[repr(C)] pub struct Item{pub id:u32, pub text:Box<String>}
        pub fn init(slot:&mut std::mem::MaybeUninit<Item>){}
        pub fn visit(f:impl Fn(&Item,&mut Item,&[Item])+Send+Sync+'static){}";
    let generated = builder(source)
        .repr_c_struct("item", pq!(Item))
        .opaque_ptr("string", pq!(String))
        .function(fun!(init))
        .panic()
        .function(fun!(visit))
        .panic()
        .build()
        .unwrap();
    assert!(generated.header.contains("pb_init(pb_item *"));
    assert!(generated.header.contains("const pb_item *"));
    assert!(generated.header.contains("pb_item_slice_view"));
    assert!(generated
        .rust
        .split_whitespace()
        .collect::<String>()
        .contains("offset_of!(crate::Item,text)"));
    assert!(!generated.rust.contains("Box::new("));
}

#[test]
fn target_checks_stride_and_preserves_owners_across_conversion_failures() {
    // Use real generated functions. The standalone harness only supplies the
    // boundary signature; no panic is expected in these fallible conversions.
    let source = r#"
        pub struct Probe(pub u32);
        pub struct Small(pub i32);
        pub struct Converted { pub first:Probe, pub x:Small, pub text:String, pub second:Probe }
        #[repr(C)] pub struct Item { pub id:u32, pub text:Box<Probe> }
        pub fn rows()->Vec<Item> {
            vec![Item{id:1,text:Box::new(Probe(1))},Item{id:2,text:Box::new(Probe(2))}]
        }
        pub fn pass(c:Converted)->Converted {c}
    "#;
    let generated = builder(source)
        .opaque_ptr("probe", pq!(Probe))
        .opaque_owned_struct("batch", pq!(Vec<Item>), OpaqueLayout::auto::<Vec<u8>>())
        .repr_c_struct("item", pq!(Item))
        .data_struct("converted", pq!(Converted))
        .convert(convert!(Small).input(try_from!(i32)).output(try_into!(i32)))
        .function(fun!(rows))
        .panic()
        .function(fun!(pass))
        .panic()
        .build()
        .unwrap();
    assert!(generated.header.contains("const pb_item *pb_batch_get("));
    assert!(generated
        .header
        .contains("pb_item_slice_view pb_batch_view("));

    let harness = r#"
        extern crate self as prebindgen_runtime;
        type Result<T> = std::result::Result<T,String>;
        fn boundary<T>(f:impl FnOnce()->Result<T>)->Result<T>{ f() }
        use std::sync::atomic::{AtomicUsize,Ordering::SeqCst};
        static DROPS:AtomicUsize=AtomicUsize::new(0);
        impl Drop for Probe {fn drop(&mut self){DROPS.fetch_add(1,SeqCst);}}
        impl TryFrom<i32> for Small {
            type Error=String;
            fn try_from(x:i32)->Result<Self>{if x<0{Err("negative".into())}else{Ok(Self(x))}}
        }
        impl TryFrom<Small> for i32 {
            type Error=String;
            fn try_from(x:Small)->Result<Self>{if x.0<0{Err("negative".into())}else{Ok(x.0)}}
        }
        fn main(){unsafe{
            let mut vec=pb_rows();
            let view=pb_batch_view(&vec);
            assert_eq!(view.data.cast::<Item>(),pb_batch_get(&vec,0));
            assert_eq!(view.data.add(1).cast::<Item>(),pb_batch_get(&vec,1));
            assert_eq!((*view.data.add(1)).id,2);
            assert_eq!(DROPS.load(SeqCst),0);
            pb_drop_batch(&mut vec);
            assert_eq!(DROPS.load(SeqCst),2);

            // The first owner is prepared before failure, the second is untouched.
            let make=|x|Converted{first:Probe(1),x:Small(x),text:"a".into(),second:Probe(2)};
            assert!(__PbRecord_converted::from_rust(make(-1)).is_err());
            assert_eq!(DROPS.load(SeqCst),4);
            let mut v=__PbRecord_converted::from_rust(make(1)).unwrap();
            v.0.x=-1;
            let raw=v.0;
            std::mem::forget(v);
            assert!(raw.into_rust().is_err());
            assert_eq!(DROPS.load(SeqCst),6);

            let mut v=__PbRecord_converted::from_rust(make(1)).unwrap();
            let mut result=pb_pass(&mut v.0);
            assert_eq!(DROPS.load(SeqCst),6);
            pb_drop_converted(&mut result);
            drop(v);
            assert_eq!(DROPS.load(SeqCst),8);
        }}
    "#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("records.rs");
    let exe = dir.path().join("records");
    let build = |definition: &str| {
        std::fs::write(
            &path,
            format!("{definition}\n{harness}\n{}", generated.rust),
        )
        .unwrap();
        std::process::Command::new("rustc")
            .arg("--edition=2021")
            .arg(&path)
            .arg("-o")
            .arg(&exe)
            .output()
            .unwrap()
    };
    let compiled = build(source);
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    assert!(std::process::Command::new(&exe).status().unwrap().success());

    // Identical overall dimensions cannot prove field order.
    let stale = source.replace(
        "pub id:u32, pub text:Box<Probe>",
        "pub text:Box<Probe>, pub id:u32",
    );
    let rejected = build(&stale);
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("offset_of!"));
}
