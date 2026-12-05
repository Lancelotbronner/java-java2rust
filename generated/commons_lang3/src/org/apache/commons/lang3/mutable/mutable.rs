use crate::org::apache::commons::lang3::mutable::*;
use java::util::function::Supplier;

/// Provides mutable access to a value.
/// <p>
/// {@link Mutable} is used as a generic interface to the implementations in this package.
/// </p>
/// <p>
/// A typical use case would be to enable a primitive or string to be passed to a method and allow that method to effectively change the value of the
/// primitive/object. Another use case is to store a frequently changing primitive in a collection (for example a total in a map) without needing to create new
/// Integer/Long wrapper objects.
/// </p>
/// @param <T> the type to wrap.
/// @since 2.1
pub trait Mutable: Supplier<T> {
	/// Gets the value of this mutable.
	/// @return the stored value.
	/// @since 3.18.0
	fn get(&self) -> T {
		return self.get_value();
	}

	/// Gets the value of this mutable.
	/// @return the stored value.
	/// @deprecated Use {@link #get()}.
	fn get_value(&self) -> T;

	/// Sets the value of this mutable.
	/// @param value the value to store.
	/// @throws NullPointerException if the object is null and null is invalid.
	/// @throws ClassCastException   if the type is invalid.
	fn set_value(&self, value: T);
}