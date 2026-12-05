use crate::org::apache::commons::lang3::function::*;
use java::lang::*;
use java::util::function::IntSupplier;

/// A functional interface like {@link IntSupplier}, but for a byte, that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.19
pub trait FailableByteSupplier<E: Throwable> {
	/// Supplies a byte.
	/// @return a result
	/// @throws E if the supplier fails
	fn get_as_byte(&self) -> i8;
}