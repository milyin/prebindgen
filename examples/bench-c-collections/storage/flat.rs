use prebindgen_proc_macro::{features, prebindgen, prebindgen_out_dir};

pub const PREBINDGEN_OUT_DIR: &str = prebindgen_out_dir!();
pub const FEATURES: &str = features!();

// Only the legacy generator needs to capture the repr(C) fields directly.
macro_rules! payload {
    ($(#[$attr:meta])* $name:ident) => {
        $(#[$attr])*
        #[repr(C)]
        #[derive(Clone)]
        pub struct $name {
            pub id: i64,
            pub seq: i32,
            pub value: f64,
            pub flag: bool,
            pub label: Option<Box<String>>,
        }
    };
}

#[derive(Default)]
pub struct StorageImpl {
    payloads: Vec<Payload>,
}

#[prebindgen]
pub type Storage = StorageImpl;

#[prebindgen]
pub fn storage_new() -> Storage {
    Storage::default()
}

#[prebindgen]
pub fn storage_put_by_take(s: &mut Storage, payload: Payload) {
    s.payloads = vec![payload];
}

#[prebindgen]
pub fn storage_get(s: &Storage) -> Option<Payload> {
    s.payloads.first().cloned()
}

#[prebindgen]
pub fn storage_put_slice(s: &mut Storage, payloads: &[Payload]) {
    s.payloads = payloads.to_vec();
}

#[prebindgen]
pub fn storage_get_vec(s: &Storage) -> Option<Vec<Payload>> {
    if s.payloads.is_empty() {
        None
    } else {
        Some(s.payloads.clone())
    }
}

#[prebindgen]
pub fn control(n: usize) -> u64 {
    std::hint::black_box(n as u64)
}
