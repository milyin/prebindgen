// Appended only in the checked build. Verify both contents and drop order.
impl Drop for Token {
    fn drop(&mut self) {
        eprintln!("plain drop {}", self.value);
    }
}
impl Drop for TokenGc {
    fn drop(&mut self) {
        eprintln!("managed drop {}", self.value);
    }
}
