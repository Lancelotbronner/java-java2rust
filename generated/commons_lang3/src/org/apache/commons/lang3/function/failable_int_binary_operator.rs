use crate::org::apache::commons::lang3::function::*;
use java::lang::*;
use java::util::function::IntBinaryOperator;

/// A functional interface like {@link IntBinaryOperator} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableIntBinaryOperator<E: Throwable> {
	/// Applies this operator to the given operands.
	/// @param left the first operand
	/// @param right the second operand
	/// @return the operator result
	/// @throws E if the operation fails
	fn apply_as_int(&self, left: i32, right: i32) -> i32;
}