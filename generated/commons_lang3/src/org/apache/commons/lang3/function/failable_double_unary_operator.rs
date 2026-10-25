use java::util::Objects;
use java::util::function::DoubleUnaryOperator;

/// A functional interface like {@link DoubleUnaryOperator} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableDoubleUnaryOperator<E: /* Java */ java::lang::Throwable /**/> {
	/// Returns a unary operator that always returns its input argument.
	/// @param <E> The kind of thrown exception or error.
	/// @return a unary operator that always returns its input argument
	fn identity<E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_double_unary_operator::FailableDoubleUnaryOperator {
		return |t| t;
	}

	/// Gets the NOP singleton.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_double_unary_operator::FailableDoubleUnaryOperator {
		return self.NOP;
	}

	/// Returns a composed {@link FailableDoubleUnaryOperator} like
	/// {@link DoubleUnaryOperator#andThen(DoubleUnaryOperator)}.
	/// @param after the operator to apply after this one.
	/// @return a composed {@link FailableDoubleUnaryOperator} like
	/// {@link DoubleUnaryOperator#andThen(DoubleUnaryOperator)}.
	/// @throws NullPointerException if after is null.
	/// @see #compose(FailableDoubleUnaryOperator)
	fn and_then(&self, after: &org::apache::commons::lang3::function::failable_double_unary_operator::FailableDoubleUnaryOperator) -> org::apache::commons::lang3::function::failable_double_unary_operator::FailableDoubleUnaryOperator {
		Objects::requireNonNull(after);
		return |/* final */ t: f64| after.apply_as_double(&self.apply_as_double(t));
	}

	/// Applies this operator to the given operand.
	/// @param operand the operand
	/// @return the operator result
	/// @throws E Thrown when a consumer fails.
	fn apply_as_double(&self, operand: f64) -> f64;

	/// Returns a composed {@link FailableDoubleUnaryOperator} like
	/// {@link DoubleUnaryOperator#compose(DoubleUnaryOperator)}.
	/// @param before the operator to apply before this one.
	/// @return a composed {@link FailableDoubleUnaryOperator} like
	/// {@link DoubleUnaryOperator#compose(DoubleUnaryOperator)}.
	/// @throws NullPointerException if before is null.
	/// @see #andThen(FailableDoubleUnaryOperator)
	fn compose(&self, before: &org::apache::commons::lang3::function::failable_double_unary_operator::FailableDoubleUnaryOperator) -> org::apache::commons::lang3::function::failable_double_unary_operator::FailableDoubleUnaryOperator {
		Objects::requireNonNull(before);
		return |/* final */ v: f64| self.apply_as_double(&before.apply_as_double(v)?)?;
	}
}