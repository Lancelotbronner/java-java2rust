use crate::org::apache::commons::lang3::reflect::*;
use java::lang::reflect::Type;

/// Generalization of "has a type."
/// @param <T> the type
/// @see TypeLiteral
/// @since 3.2
pub trait Typed<T> {
	/// Gets the {@link Type} represented by this entity.
	/// @return Type
	fn get_type(&self) -> Type;
}