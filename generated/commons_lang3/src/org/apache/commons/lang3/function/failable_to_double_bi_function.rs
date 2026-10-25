use java::util::function::ToDoubleBiFunction;

/// A functional interface like {@link ToDoubleBiFunction} that declares a {@link Throwable}.
/// @param <T> the type of the first argument to the function
/// @param <U> the type of the second argument to the function
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableToDoubleBiFunction<T, U, E: /* Java */ java::lang::Throwable /**/> {
	/// Gets the NOP singleton.
	/// @param <T> the type of the first argument to the function
	/// @param <U> the type of the second argument to the function
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<T, U, E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_to_double_bi_function::FailableToDoubleBiFunction {
		return self.NOP;
	}

	/// Applies this function to the given arguments.
	/// @param t the first function argument
	/// @param u the second function argument
	/// @return the function result
	/// @throws E Thrown when the function fails.
	fn apply_as_double(&self, t: T, u: U) -> f64;
}