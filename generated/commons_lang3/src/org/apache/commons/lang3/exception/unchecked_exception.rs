use crate::org::apache::commons::lang3::exception::*;
use java::lang::*;

/// Abstracts the concept of wrapping a checked exception as unchecked.
/// <p>
/// Subclasses should only be used to wrap checked exception.
/// </p>
/// @since 3.13.0
pub struct UncheckedException {
	base: RuntimeException,
}

impl UncheckedException {
	const serialVersionUID: i64 = 1;

	pub fn new(cause: &Throwable) -> UncheckedException {
		UncheckedException {
			base: RuntimeException::new(cause),
		}
	}
}

impl java::io::Serializable for UncheckedException {}