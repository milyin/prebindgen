//! The five-field 0.5.1 storage case for JNI. Keep the four-field Payload
//! shared by the C layout checks and the callback examples unchanged.
use prebindgen_proc_macro::prebindgen;

#[prebindgen]
#[derive(Clone)]
pub struct LabelledPayload {
    pub id: i64,
    pub seq: i32,
    pub value: f64,
    pub flag: bool,
    pub label: Option<Box<String>>,
}

#[prebindgen]
pub type LabelledStorage = Vec<LabelledPayload>;

#[prebindgen]
pub fn labelled_storage_new() -> LabelledStorage {
    Vec::new()
}

#[prebindgen]
pub fn labelled_storage_put_by_take(s: &mut LabelledStorage, payload: LabelledPayload) {
    *s = vec![payload];
}

#[prebindgen]
pub fn labelled_storage_put_by_read(s: &mut LabelledStorage, payload: &LabelledPayload) {
    labelled_storage_put_by_take(s, payload.clone());
}

#[prebindgen]
pub fn labelled_storage_put_slice(s: &mut LabelledStorage, payloads: &[LabelledPayload]) {
    *s = payloads.to_vec();
}

#[prebindgen]
pub fn labelled_storage_get(s: &LabelledStorage) -> Option<LabelledPayload> {
    s.first().cloned()
}

#[prebindgen]
pub fn labelled_storage_get_vec(s: &LabelledStorage) -> Option<Vec<LabelledPayload>> {
    (!s.is_empty()).then(|| s.clone())
}

#[prebindgen]
pub fn labelled_storage_labels(s: &LabelledStorage) -> Vec<String> {
    s.iter()
        .filter_map(|p| p.label.as_deref().cloned())
        .collect()
}

#[prebindgen]
pub fn labelled_storage_put_opt(s: &mut LabelledStorage, p: Option<LabelledPayload>) -> bool {
    if let Some(payload) = p {
        s.push(payload);
        true
    } else {
        false
    }
}
