use crate::org::apache::commons::lang3::exception::*;
use java::lang::*;

/// Unchecked {@link IllegalAccessException}.
/// @since 3.13.0
pub struct UncheckedIllegalAccessException {
	base: UncheckedReflectiveOperationException,
}

impl UncheckedIllegalAccessException {
	const serialVersionUID: i64 = 1;

	pub fn new(cause: &Throwable) -> UncheckedIllegalAccessException {
		UncheckedIllegalAccessException {
			base: UncheckedReflectiveOperationException::new(cause),
		}
	}
}

impl java::io::Serializable for UncheckedIllegalAccessException {}