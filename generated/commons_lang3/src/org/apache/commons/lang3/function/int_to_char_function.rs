use crate::org::apache::commons::lang3::function::*;
use java::util::function::Function;

/// Represents a function that accepts an int-valued argument and produces a char-valued result. This is the {@code int}-to-{@code char} primitive specialization
/// for {@link Function}.
/// <p>
/// This is a <a href="package-summary.html">functional interface</a> whose functional method is {@link #applyAsChar(int)}.
/// </p>
/// @see Function
/// @since 3.13.0
pub trait IntToCharFunction {
	/// Applies this function to the given argument.
	/// @param value the function argument.
	/// @return the function result.
	fn apply_as_char(&self, value: i32) -> u16;
}