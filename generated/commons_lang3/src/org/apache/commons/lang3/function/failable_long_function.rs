use java::util::function::LongFunction;

/// A functional interface like {@link LongFunction} that declares a {@link Throwable}.
/// @param <R> Return type.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableLongFunction<R, E: /* Java */ java::lang::Throwable /**/> {
	/// Gets the NOP singleton.
	/// @param <R> Return type.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<R, E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_long_function::FailableLongFunction {
		return self.NOP;
	}

	/// Applies this function.
	/// @param input the input for the function
	/// @return the result of the function
	/// @throws E Thrown when the function fails.
	fn apply(&self, input: i64) -> R;
}