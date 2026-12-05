use crate::org::apache::commons::lang3::function::*;
use java::lang::*;
use java::util::function::BooleanSupplier;

/// A functional interface like {@link BooleanSupplier} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableBooleanSupplier<E: Throwable> {
	/// Supplies a boolean.
	/// @return a result
	/// @throws E if the supplier fails
	fn get_as_boolean(&self) -> bool;
}