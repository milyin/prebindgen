use prebindgen_runtime::boundary;
use std::sync::Mutex;

static EVENTS: Mutex<Vec<(&str, bool)>> = Mutex::new(Vec::new());

struct Mark(&'static str);

impl Drop for Mark {
    fn drop(&mut self) {
        EVENTS.lock().unwrap().push((self.0, std::thread::panicking()));
    }
}

#[test]
fn unwind_and_resume() {
    assert_eq!(boundary(|| Ok(42)), Ok(42));
    let message = String::from("invalid input");
    let original = message.as_ptr();
    let error = boundary::<()>(|| Err(message)).unwrap_err();
    assert_eq!(error, "invalid input");
    assert_eq!(error.as_ptr(), original);

    let result = boundary::<()>(|| {
        let _local = Mark("body");
        std::panic::panic_any(Mark("payload"))
    });
    assert_eq!(result.unwrap_err(), "Rust operation panicked");
    assert_eq!(*EVENTS.lock().unwrap(), [("body", true), ("payload", false)]);
    assert_eq!(boundary(|| Ok(43)), Ok(43));
    assert_eq!(EVENTS.lock().unwrap().len(), 2);
}
