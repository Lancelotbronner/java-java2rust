use crate::org::apache::commons::lang3::concurrent::*;
use java::lang::*;
use java::util::concurrent::TimeoutException;
use crate::org::apache::commons::lang3::exception::unchecked_exception::UncheckedException;

/// Unchecked {@link TimeoutException}.
/// @since 3.13.0
pub struct UncheckedTimeoutException {
	base: UncheckedException,
}

impl UncheckedTimeoutException {
	const serialVersionUID: i64 = 1;

	pub fn new(cause: &Throwable) -> UncheckedTimeoutException {
		UncheckedTimeoutException {
			base: UncheckedException::new(cause),
		}
	}
}

impl java::io::Serializable for UncheckedTimeoutException {}