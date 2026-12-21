//! Both binding examples rename this capture to `cov_helpers`. The conversion
//! helpers and the function they wrap come from different crates.
use perftest_flat::{summary_total, CanonMillis, Millis, Summary};
use prebindgen_proc_macro::{features, prebindgen};

pub const PREBINDGEN_OUT_DIR: &str = prebindgen_proc_macro::prebindgen_out_dir!();
pub const FEATURES: &str = features!();

#[prebindgen]
pub fn millis_from_long(value: i64) -> Millis {
    Millis(value as u64)
}

#[prebindgen]
pub fn millis_value(millis: &Millis) -> i64 {
    millis.0 as i64
}

#[prebindgen]
pub fn millis_from_seconds(seconds: i32) -> CanonMillis {
    CanonMillis {
        value: i64::from(seconds) * 1_000,
    }
}

#[prebindgen]
pub fn millis_to_micros(millis: &CanonMillis) -> i64 {
    millis.value * 1_000
}

/// Borrow a summary for this call, returning -1.0 when absent.
#[prebindgen]
pub fn summary_total_opt(s: Option<&Summary>) -> f64 {
    s.map(summary_total).unwrap_or(-1.0)
}

/// Consume both summaries and prefer the primary on ties.
#[prebindgen]
pub fn summary_prefer(primary: Summary, fallback: Summary) -> i64 {
    i64::from(summary_total(&primary) >= summary_total(&fallback))
}
