payload!(
    #[prebindgen]
    Payload
);

#[prebindgen]
pub fn string_new(s: &str) -> String {
    s.to_owned()
}

#[prebindgen]
pub fn string_matches(s: &String, expected: &str) -> bool {
    s == expected
}
