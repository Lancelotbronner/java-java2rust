use java::util::concurrent::atomic::DoubleAccumulator;
use java::util::concurrent::atomic::DoubleAdder;

/// A mutable {@code float} wrapper.
/// <p>
/// This class was created before the introduction of the the {@link java.util.concurrent.atomic} package and the {@link DoubleAccumulator} class.
/// </p>
/// <p>
/// Note that as MutableFloat does not extend Float, it is not treated by String.format as a Float parameter.
/// </p>
/// @see Float
/// @see DoubleAccumulator
/// @see DoubleAdder
/// @since 2.1
pub struct MutableFloat {
	base: java::lang::Number,
	value: f32,
}

impl MutableFloat {
	const serialVersionUID: i64 = 5787169186;

	pub fn new() -> crate::org::apache::commons::lang3::mutable::mutable_float::MutableFloat {
		let mut self_ = MutableFloat {
			base: java::lang::Number::new(),
			value: 0,
		};
		self_
	}

	pub fn new(value: f32) -> crate::org::apache::commons::lang3::mutable::mutable_float::MutableFloat {
		let mut self_ = MutableFloat {
			base: java::lang::Number::new(),
			value: 0,
		};

		self_.value = value;
		self_
	}

	pub fn new(value: &java::lang::Number) -> crate::org::apache::commons::lang3::mutable::mutable_float::MutableFloat {
		let mut self_ = MutableFloat {
			base: java::lang::Number::new(),
			value: 0,
		};

		self_.value = value.floatValue();
		self_
	}

	pub fn new(value: &java::lang::String) -> crate::org::apache::commons::lang3::mutable::mutable_float::MutableFloat {
		let mut self_ = MutableFloat {
			base: java::lang::Number::new(),
			value: 0,
		};

		self_.value = Float::parseFloat(value);
		self_
	}

	/// Adds a value to the value of this instance.
	/// @param operand  the value to add, not null.
	/// @since 2.2
	pub fn add(&mut self, operand: f32) {
		self.value += operand;
	}

	/// Adds a value to the value of this instance.
	/// @param operand  the value to add, not null.
	/// @throws NullPointerException if the object is null.
	/// @since 2.2
	pub fn add(&mut self, operand: &java::lang::Number) {
		self.value += operand.floatValue();
	}

	/// Increments this instance's value by {@code operand}; this method returns the value associated with the instance
	/// immediately after the addition operation. This method is not thread safe.
	/// @param operand the quantity to add, not null.
	/// @return the value associated with this instance after adding the operand.
	/// @since 3.5
	pub fn add_and_get(&mut self, operand: f32) -> f32 {
		self.value += operand;
		return self.value;
	}

	/// Increments this instance's value by {@code operand}; this method returns the value associated with the instance
	/// immediately after the addition operation. This method is not thread safe.
	/// @param operand the quantity to add, not null.
	/// @throws NullPointerException if {@code operand} is null.
	/// @return the value associated with this instance after adding the operand.
	/// @since 3.5
	pub fn add_and_get(&mut self, operand: &java::lang::Number) -> f32 {
		self.value += operand.floatValue();
		return self.value;
	}

	/// Compares this mutable to another in ascending order.
	/// @param other  the other mutable to compare to, not null.
	/// @return negative if this is less, zero if equal, positive if greater.
	pub fn compare_to(&self, other: &crate::org::apache::commons::lang3::mutable::mutable_float::MutableFloat) -> i32 {
		return Float::compare(self.value, other.value);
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
	pub fn decrement_and_get(&mut self) -> f32 {
		self.value -= 1;
		return self.value;
	}

	/// Returns the value of this MutableFloat as a double.
	/// @return the numeric value represented by this object after conversion to type double.
	pub fn double_value(&self) -> f64 {
		return self.value;
	}

	/// Compares this object against some other object. The result is {@code true} if and only if the argument is not {@code null} and is a {@link Float} object
	/// that represents a {@code float} that has the identical bit pattern to the bit pattern of the {@code float} represented by this object. For this purpose,
	/// two float values are considered to be the same if and only if the method {@link Float#floatToIntBits(float)}returns the same int value when applied to
	/// each.
	/// <p>
	/// Note that in most cases, for two instances of class {@link Float},{@code f1} and {@code f2}, the value of {@code f1.equals(f2)} is {@code true} if and
	/// only if:
	/// </p>
	/// <pre>
	/// f1.floatValue() == f2.floatValue()
	/// </pre>
	/// <p>
	/// also has the value {@code true}. However, there are two exceptions:
	/// </p>
	/// <ul>
	/// <li>If {@code f1} and {@code f2} both represent {@code Float.NaN}, then the {@code equals} method returns {@code true}, even though
	/// {@code Float.NaN == Float.NaN} has the value {@code false}.
	/// <li>If {@code f1} represents {@code +0.0f} while {@code f2} represents {@code -0.0f}, or vice versa, the {@code equal} test has the value {@code false},
	/// even though {@code 0.0f == -0.0f} has the value {@code true}.
	/// </ul>
	/// <p>
	/// This definition allows hashtables to operate properly.
	/// </p>
	/// @param obj the object to compare with, null returns false.
	/// @return {@code true} if the objects are the same; {@code false} otherwise.
	/// @see Float#floatToIntBits(float)
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		return java::lang::instance_of::<MutableFloat>(obj) && Float::floatToIntBits((obj as MutableFloat).value) == Float::floatToIntBits(self.value);
	}

	/// Returns the value of this MutableFloat as a float.
	/// @return the numeric value represented by this object after conversion to type float.
	pub fn float_value(&self) -> f32 {
		return self.value;
	}

	/// Increments this instance's value by {@code operand}; this method returns the value associated with the instance
	/// immediately prior to the addition operation. This method is not thread safe.
	/// @param operand the quantity to add, not null.
	/// @return the value associated with this instance immediately before the operand was added.
	/// @since 3.5
	pub fn get_and_add(&mut self, operand: f32) -> f32 {
		/* final */ let last: f32 = self.value;
		self.value += operand;
		return last;
	}

	/// Increments this instance's value by {@code operand}; this method returns the value associated with the instance
	/// immediately prior to the addition operation. This method is not thread safe.
	/// @param operand the quantity to add, not null.
	/// @throws NullPointerException if {@code operand} is null.
	/// @return the value associated with this instance immediately before the operand was added.
	/// @since 3.5
	pub fn get_and_add(&mut self, operand: &java::lang::Number) -> f32 {
		/* final */ let last: f32 = self.value;
		self.value += operand.floatValue();
		return last;
	}

	/// Decrements this instance's value by 1; this method returns the value associated with the instance
	/// immediately prior to the decrement operation. This method is not thread safe.
	/// @return the value associated with the instance before it was decremented.
	/// @since 3.5
	pub fn get_and_decrement(&mut self) -> f32 {
		/* final */ let last: f32 = self.value;
		self.value -= 1;
		return last;
	}

	/// Increments this instance's value by 1; this method returns the value associated with the instance
	/// immediately prior to the increment operation. This method is not thread safe.
	/// @return the value associated with the instance before it was incremented.
	/// @since 3.5
	pub fn get_and_increment(&mut self) -> f32 {
		/* final */ let last: f32 = self.value;
		self.value += 1;
		return last;
	}

	/// Gets the value as a Float instance.
	/// @return the value as a Float, never null.
	/// @deprecated Use {@link #get()}.
	pub fn get_value(&self) -> java::lang::Float {
		return Float::valueOf(self.value);
	}

	/// Returns a suitable hash code for this mutable.
	/// @return a suitable hash code.
	pub fn hash_code(&self) -> i32 {
		return Float::floatToIntBits(self.value);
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
	pub fn increment_and_get(&mut self) -> f32 {
		self.value += 1;
		return self.value;
	}

	// shortValue and byteValue rely on Number implementation
	/// Returns the value of this MutableFloat as an int.
	/// @return the numeric value represented by this object after conversion to type int.
	pub fn int_value(&self) -> i32 {
		return self.value as i32;
	}

	/// Checks whether the float value is infinite.
	/// @return true if infinite
	pub fn is_infinite(&self) -> bool {
		return Float::isInfinite(self.value);
	}

	/// Checks whether the float value is the special NaN value.
	/// @return true if NaN.
	pub fn is_na_n(&self) -> bool {
		return Float::isNaN(self.value);
	}

	/// Returns the value of this MutableFloat as a long.
	/// @return the numeric value represented by this object after conversion to type long.
	pub fn long_value(&self) -> i64 {
		return self.value as i64;
	}

	/// Sets the value.
	/// @param value  the value to set.
	pub fn set_value(&mut self, value: f32) {
		self.value = value;
	}

	/// Sets the value from any Number instance.
	/// @param value  the value to set, not null.
	/// @throws NullPointerException if the object is null.
	pub fn set_value(&mut self, value: &java::lang::Number) {
		self.value = value.floatValue();
	}

	/// Subtracts a value from the value of this instance.
	/// @param operand  the value to subtract.
	/// @since 2.2
	pub fn subtract(&mut self, operand: f32) {
		self.value -= operand;
	}

	/// Subtracts a value from the value of this instance.
	/// @param operand  the value to subtract, not null.
	/// @throws NullPointerException if the object is null.
	/// @since 2.2
	pub fn subtract(&mut self, operand: &java::lang::Number) {
		self.value -= operand.floatValue();
	}

	/// Gets this mutable as an instance of Float.
	/// @return a Float instance containing the value from this mutable, never null.
	pub fn to_float(&self) -> java::lang::Float {
		return Float::valueOf(&self.float_value());
	}

	/// Returns the String value of this mutable.
	/// @return the mutable value as a string.
	pub fn to_string(&self) -> java::lang::String {
		return String::valueOf(self.value);
	}
}

impl java::lang::Comparable for MutableFloat {}

impl crate::org::apache::commons::lang3::mutable::mutable::Mutable for MutableFloat {}

impl java::util::function::Supplier for MutableFloat {}

impl java::io::Serializable for MutableFloat {}