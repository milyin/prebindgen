//! The five-field 0.5.1 storage case for C and JNI. Keep the four-field Payload
//! shared by the C layout checks and the callback examples unchanged.
use prebindgen_proc_macro::prebindgen;
use std::mem::MaybeUninit;

#[prebindgen]
#[repr(C)]
#[derive(Clone)]
pub struct LabelledPayload {
    pub id: i64,
    pub seq: i32,
    pub value: f64,
    pub flag: bool,
    pub label: Option<Box<String>>,
}

/// UTF-8 byte length, or None when the label is absent.
#[prebindgen]
pub fn labelled_payload_label_len(p: &LabelledPayload) -> Option<i64> {
    p.label.as_ref().map(|s| s.len() as i64)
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

/// Store an independent copy before advancing the caller's sequence.
#[prebindgen]
pub fn labelled_storage_put_by_read_and_update(
    s: &mut LabelledStorage,
    payload: &mut LabelledPayload,
) {
    labelled_storage_put_by_read(s, payload);
    payload.seq += 1;
}

#[prebindgen]
pub fn labelled_storage_put_slice(s: &mut LabelledStorage, payloads: &[LabelledPayload]) {
    *s = payloads.to_vec();
}

#[prebindgen]
#[inline]
pub fn labelled_storage_get(s: &LabelledStorage) -> Option<LabelledPayload> {
    s.first().cloned()
}

/// Replace a live record, dropping its old label only on success.
#[prebindgen]
pub fn labelled_storage_get_into_init(s: &LabelledStorage, slot: &mut LabelledPayload) -> bool {
    let Some(payload) = labelled_storage_get(s) else {
        return false;
    };
    *slot = payload;
    true
}

/// Initialize a vacant slot without reading it. On failure it remains vacant.
#[prebindgen]
pub fn labelled_storage_get_into_uninit(
    s: &LabelledStorage,
    slot: &mut MaybeUninit<LabelledPayload>,
) -> bool {
    let Some(payload) = labelled_storage_get(s) else {
        return false;
    };
    slot.write(payload);
    true
}

#[prebindgen]
#[inline]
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

#[prebindgen]
pub type LabelledPayloadHandler = Box<dyn Fn(&LabelledPayload) + Send + Sync>;

#[prebindgen]
pub fn labelled_payload_handler_new(
    f: impl Fn(&LabelledPayload) + Send + Sync + 'static,
) -> LabelledPayloadHandler {
    Box::new(f)
}

#[prebindgen]
pub fn labelled_storage_callback(s: &LabelledStorage, handler: &LabelledPayloadHandler) {
    for payload in s {
        handler(payload);
    }
}

#[prebindgen]
pub type LabelledPayloadVecHandler = Box<dyn Fn(&[LabelledPayload]) + Send + Sync>;

#[prebindgen]
pub fn labelled_payload_vec_handler_new(
    f: impl Fn(&[LabelledPayload]) + Send + Sync + 'static,
) -> LabelledPayloadVecHandler {
    Box::new(f)
}

/// Deliver the entire borrowed slice once, even when storage is empty.
#[prebindgen]
pub fn labelled_storage_callback_vec(s: &LabelledStorage, handler: &LabelledPayloadVecHandler) {
    handler(s);
}
