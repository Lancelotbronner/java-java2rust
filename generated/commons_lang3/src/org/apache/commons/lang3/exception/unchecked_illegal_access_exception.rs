/// Unchecked {@link IllegalAccessException}.
/// @since 3.13.0
pub struct UncheckedIllegalAccessException {
	base: crate::org::apache::commons::lang3::exception::unchecked_reflective_operation_exception::UncheckedReflectiveOperationException,
}

impl UncheckedIllegalAccessException {
	const serialVersionUID: i64 = 1;

	pub fn new(cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::exception::unchecked_illegal_access_exception::UncheckedIllegalAccessException {
		let mut self_ = UncheckedIllegalAccessException {
			base: UncheckedReflectiveOperationException::new(cause),
		};
		self_
	}
}

impl java::io::Serializable for UncheckedIllegalAccessException {}