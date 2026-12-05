use crate::org::apache::commons::lang3::function::*;
use java::lang::*;
use java::util::function::IntSupplier;

/// A functional interface like {@link IntSupplier} but for {@code short} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.12.0
pub trait FailableShortSupplier<E: Throwable> {
	/// Supplies an int.
	/// @return a result
	/// @throws E if the supplier fails
	fn get_as_short(&self) -> i16;
}