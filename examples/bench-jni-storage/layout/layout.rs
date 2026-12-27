// Link to the actual fixture built for each release, including its macro expansion.
use std::mem::{align_of, offset_of, size_of};

#[cfg(not(baseline))]
use perftest_flat::LabelledPayload as Row;
#[cfg(baseline)]
use perftest_flat::Payload as Row;

fn main() {
    println!(
        "{},{},{},{},{},{},{}",
        size_of::<Row>(),
        align_of::<Row>(),
        offset_of!(Row, id),
        offset_of!(Row, seq),
        offset_of!(Row, value),
        offset_of!(Row, flag),
        offset_of!(Row, label),
    );
}
