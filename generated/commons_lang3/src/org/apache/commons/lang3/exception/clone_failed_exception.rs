/// Exception thrown when a clone cannot be created. In contrast to
/// {@link CloneNotSupportedException} this is a {@link RuntimeException}.
/// @since 3.0
pub struct CloneFailedException {
	base: java::lang::RuntimeException,
}

impl CloneFailedException {
	const serialVersionUID: i64 = 20091223;

	pub fn new(message: &java::lang::String) -> crate::org::apache::commons::lang3::exception::clone_failed_exception::CloneFailedException {
		let mut self_ = CloneFailedException {
			base: RuntimeException::new(message),
		};
		self_
	}

	pub fn new(message: &java::lang::String, cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::exception::clone_failed_exception::CloneFailedException {
		let mut self_ = CloneFailedException {
			base: RuntimeException::new(message, cause),
		};
		self_
	}

	pub fn new(cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::exception::clone_failed_exception::CloneFailedException {
		let mut self_ = CloneFailedException {
			base: RuntimeException::new(cause),
		};
		self_
	}
}

impl java::io::Serializable for CloneFailedException {}