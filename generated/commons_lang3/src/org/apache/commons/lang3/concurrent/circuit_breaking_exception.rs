/// An exception class used for reporting runtime error conditions related to
/// circuit breakers.
/// @since 3.5
pub struct CircuitBreakingException {
	base: java::lang::RuntimeException,
}

impl CircuitBreakingException {
	const serialVersionUID: i64 = 1408176654686913340;

	pub fn new() -> crate::org::apache::commons::lang3::concurrent::circuit_breaking_exception::CircuitBreakingException {}

	pub fn new(message: &java::lang::String) -> crate::org::apache::commons::lang3::concurrent::circuit_breaking_exception::CircuitBreakingException {
		RuntimeException::new(message);
	}

	pub fn new(message: &java::lang::String, cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::concurrent::circuit_breaking_exception::CircuitBreakingException {
		RuntimeException::new(message, cause);
	}

	pub fn new(cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::concurrent::circuit_breaking_exception::CircuitBreakingException {
		RuntimeException::new(cause);
	}
}

impl java::io::Serializable for CircuitBreakingException {}