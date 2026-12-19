//! Both binding examples rename this capture to `cov_helpers`. The conversion
//! helpers and the function they wrap come from different crates.
use perftest_flat::CanonMillis;
use prebindgen_proc_macro::{features, prebindgen};

pub const PREBINDGEN_OUT_DIR: &str = prebindgen_proc_macro::prebindgen_out_dir!();
pub const FEATURES: &str = features!();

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

// Disabled: unsupported by the current binding subset
// /// Optionally-supplied summary total — exercises the **Optional
// /// combined-selector expansion**: `Summary`'s dual-arm type default (build
// /// from `(count, total)` OR pass a handle) applies to this `Option<&Summary>`
// /// parameter, so the selector also encodes absence (`-1` = `None`). Returns
// /// `-1.0` when absent.
// #[prebindgen]
// pub fn summary_total_opt(s: Option<&Summary>) -> f64 {
//     s.map(summary_total).unwrap_or(-1.0)
// }

// Disabled: unsupported by the current binding subset
// /// Two-`Summary`-parameter function exercising #52's **cartesian-product**
// /// overloads: covertest declares `.split_on_param("primary")
// /// .split_on_param("fallback")`, so each parameter is independently split into
// /// its (count, total)-build / handle arms and the generator emits the 2×2
// /// product (all four combinations distinct). Returns `1` when `primary` has the
// /// larger total, else `0`.
// #[prebindgen]
// pub fn summary_prefer(primary: Summary, fallback: Summary) -> i64 {
//     if summary_total(&primary) >= summary_total(&fallback) {
//         1
//     } else {
//         0
//     }
// }
