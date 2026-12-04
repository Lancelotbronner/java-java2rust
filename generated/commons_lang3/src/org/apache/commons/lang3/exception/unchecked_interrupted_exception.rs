/// Unchecked {@link InterruptedException}.
/// @since 3.13.0
pub struct UncheckedInterruptedException {
	base: crate::org::apache::commons::lang3::exception::unchecked_exception::UncheckedException,
}

impl UncheckedInterruptedException {
	const serialVersionUID: i64 = 1;

	pub fn new(cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::exception::unchecked_interrupted_exception::UncheckedInterruptedException {
		UncheckedInterruptedException {
			base: UncheckedException::new(cause),
		}
	}
}

impl java::io::Serializable for UncheckedInterruptedException {}