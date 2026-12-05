use crate::org::apache::commons::lang3::function::*;
use java::lang::*;
use java::util::function::DoubleBinaryOperator;

/// A functional interface like {@link DoubleBinaryOperator} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableDoubleBinaryOperator<E: Throwable> {
	/// Applies this operator to the given operands.
	/// @param left the first operand
	/// @param right the second operand
	/// @return the operator result
	/// @throws E if the operation fails
	fn apply_as_double(&self, left: f64, right: f64) -> f64;
}