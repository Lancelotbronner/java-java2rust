/// Abstracts the concept of wrapping a checked exception as unchecked.
/// <p>
/// Subclasses should only be used to wrap checked exception.
/// </p>
/// @since 3.13.0
pub struct UncheckedException {
	base: java::lang::RuntimeException,
}

impl UncheckedException {
	const serialVersionUID: i64 = 1;

	pub fn new(cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::exception::unchecked_exception::UncheckedException {
		let mut self_ = UncheckedException {
			base: RuntimeException::new(cause),
		};
		self_
	}
}

impl java::io::Serializable for UncheckedException {}