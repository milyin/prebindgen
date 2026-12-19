//! Source for both the JNI model and rustc. The callback never runs.

pub struct ZSample {
    pub id: u64,
}

// Helpers for the deferred Cow and optional handle fields below.
// use std::borrow::Cow;
// pub struct ZKeyExpr { pub id: u64 }
// pub fn z_keyexpr_as_str(k: &ZKeyExpr) -> &str {
//     let _ = k;
//     unimplemented!()
// }

/// The callback projects its sample into these fields. The commented cases
/// track [Box and Cow composition](https://github.com/milyin/prebindgen/issues/926).
pub struct ZSampleStruct {
    // #268: matching &Box<Option<_>> without first dereferencing the Box
    // caused E0308. Keep the plain control alongside the regression case.
    // pub opt_plain: Option<ZKeyExpr>,
    // pub opt_boxed: Box<Option<ZKeyExpr>>,
    pub seq_plain: Vec<u8>,
    // pub seq_cow: Cow<'static, [u8]>,
    pub text_plain: String,
    // pub text_boxed: Box<String>,
    // pub text_cow: Cow<'static, str>,
}

pub fn z_sample_to_struct(s: &ZSample) -> ZSampleStruct {
    let _ = s;
    unimplemented!()
}

pub fn z_sample_sub(cb: impl Fn(ZSample) + Send + Sync + 'static) {
    let _ = cb;
    unimplemented!()
}
