payload!(PayloadImpl);

#[prebindgen]
pub type Payload = PayloadImpl;

#[prebindgen]
pub type Label = String;

#[prebindgen]
pub fn string_new(s: &str) -> Label {
    s.to_owned()
}

#[prebindgen]
pub fn string_matches(s: &Label, expected: &str) -> bool {
    s == expected
}

#[prebindgen]
pub fn take(id: i64, seq: i32, value: f64, flag: bool, label: Option<Label>) -> Payload {
    Payload {
        id,
        seq,
        value,
        flag,
        label: label.map(Box::new),
    }
}

#[prebindgen]
pub fn borrow(id: i64, seq: i32, value: f64, flag: bool, label: Option<&Label>) -> Payload {
    take(id, seq, value, flag, label.cloned())
}

#[prebindgen]
pub struct Fields {
    pub id: i64,
    pub seq: i32,
    pub value: f64,
    pub flag: bool,
    pub label: Option<Label>,
}

#[prebindgen]
pub fn unpack(p: Payload) -> Fields {
    Fields {
        id: p.id,
        seq: p.seq,
        value: p.value,
        flag: p.flag,
        label: p.label.map(|v| *v),
    }
}
