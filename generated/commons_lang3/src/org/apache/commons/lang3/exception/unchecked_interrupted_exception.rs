use crate::org::apache::commons::lang3::exception::*;
use java::lang::*;

/// Unchecked {@link InterruptedException}.
/// @since 3.13.0
pub struct UncheckedInterruptedException {
	base: UncheckedException,
}

impl UncheckedInterruptedException {
	const serialVersionUID: i64 = 1;

	pub fn new(cause: &Throwable) -> UncheckedInterruptedException {
		UncheckedInterruptedException {
			base: UncheckedException::new(cause),
		}
	}
}

impl java::io::Serializable for UncheckedInterruptedException {}