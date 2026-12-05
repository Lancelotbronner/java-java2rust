use crate::org::apache::commons::lang3::function::*;
use java::lang::*;
use java::util::function::IntSupplier;

/// A functional interface like {@link IntSupplier} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableIntSupplier<E: Throwable> {
	/// Supplies an int.
	/// @return a result
	/// @throws E if the supplier fails
	fn get_as_int(&self) -> i32;
}