// Appended only to the benchmark copy of labelled_storage.rs.
mod handlers {
    use super::LabelledPayload;

    pub struct Item(pub(super) Box<dyn Fn(&LabelledPayload) + Send + Sync>);
    pub struct Batch(pub(super) Box<dyn Fn(&[LabelledPayload]) + Send + Sync>);
}

#[prebindgen]
pub type LabelledHandler = handlers::Item;
#[prebindgen]
pub type LabelledVecHandler = handlers::Batch;

#[prebindgen]
pub fn labelled_handler_new(
    f: impl Fn(&LabelledPayload) + Send + Sync + 'static,
) -> LabelledHandler {
    handlers::Item(Box::new(f))
}

#[prebindgen]
pub fn labelled_vec_handler_new(
    f: impl Fn(&[LabelledPayload]) + Send + Sync + 'static,
) -> LabelledVecHandler {
    handlers::Batch(Box::new(f))
}

#[prebindgen]
pub fn labelled_storage_callback(s: &LabelledStorage, handler: &LabelledHandler) {
    for payload in s {
        (handler.0)(payload);
    }
}

#[prebindgen]
pub fn labelled_storage_callback_vec(s: &LabelledStorage, handler: &LabelledVecHandler) {
    (handler.0)(s);
}
