use prebindgen_proc_macro::{features, prebindgen, prebindgen_out_dir};
pub const PREBINDGEN_OUT_DIR: &str = prebindgen_out_dir!();
pub const FEATURES: &str = features!();

mod handles {
    pub struct Token {
        pub(super) value: i64,
    }

    pub struct TokenGc {
        pub(super) value: i64,
    }
}
#[prebindgen]
pub type Token = handles::Token;

/// Create a plain benchmark token.
#[prebindgen]
pub fn token_new(value: i64) -> Token {
    Token { value }
}

/// Read a plain benchmark token.
#[prebindgen]
pub fn token_value(t: &Token) -> i64 {
    t.value
}

/// GC-managed twin of [`Token`] — identical shape and cost on the Rust side;
/// the Kotlin binding declares this one `.gc_managed()`.
#[prebindgen]
pub type TokenGc = handles::TokenGc;

/// Create a gc-managed benchmark token.
#[prebindgen]
pub fn token_gc_new(value: i64) -> TokenGc {
    TokenGc { value }
}

/// Read a gc-managed benchmark token.
#[prebindgen]
pub fn token_gc_value(t: &TokenGc) -> i64 {
    t.value
}
