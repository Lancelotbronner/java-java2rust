use java::util::function::LongToIntFunction;

/// A functional interface like {@link LongToIntFunction} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableLongToIntFunction<E: /* Java */ java::lang::Throwable /**/> {
	/// Gets the NOP singleton.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_long_to_int_function::FailableLongToIntFunction {
		return self.NOP;
	}

	/// Applies this function to the given argument.
	/// @param value the function argument
	/// @return the function result
	/// @throws E Thrown when the function fails.
	fn apply_as_int(&self, value: i64) -> i32;
}