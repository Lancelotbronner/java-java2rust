use java::util::concurrent::ExecutionException;
use crate::org::apache::commons::lang3::exception::unchecked_exception::UncheckedException;

/// Unchecked {@link ExecutionException}.
/// @since 3.13.0
pub struct UncheckedExecutionException {
	base: crate::org::apache::commons::lang3::exception::unchecked_exception::UncheckedException,
}

impl UncheckedExecutionException {
	const serialVersionUID: i64 = 1;

	pub fn new(cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::concurrent::unchecked_execution_exception::UncheckedExecutionException {
		let mut self_ = UncheckedExecutionException {
			base: UncheckedException::new(cause),
		};
		self_
	}
}

impl java::io::Serializable for UncheckedExecutionException {}