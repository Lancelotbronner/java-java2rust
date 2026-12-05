use crate::org::apache::commons::lang3::exception::*;
use java::lang::*;

/// Exception thrown when a clone cannot be created. In contrast to
/// {@link CloneNotSupportedException} this is a {@link RuntimeException}.
/// @since 3.0
pub struct CloneFailedException {
	base: RuntimeException,
}

impl CloneFailedException {
	const serialVersionUID: i64 = 20091223;

	pub fn new(message: &String) -> CloneFailedException {
		CloneFailedException {
			base: RuntimeException::new(message),
		}
	}

	pub fn new(message: &String, cause: &Throwable) -> CloneFailedException {
		CloneFailedException {
			base: RuntimeException::new(message, cause),
		}
	}

	pub fn new(cause: &Throwable) -> CloneFailedException {
		CloneFailedException {
			base: RuntimeException::new(cause),
		}
	}
}

impl java::io::Serializable for CloneFailedException {}