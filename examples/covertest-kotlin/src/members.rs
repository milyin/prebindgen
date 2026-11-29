//! Standalone source for testing Kotlin instance methods and companion factories.
pub type Key = String;

pub fn key_new(text: String) -> Key {
    text
}

pub fn key_as_str(key: &Key) -> &str {
    key.as_str()
}

pub fn key_append(key: &mut Key, suffix: String) {
    key.push_str(&suffix);
}

pub fn key_consume(key: Key) -> usize {
    key.len()
}

pub struct MemberRow {
    pub io: i64,
    pub tag: [u8; 2],
}

pub fn row_new(value: i64, tag: [u8; 2]) -> MemberRow {
    MemberRow { io: value, tag }
}

pub fn row_offset(offset: i64, row: &MemberRow) -> i64 {
    offset + row.io
}

pub fn parse_member_value(text: String) -> i64 {
    text.parse().expect("valid fixture number")
}
