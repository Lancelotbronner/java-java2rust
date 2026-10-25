use java::util::Objects;
use java::util::function::LongUnaryOperator;

/// A functional interface like {@link LongUnaryOperator} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableLongUnaryOperator<E: /* Java */ java::lang::Throwable /**/> {
	/// Returns a unary operator that always returns its input argument.
	/// @param <E> The kind of thrown exception or error.
	/// @return a unary operator that always returns its input argument
	fn identity<E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_long_unary_operator::FailableLongUnaryOperator {
		return |t| t;
	}

	/// Gets the NOP singleton.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_long_unary_operator::FailableLongUnaryOperator {
		return self.NOP;
	}

	/// Returns a composed {@link FailableDoubleUnaryOperator} like {@link LongUnaryOperator#andThen(LongUnaryOperator)}.
	/// @param after the operator to apply after this one.
	/// @return a composed {@link FailableLongUnaryOperator} like {@link LongUnaryOperator#andThen(LongUnaryOperator)}.
	/// @throws NullPointerException if after is null.
	/// @see #compose(FailableLongUnaryOperator)
	fn and_then(&self, after: &org::apache::commons::lang3::function::failable_long_unary_operator::FailableLongUnaryOperator) -> org::apache::commons::lang3::function::failable_long_unary_operator::FailableLongUnaryOperator {
		Objects::requireNonNull(after);
		return |/* final */ t: i64| after.apply_as_long(&self.apply_as_long(t));
	}

	/// Applies this operator to the given operand.
	/// @param operand the operand
	/// @return the operator result
	/// @throws E Thrown when a consumer fails.
	fn apply_as_long(&self, operand: i64) -> i64;

	/// Returns a composed {@link FailableLongUnaryOperator} like {@link LongUnaryOperator#compose(LongUnaryOperator)}.
	/// @param before the operator to apply before this one.
	/// @return a composed {@link FailableLongUnaryOperator} like {@link LongUnaryOperator#compose(LongUnaryOperator)}.
	/// @throws NullPointerException if before is null.
	/// @see #andThen(FailableLongUnaryOperator)
	fn compose(&self, before: &org::apache::commons::lang3::function::failable_long_unary_operator::FailableLongUnaryOperator) -> org::apache::commons::lang3::function::failable_long_unary_operator::FailableLongUnaryOperator {
		Objects::requireNonNull(before);
		return |/* final */ v: i64| self.apply_as_long(&before.apply_as_long(v)?)?;
	}
}