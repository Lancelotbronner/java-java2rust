use crate::org::apache::commons::lang3::function::*;
use java::util::function::BiFunction;

/// A function that accepts two arguments and produces a boolean result. This is the {@code boolean}-producing primitive
/// specialization for {@link BiFunction}.
/// @param <T> the type of the first argument to the function.
/// @param <U> the type of the second argument to the function.
/// @see BiFunction
/// @since 3.12.0
pub trait ToBooleanBiFunction<T, U> {
	/// Applies this function to the given arguments.
	/// @param t the first function argument.
	/// @param u the second function argument.
	/// @return the function result.
	fn apply_as_boolean(&self, t: T, u: U) -> bool;
}