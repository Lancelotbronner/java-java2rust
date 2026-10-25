use java::util::function::IntToLongFunction;

/// A functional interface like {@link IntToLongFunction} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableIntToLongFunction<E: /* Java */ java::lang::Throwable /**/> {
	/// Gets the NOP singleton.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_int_to_long_function::FailableIntToLongFunction {
		return self.NOP;
	}

	/// Applies this function to the given argument.
	/// @param value the function argument
	/// @return the function result
	/// @throws E Thrown when the function fails.
	fn apply_as_long(&self, value: i32) -> i64;
}