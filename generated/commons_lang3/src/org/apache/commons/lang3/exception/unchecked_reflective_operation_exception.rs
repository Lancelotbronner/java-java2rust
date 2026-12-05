use crate::org::apache::commons::lang3::exception::*;
use java::lang::*;

/// Unchecked {@link ReflectiveOperationException}.
/// @since 3.13.0
pub struct UncheckedReflectiveOperationException {
	base: UncheckedException,
}

impl UncheckedReflectiveOperationException {
	const serialVersionUID: i64 = 1;

	pub fn new(cause: &Throwable) -> UncheckedReflectiveOperationException {
		UncheckedReflectiveOperationException {
			base: UncheckedException::new(cause),
		}
	}
}

impl java::io::Serializable for UncheckedReflectiveOperationException {}