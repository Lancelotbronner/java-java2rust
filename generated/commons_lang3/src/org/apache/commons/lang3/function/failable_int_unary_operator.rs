use java::util::Objects;
use java::util::function::IntUnaryOperator;

/// A functional interface like {@link IntUnaryOperator} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableIntUnaryOperator<E: /* Java */ java::lang::Throwable /**/> {
	/// Returns a unary operator that always returns its input argument.
	/// @param <E> The kind of thrown exception or error.
	/// @return a unary operator that always returns its input argument
	fn identity<E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_int_unary_operator::FailableIntUnaryOperator {
		return |t| t;
	}

	/// Gets the NOP singleton.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_int_unary_operator::FailableIntUnaryOperator {
		return self.NOP;
	}

	/// Returns a composed {@link FailableDoubleUnaryOperator} like {@link IntUnaryOperator#andThen(IntUnaryOperator)}.
	/// @param after the operator to apply after this one.
	/// @return a composed {@link FailableIntUnaryOperator} like {@link IntUnaryOperator#andThen(IntUnaryOperator)}.
	/// @throws NullPointerException if after is null.
	/// @see #compose(FailableIntUnaryOperator)
	fn and_then(&self, after: &org::apache::commons::lang3::function::failable_int_unary_operator::FailableIntUnaryOperator) -> org::apache::commons::lang3::function::failable_int_unary_operator::FailableIntUnaryOperator {
		Objects::requireNonNull(after);
		return |/* final */ t: i32| after.apply_as_int(&self.apply_as_int(t));
	}

	/// Applies this operator to the given operand.
	/// @param operand the operand
	/// @return the operator result
	/// @throws E Thrown when a consumer fails.
	fn apply_as_int(&self, operand: i32) -> i32;

	/// Returns a composed {@link FailableIntUnaryOperator} like {@link IntUnaryOperator#compose(IntUnaryOperator)}.
	/// @param before the operator to apply before this one.
	/// @return a composed {@link FailableIntUnaryOperator} like {@link IntUnaryOperator#compose(IntUnaryOperator)}.
	/// @throws NullPointerException if before is null.
	/// @see #andThen(FailableIntUnaryOperator)
	fn compose(&self, before: &org::apache::commons::lang3::function::failable_int_unary_operator::FailableIntUnaryOperator) -> org::apache::commons::lang3::function::failable_int_unary_operator::FailableIntUnaryOperator {
		Objects::requireNonNull(before);
		return |/* final */ v: i32| self.apply_as_int(&before.apply_as_int(v)?)?;
	}
}