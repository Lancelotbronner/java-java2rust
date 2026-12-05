use crate::org::apache::commons::lang3::function::*;
use java::lang::*;
use java::util::function::LongBinaryOperator;

/// A functional interface like {@link LongBinaryOperator} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableLongBinaryOperator<E: Throwable> {
	/// Applies this operator to the given operands.
	/// @param left the first operand
	/// @param right the second operand
	/// @return the operator result
	/// @throws E if the operation fails
	fn apply_as_long(&self, left: i64, right: i64) -> i64;
}