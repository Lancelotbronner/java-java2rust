/// Unchecked {@link ReflectiveOperationException}.
/// @since 3.13.0
pub struct UncheckedReflectiveOperationException {
	base: crate::org::apache::commons::lang3::exception::unchecked_exception::UncheckedException,
}

impl UncheckedReflectiveOperationException {
	const serialVersionUID: i64 = 1;

	pub fn new(cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::exception::unchecked_reflective_operation_exception::UncheckedReflectiveOperationException {
		let mut self_ = UncheckedReflectiveOperationException {
			base: UncheckedException::new(cause),
		};
		self_
	}
}

impl java::io::Serializable for UncheckedReflectiveOperationException {}