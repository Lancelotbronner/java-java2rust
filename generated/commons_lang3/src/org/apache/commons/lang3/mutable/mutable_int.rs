use java::util::concurrent::atomic::AtomicInteger;

/// A mutable {@code int} wrapper.
/// <p>
/// This class was created before the introduction of the the {@link java.util.concurrent.atomic} package and the {@link AtomicInteger} class.
/// </p>
/// <p>
/// Note that as MutableInt does not extend {@link Integer}, it is not treated by {@link String#format(String, Object...)} as an Integer parameter.
/// </p>
/// @see Integer
/// @see AtomicInteger
/// @since 2.1
pub struct MutableInt {
	base: java::lang::Number,
	value: i32,
}

impl MutableInt {
	const serialVersionUID: i64 = 512176391864;

	pub fn new() -> crate::org::apache::commons::lang3::mutable::mutable_int::MutableInt {
		let mut self_ = MutableInt {
			base: java::lang::Number::new(),
			value: 0,
		};
		self_
	}

	pub fn new(value: i32) -> crate::org::apache::commons::lang3::mutable::mutable_int::MutableInt {
		let mut self_ = MutableInt {
			base: java::lang::Number::new(),
			value: 0,
		};

		self_.value = value;
		self_
	}

	pub fn new(value: &java::lang::Number) -> crate::org::apache::commons::lang3::mutable::mutable_int::MutableInt {
		let mut self_ = MutableInt {
			base: java::lang::Number::new(),
			value: 0,
		};

		self_.value = value.intValue();
		self_
	}

	pub fn new(value: &java::lang::String) -> crate::org::apache::commons::lang3::mutable::mutable_int::MutableInt {
		let mut self_ = MutableInt {
			base: java::lang::Number::new(),
			value: 0,
		};

		self_.value = Integer::parseInt(value);
		self_
	}

	/// Adds a value to the value of this instance.
	/// @param operand  the value to add, not null.
	/// @since 2.2
	pub fn add(&mut self, operand: i32) {
		self.value += operand;
	}

	/// Adds a value to the value of this instance.
	/// @param operand  the value to add, not null.
	/// @throws NullPointerException if the object is null.
	/// @since 2.2
	pub fn add(&mut self, operand: &java::lang::Number) {
		self.value += operand.intValue();
	}

	/// Increments this instance's value by {@code operand}; this method returns the value associated with the instance
	/// immediately after the addition operation. This method is not thread safe.
	/// @param operand the quantity to add, not null.
	/// @return the value associated with this instance after adding the operand.
	/// @since 3.5
	pub fn add_and_get(&mut self, operand: i32) -> i32 {
		self.value += operand;
		return self.value;
	}

	/// Increments this instance's value by {@code operand}; this method returns the value associated with the instance
	/// immediately after the addition operation. This method is not thread safe.
	/// @param operand the quantity to add, not null.
	/// @throws NullPointerException if {@code operand} is null.
	/// @return the value associated with this instance after adding the operand.
	/// @since 3.5
	pub fn add_and_get(&mut self, operand: &java::lang::Number) -> i32 {
		self.value += operand.intValue();
		return self.value;
	}

	/// Compares this mutable to another in ascending order.
	/// @param other  the other mutable to compare to, not null.
	/// @return negative if this is less, zero if equal, positive if greater.
	pub fn compare_to(&self, other: &crate::org::apache::commons::lang3::mutable::mutable_int::MutableInt) -> i32 {
		return Integer::compare(self.value, other.value);
	}

	/// Decrements the value.
	/// @since 2.2
	pub fn decrement(&mut self) {
		self.value -= 1;
	}

	/// Decrements this instance's value by 1; this method returns the value associated with the instance
	/// immediately after the decrement operation. This method is not thread safe.
	/// @return the value associated with the instance after it is decremented.
	/// @since 3.5
	pub fn decrement_and_get(&mut self) -> i32 {
		self.value -= 1;
		return self.value;
	}

	/// Returns the value of this MutableInt as a double.
	/// @return the numeric value represented by this object after conversion to type double.
	pub fn double_value(&self) -> f64 {
		return self.value;
	}

	/// Compares this object to the specified object. The result is {@code true} if and only if the argument is
	/// not {@code null} and is a {@link MutableInt} object that contains the same {@code int} value
	/// as this object.
	/// @param obj  the object to compare with, null returns false.
	/// @return {@code true} if the objects are the same; {@code false} otherwise.
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if java::lang::instance_of::<MutableInt>(obj) {
			return self.value == (obj as MutableInt).int_value();
		}
		return false;
	}

	/// Returns the value of this MutableInt as a float.
	/// @return the numeric value represented by this object after conversion to type float.
	pub fn float_value(&self) -> f32 {
		return self.value;
	}

	/// Increments this instance's value by {@code operand}; this method returns the value associated with the instance
	/// immediately prior to the addition operation. This method is not thread safe.
	/// @param operand the quantity to add, not null.
	/// @return the value associated with this instance immediately before the operand was added.
	/// @since 3.5
	pub fn get_and_add(&mut self, operand: i32) -> i32 {
		/* final */ let last: i32 = self.value;
		self.value += operand;
		return last;
	}

	/// Increments this instance's value by {@code operand}; this method returns the value associated with the instance
	/// immediately prior to the addition operation. This method is not thread safe.
	/// @param operand the quantity to add, not null.
	/// @throws NullPointerException if {@code operand} is null.
	/// @return the value associated with this instance immediately before the operand was added.
	/// @since 3.5
	pub fn get_and_add(&mut self, operand: &java::lang::Number) -> i32 {
		/* final */ let last: i32 = self.value;
		self.value += operand.intValue();
		return last;
	}

	/// Decrements this instance's value by 1; this method returns the value associated with the instance
	/// immediately prior to the decrement operation. This method is not thread safe.
	/// @return the value associated with the instance before it was decremented.
	/// @since 3.5
	pub fn get_and_decrement(&mut self) -> i32 {
		/* final */ let last: i32 = self.value;
		self.value -= 1;
		return last;
	}

	/// Increments this instance's value by 1; this method returns the value associated with the instance
	/// immediately prior to the increment operation. This method is not thread safe.
	/// @return the value associated with the instance before it was incremented.
	/// @since 3.5
	pub fn get_and_increment(&mut self) -> i32 {
		/* final */ let last: i32 = self.value;
		self.value += 1;
		return last;
	}

	/// Gets the value as a Integer instance.
	/// @return the value as a Integer, never null.
	/// @deprecated Use {@link #get()}.
	pub fn get_value(&self) -> java::lang::Integer {
		return Integer::valueOf(self.value);
	}

	/// Returns a suitable hash code for this mutable.
	/// @return a suitable hash code.
	pub fn hash_code(&self) -> i32 {
		return self.value;
	}

	/// Increments the value.
	/// @since 2.2
	pub fn increment(&mut self) {
		self.value += 1;
	}

	/// Increments this instance's value by 1; this method returns the value associated with the instance
	/// immediately after the increment operation. This method is not thread safe.
	/// @return the value associated with the instance after it is incremented.
	/// @since 3.5
	pub fn increment_and_get(&mut self) -> i32 {
		self.value += 1;
		return self.value;
	}

	// shortValue and byteValue rely on Number implementation
	/// Returns the value of this MutableInt as an int.
	/// @return the numeric value represented by this object after conversion to type int.
	pub fn int_value(&self) -> i32 {
		return self.value;
	}

	/// Returns the value of this MutableInt as a long.
	/// @return the numeric value represented by this object after conversion to type long.
	pub fn long_value(&self) -> i64 {
		return self.value;
	}

	/// Sets the value.
	/// @param value  the value to set.
	pub fn set_value(&mut self, value: i32) {
		self.value = value;
	}

	/// Sets the value from any Number instance.
	/// @param value  the value to set, not null.
	/// @throws NullPointerException if the object is null.
	pub fn set_value(&mut self, value: &java::lang::Number) {
		self.value = value.intValue();
	}

	/// Subtracts a value from the value of this instance.
	/// @param operand  the value to subtract, not null.
	/// @since 2.2
	pub fn subtract(&mut self, operand: i32) {
		self.value -= operand;
	}

	/// Subtracts a value from the value of this instance.
	/// @param operand  the value to subtract, not null.
	/// @throws NullPointerException if the object is null.
	/// @since 2.2
	pub fn subtract(&mut self, operand: &java::lang::Number) {
		self.value -= operand.intValue();
	}

	/// Gets this mutable as an instance of Integer.
	/// @return an Integer instance containing the value from this mutable, never null.
	pub fn to_integer(&self) -> java::lang::Integer {
		return Integer::valueOf(&self.int_value());
	}

	/// Returns the String value of this mutable.
	/// @return the mutable value as a string.
	pub fn to_string(&self) -> java::lang::String {
		return String::valueOf(self.value);
	}
}

impl java::lang::Comparable for MutableInt {}

impl crate::org::apache::commons::lang3::mutable::mutable::Mutable for MutableInt {}

impl java::util::function::Supplier for MutableInt {}

impl java::io::Serializable for MutableInt {}