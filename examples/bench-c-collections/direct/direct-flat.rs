payload!(
    #[prebindgen]
    Payload
);

// Target-specific assertions in addition to the generated mirror checks.
const _: () = {
    use std::mem::{align_of, offset_of, size_of};
    assert!(size_of::<Payload>() == 40);
    assert!(align_of::<Payload>() == 8);
    assert!(size_of::<[Payload; 2]>() == 80);
    assert!(offset_of!(Payload, id) == 0);
    assert!(offset_of!(Payload, seq) == 8);
    assert!(offset_of!(Payload, value) == 16);
    assert!(offset_of!(Payload, flag) == 24);
    assert!(offset_of!(Payload, label) == 32);
};

// Exercise the same shared input recipe in an untimed address probe.
#[prebindgen]
pub fn payload_at(rows: &[Payload], index: usize) -> &Payload {
    &rows[index]
}
