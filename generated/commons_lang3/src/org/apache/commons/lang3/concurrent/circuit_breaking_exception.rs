use crate::org::apache::commons::lang3::concurrent::*;
use java::lang::*;

/// An exception class used for reporting runtime error conditions related to
/// circuit breakers.
/// @since 3.5
pub struct CircuitBreakingException {
	base: RuntimeException,
}

impl CircuitBreakingException {
	const serialVersionUID: i64 = 1408176654686913340;

	pub fn new() -> CircuitBreakingException {
		CircuitBreakingException {
			base: RuntimeException::new(),
		}
	}

	pub fn new(message: &String) -> CircuitBreakingException {
		CircuitBreakingException {
			base: RuntimeException::new(message),
		}
	}

	pub fn new(message: &String, cause: &Throwable) -> CircuitBreakingException {
		CircuitBreakingException {
			base: RuntimeException::new(message, cause),
		}
	}

	pub fn new(cause: &Throwable) -> CircuitBreakingException {
		CircuitBreakingException {
			base: RuntimeException::new(cause),
		}
	}
}

impl java::io::Serializable for CircuitBreakingException {}