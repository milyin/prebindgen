use prebindgen_proc_macro::{features, prebindgen, prebindgen_out_dir};
pub const PREBINDGEN_OUT_DIR: &str = prebindgen_out_dir!();
pub const FEATURES: &str = features!();
#[prebindgen]
pub type ScalarHandler = ScalarHandlerImpl;
pub struct ScalarHandlerImpl(Box<dyn Fn(i64) + Send + Sync>);
#[prebindgen]
pub fn scalar_handler_new(callback: impl Fn(i64) + Send + Sync + 'static) -> ScalarHandler {
    ScalarHandlerImpl(Box::new(callback))
}
#[prebindgen]
pub fn scalar_fire(h: &ScalarHandler, n: i64) -> i64 {
    let start = std::time::Instant::now();
    for i in 0..n {
        (h.0)(i);
    }
    start.elapsed().as_nanos() as i64
}
#[prebindgen]
#[derive(Clone)]
pub struct Record {
    pub x: i64,
    pub y: i64,
}
#[prebindgen]
pub type RecordHandler = RecordHandlerImpl;
pub struct RecordHandlerImpl(Box<dyn Fn(&Record) + Send + Sync>);
#[prebindgen]
pub fn record_handler_new(callback: impl Fn(&Record) + Send + Sync + 'static) -> RecordHandler {
    RecordHandlerImpl(Box::new(callback))
}
#[prebindgen]
pub fn record_fire(h: &RecordHandler, n: i64) -> i64 {
    let start = std::time::Instant::now();
    for i in 0..n {
        (h.0)(&Record { x: i, y: i + 1 });
    }
    start.elapsed().as_nanos() as i64
}
#[prebindgen]
pub type Owned = OwnedImpl;
#[derive(Clone)]
pub struct OwnedImpl(i64);
#[prebindgen]
pub fn owned_new(value: i64) -> Owned {
    OwnedImpl(value)
}
#[prebindgen]
pub fn owned_value(value: &Owned) -> i64 {
    value.0
}
#[prebindgen]
pub type OwnedHandler = OwnedHandlerImpl;
pub struct OwnedHandlerImpl(Box<dyn Fn(Owned) + Send + Sync>);
#[prebindgen]
pub fn owned_handler_new(callback: impl Fn(Owned) + Send + Sync + 'static) -> OwnedHandler {
    OwnedHandlerImpl(Box::new(callback))
}
#[prebindgen]
pub fn owned_fire(h: &OwnedHandler, n: i64) -> i64 {
    let start = std::time::Instant::now();
    for i in 0..n {
        (h.0)(OwnedImpl(i));
    }
    start.elapsed().as_nanos() as i64
}

#[prebindgen]
#[derive(Clone)]
pub struct Payload {
    pub id: i64,
    pub seq: i32,
    pub value: f64,
    pub flag: bool,
    pub label: Option<String>,
}

#[prebindgen]
pub fn echo_scalar(value: i64) -> i64 {
    value
}

#[prebindgen]
pub fn echo_payload(value: Payload) -> Payload {
    value
}

#[prebindgen]
pub fn echo_batch(values: Vec<Payload>) -> Vec<Payload> {
    values
}

// One-way controls use the same owned rows as the ordinary call cases.
#[prebindgen]
pub fn take_batch(values: Vec<Payload>) -> i64 {
    std::hint::black_box(&values);
    values.len() as i64
}

#[prebindgen]
pub fn make_batch(labeled: bool) -> Vec<Payload> {
    static ROWS: std::sync::OnceLock<[Vec<Payload>; 2]> = std::sync::OnceLock::new();
    let rows = ROWS.get_or_init(|| {
        [false, true].map(|present| {
            (0..16)
                .map(|seq| {
                    let id = 1000 + i64::from(seq);
                    Payload {
                        id,
                        seq,
                        value: f64::from(seq) + 0.5,
                        flag: seq % 2 == 0,
                        label: present.then(|| format!("payload-{id}")),
                    }
                })
                .collect()
        })
    });
    rows[labeled as usize].clone()
}
