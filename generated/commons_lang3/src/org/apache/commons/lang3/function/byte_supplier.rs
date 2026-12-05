use crate::org::apache::commons::lang3::function::*;
use java::util::function::IntSupplier;

/// A functional interface like {@link IntSupplier}, but for a byte.
/// @since 3.19
pub trait ByteSupplier {
	/// Supplies a byte.
	/// @return a result.
	fn get_as_byte(&self) -> i8;
}