/// Copies the value behind a reference: the read of an owned getter-trait return and of
/// `CopyField`.
///
/// See [`#[cgp_auto_getter]`](https://contextgeneric.dev/docs/reference/macros/cgp_auto_getter).
#[inline(always)]
pub fn copy_value<T: Copy>(value: &T) -> T {
    *value
}
