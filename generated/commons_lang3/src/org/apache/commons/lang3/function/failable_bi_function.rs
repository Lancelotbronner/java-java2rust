use java::util::Objects;
use java::util::function::BiFunction;
use java::util::function::Function;

/// A functional interface like {@link BiFunction} that declares a {@link Throwable}.
/// @param <T> Input type 1.
/// @param <U> Input type 2.
/// @param <R> Return type.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableBiFunction<T, U, R, E: /* Java */ java::lang::Throwable /**/> {
	/// Gets the NOP singleton.
	/// @param <T> Consumed type 1.
	/// @param <U> Consumed type 2.
	/// @param <R> Return type.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<T, U, R, E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_bi_function::FailableBiFunction {
		return self.NOP;
	}

	/// Returns a composed {@link FailableBiFunction} that like {@link BiFunction#andThen(Function)}.
	/// @param <V> the output type of the {@code after} function, and of the composed function.
	/// @param after the operation to perform after this one.
	/// @return a composed {@link FailableBiFunction} that like {@link BiFunction#andThen(Function)}.
	/// @throws NullPointerException when {@code after} is null.
	fn and_then<V>(&self, after: &org::apache::commons::lang3::function::failable_function::FailableFunction) -> org::apache::commons::lang3::function::failable_bi_function::FailableBiFunction {
		Objects::requireNonNull(after);
		return |/* final */ t: &T, /* final */ u: &U| after.apply(&self.apply(t, u));
	}

	/// Applies this function.
	/// @param input1 the first input for the function
	/// @param input2 the second input for the function
	/// @return the result of the function
	/// @throws E Thrown when the function fails.
	fn apply(&self, input1: T, input2: U) -> R;
}