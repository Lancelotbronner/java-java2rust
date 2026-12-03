use java::io::Serializable;
use java::util::concurrent::atomic::AtomicBoolean;
use crate::org::apache::commons::lang3::boolean_utils::BooleanUtils;

/// A mutable {@code boolean} wrapper.
/// <p>
/// This class was created before the introduction of the the {@link java.util.concurrent.atomic} package and the {@link AtomicBoolean} class.
/// </p>
/// <p>
/// Note that as MutableBoolean does not extend {@link Boolean}, it is not treated by {@link String#format(String, Object...)} as a Boolean parameter.
/// </p>
/// @see Boolean
/// @see AtomicBoolean
/// @since 2.2
pub struct MutableBoolean {
	value: bool,
}

impl MutableBoolean {
	const serialVersionUID: i64 = -4830728138360036487;

	pub fn new() -> crate::org::apache::commons::lang3::mutable::mutable_boolean::MutableBoolean {
		let mut self_ = MutableBoolean {
			value: false,
		};
		self_
	}

	pub fn new(value: bool) -> crate::org::apache::commons::lang3::mutable::mutable_boolean::MutableBoolean {
		let mut self_ = MutableBoolean {
			value: false,
		};

		self_.value = value;
		self_
	}

	pub fn new(value: &java::lang::Boolean) -> crate::org::apache::commons::lang3::mutable::mutable_boolean::MutableBoolean {
		let mut self_ = MutableBoolean {
			value: false,
		};

		self_.value = value.booleanValue();
		self_
	}

	/// Returns the value of this MutableBoolean as a boolean.
	/// @return the boolean value represented by this object.
	pub fn boolean_value(&self) -> bool {
		return self.value;
	}

	/// Compares this mutable to another in ascending order.
	/// @param other  the other mutable to compare to, not null
	/// @return negative if this is less, zero if equal, positive if greater
	/// where false is less than true
	pub fn compare_to(&self, other: &crate::org::apache::commons::lang3::mutable::mutable_boolean::MutableBoolean) -> i32 {
		return BooleanUtils::compare(self.value, other.value);
	}

	/// Compares this object to the specified object. The result is {@code true} if and only if the argument is
	/// not {@code null} and is an {@link MutableBoolean} object that contains the same
	/// {@code boolean} value as this object.
	/// @param obj  the object to compare with, null returns false
	/// @return {@code true} if the objects are the same; {@code false} otherwise.
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if java::lang::instance_of::<MutableBoolean>(obj) {
			return self.value == (obj as MutableBoolean).boolean_value();
		}
		return false;
	}

	/// Gets the value as a Boolean instance.
	/// @return the value as a Boolean, never null.
	/// @deprecated Use {@link #get()}.
	pub fn get_value(&self) -> java::lang::Boolean {
		return Boolean::valueOf(self.value);
	}

	/// Returns a suitable hash code for this mutable.
	/// @return the hash code returned by {@code Boolean.TRUE} or {@code Boolean.FALSE}
	pub fn hash_code(&self) -> i32 {
		return if self.value { Boolean::TRUE.hashCode() } else { Boolean::FALSE.hashCode() };
	}

	/// Checks if the current value is {@code false}.
	/// @return {@code true} if the current value is {@code false}
	/// @since 2.5
	pub fn is_false(&self) -> bool {
		return !self.value;
	}

	/// Checks if the current value is {@code true}.
	/// @return {@code true} if the current value is {@code true}
	/// @since 2.5
	pub fn is_true(&self) -> bool {
		return self.value;
	}

	/// Sets the value to false.
	/// @since 3.3
	pub fn set_false(&mut self) {
		self.value = false;
	}

	/// Sets the value to true.
	/// @since 3.3
	pub fn set_true(&mut self) {
		self.value = true;
	}

	/// Sets the value.
	/// @param value  the value to set
	pub fn set_value(&mut self, value: bool) {
		self.value = value;
	}

	/// Sets the value from any Boolean instance.
	/// @param value  the value to set, not null
	/// @throws NullPointerException if the object is null
	pub fn set_value(&mut self, value: &java::lang::Boolean) {
		self.value = value.booleanValue();
	}

	/// Gets this mutable as an instance of Boolean.
	/// @return a Boolean instance containing the value from this mutable, never null
	/// @since 2.5
	pub fn to_boolean(&self) -> java::lang::Boolean {
		return Boolean::valueOf(&self.boolean_value());
	}

	/// Returns the String value of this mutable.
	/// @return the mutable value as a string
	pub fn to_string(&self) -> java::lang::String {
		return String::valueOf(self.value);
	}
}

impl crate::org::apache::commons::lang3::mutable::mutable::Mutable for MutableBoolean {}

impl java::util::function::Supplier for MutableBoolean {}

impl java::io::Serializable for MutableBoolean {}

impl java::lang::Comparable for MutableBoolean {}