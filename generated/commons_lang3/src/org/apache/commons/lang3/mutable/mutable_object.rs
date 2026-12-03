use java::io::Serializable;
use java::util::Objects;
use java::util::concurrent::atomic::AtomicReference;

/// A mutable {@link Object} wrapper.
/// <p>
/// This class was created before the introduction of the the {@link java.util.concurrent.atomic} package and the {@link AtomicReference} class.
/// </p>
/// @param <T> the type to set and get.
/// @see AtomicReference
/// @since 2.1
pub struct MutableObject<T> {
	value: T,
}

impl<T> MutableObject {
	const serialVersionUID: i64 = 86241875189;

	pub fn new() -> crate::org::apache::commons::lang3::mutable::mutable_object::MutableObject {
		let mut self_ = MutableObject {
			value: null,
		};
		self_
	}

	pub fn new(value: T) -> crate::org::apache::commons::lang3::mutable::mutable_object::MutableObject {
		let mut self_ = MutableObject {
			value: null,
		};

		self_.value = value;
		self_
	}

	/// Compares this object against the specified object. The result is {@code true} if and only if the argument
	/// is not {@code null} and is a {@link MutableObject} object that contains the same {@link T}
	/// value as this object.
	/// @param obj  the object to compare with, {@code null} returns {@code false}.
	/// @return  {@code true} if the objects are the same;
	/// {@code true} if the objects have equivalent {@code value} fields;
	/// {@code false} otherwise.
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if obj == null {
			return false;
		}
		if self == obj {
			return true;
		}
		if self.getClass() == obj.getClass() {
			/* final */ let that: MutableObject<?> = obj as MutableObject<?>;
			return Objects::equals(self.value, that.value);
		}
		return false;
	}

	/// Gets the value.
	/// @return the value, may be null.
	/// @deprecated Use {@link #get()}.
	pub fn get_value(&self) -> T {
		return self.value;
	}

	/// Returns the value's hash code or {@code 0} if the value is {@code null}.
	/// @return the value's hash code or {@code 0} if the value is {@code null}.
	pub fn hash_code(&self) -> i32 {
		return Objects::hashCode(self.value);
	}

	/// Sets the value.
	/// @param value  the value to set.
	pub fn set_value(&mut self, value: T) {
		self.value = value;
	}

	/// Returns the String value of this mutable.
	/// @return the mutable value as a string.
	pub fn to_string(&self) -> java::lang::String {
		return Objects::toString(self.value);
	}
}

impl<T> crate::org::apache::commons::lang3::mutable::mutable::Mutable for MutableObject<T> {}

impl<T> java::util::function::Supplier for MutableObject<T> {}

impl<T> java::io::Serializable for MutableObject<T> {}