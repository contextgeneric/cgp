/// Copies the value behind a reference: the read of an owned getter-trait return and of
/// `CopyField`.
#[inline(always)]
pub fn copy_value<T: Copy>(value: &T) -> T {
    *value
}
