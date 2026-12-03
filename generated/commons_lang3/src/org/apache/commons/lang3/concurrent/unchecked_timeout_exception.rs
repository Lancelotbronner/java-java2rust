use java::util::concurrent::TimeoutException;
use crate::org::apache::commons::lang3::exception::unchecked_exception::UncheckedException;

/// Unchecked {@link TimeoutException}.
/// @since 3.13.0
pub struct UncheckedTimeoutException {
	base: crate::org::apache::commons::lang3::exception::unchecked_exception::UncheckedException,
}

impl UncheckedTimeoutException {
	const serialVersionUID: i64 = 1;

	pub fn new(cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::concurrent::unchecked_timeout_exception::UncheckedTimeoutException {
		let mut self_ = UncheckedTimeoutException {
			base: UncheckedException::new(cause),
		};
		self_
	}
}

impl java::io::Serializable for UncheckedTimeoutException {}