use java::util::concurrent::atomic::DoubleAccumulator;
use java::util::concurrent::atomic::DoubleAdder;

/// A mutable {@code double} wrapper.
/// <p>
/// This class was created before the introduction of the the {@link java.util.concurrent.atomic} package and the {@link DoubleAccumulator} class.
/// </p>
/// <p>
/// Note that as MutableDouble does not extend Double, it is not treated by String.format as a Double parameter.
/// </p>
/// @see Double
/// @see DoubleAccumulator
/// @see DoubleAdder
/// @since 2.1
pub struct MutableDouble {
	base: java::lang::Number,
	value: f64,
}

impl MutableDouble {
	const serialVersionUID: i64 = 1587163916;

	pub fn new() -> crate::org::apache::commons::lang3::mutable::mutable_double::MutableDouble {
		let mut self_ = MutableDouble {
			base: java::lang::Number::new(),
			value: 0,
		};
		self_
	}

	pub fn new(value: f64) -> crate::org::apache::commons::lang3::mutable::mutable_double::MutableDouble {
		let mut self_ = MutableDouble {
			base: java::lang::Number::new(),
			value: 0,
		};

		self_.value = value;
		self_
	}

	pub fn new(value: &java::lang::Number) -> crate::org::apache::commons::lang3::mutable::mutable_double::MutableDouble {
		let mut self_ = MutableDouble {
			base: java::lang::Number::new(),
			value: 0,
		};

		self_.value = value.doubleValue();
		self_
	}

	pub fn new(value: &java::lang::String) -> crate::org::apache::commons::lang3::mutable::mutable_double::MutableDouble {
		let mut self_ = MutableDouble {
			base: java::lang::Number::new(),
			value: 0,
		};

		self_.value = Double::parseDouble(value);
		self_
	}

	/// Adds a value to the value of this instance.
	/// @param operand  the value to add.
	/// @since 2.2
	pub fn add(&mut self, operand: f64) {
		self.value += operand;
	}

	/// Adds a value to the value of this instance.
	/// @param operand  the value to add, not null.
	/// @throws NullPointerException if the object is null.
	/// @since 2.2
	pub fn add(&mut self, operand: &java::lang::Number) {
		self.value += operand.doubleValue();
	}

	/// Increments this instance's value by {@code operand}; this method returns the value associated with the instance
	/// immediately after the addition operation. This method is not thread safe.
	/// @param operand the quantity to add, not null.
	/// @return the value associated with this instance after adding the operand.
	/// @since 3.5
	pub fn add_and_get(&mut self, operand: f64) -> f64 {
		self.value += operand;
		return self.value;
	}

	/// Increments this instance's value by {@code operand}; this method returns the value associated with the instance
	/// immediately after the addition operation. This method is not thread safe.
	/// @param operand the quantity to add, not null.
	/// @throws NullPointerException if {@code operand} is null.
	/// @return the value associated with this instance after adding the operand.
	/// @since 3.5
	pub fn add_and_get(&mut self, operand: &java::lang::Number) -> f64 {
		self.value += operand.doubleValue();
		return self.value;
	}

	/// Compares this mutable to another in ascending order.
	/// @param other  the other mutable to compare to, not null.
	/// @return negative if this is less, zero if equal, positive if greater.
	pub fn compare_to(&self, other: &crate::org::apache::commons::lang3::mutable::mutable_double::MutableDouble) -> i32 {
		return Double::compare(self.value, other.value);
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
	pub fn decrement_and_get(&mut self) -> f64 {
		self.value -= 1;
		return self.value;
	}

	/// Returns the value of this MutableDouble as a double.
	/// @return the numeric value represented by this object after conversion to type double.
	pub fn double_value(&self) -> f64 {
		return self.value;
	}

	/// Compares this object against the specified object. The result is {@code true} if and only if the argument is not {@code null} and is a {@link Double}
	/// object that represents a double that has the identical bit pattern to the bit pattern of the double represented by this object. For this purpose, two
	/// {@code double} values are considered to be the same if and only if the method {@link Double#doubleToLongBits(double)}returns the same long value when
	/// applied to each.
	/// <p>
	/// Note that in most cases, for two instances of class {@link Double},{@code d1} and {@code d2}, the value of {@code d1.equals(d2)} is {@code true} if and
	/// only if:
	/// </p>
	/// <pre>
	/// d1.doubleValue() == d2.doubleValue()
	/// </pre>
	/// <p>
	/// also has the value {@code true}. However, there are two exceptions:
	/// </p>
	/// <ul>
	/// <li>If {@code d1} and {@code d2} both represent {@code Double.NaN}, then the {@code equals} method returns {@code true}, even though
	/// {@code Double.NaN == Double.NaN} has the value {@code false}.
	/// <li>If {@code d1} represents {@code +0.0} while {@code d2} represents {@code -0.0}, or vice versa, the {@code equal} test has the value {@code false},
	/// even though {@code +0.0 == -0.0} has the value {@code true}. This allows hashtables to operate properly.
	/// </ul>
	/// @param obj the object to compare with, null returns false.
	/// @return {@code true} if the objects are the same; {@code false} otherwise.
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		return java::lang::instance_of::<MutableDouble>(obj) && Double::doubleToLongBits((obj as MutableDouble).value) == Double::doubleToLongBits(self.value);
	}

	/// Returns the value of this MutableDouble as a float.
	/// @return the numeric value represented by this object after conversion to type float.
	pub fn float_value(&self) -> f32 {
		return self.value as f32;
	}

	/// Increments this instance's value by {@code operand}; this method returns the value associated with the instance
	/// immediately prior to the addition operation. This method is not thread safe.
	/// @param operand the quantity to add, not null.
	/// @return the value associated with this instance immediately before the operand was added.
	/// @since 3.5
	pub fn get_and_add(&mut self, operand: f64) -> f64 {
		/* final */ let last: f64 = self.value;
		self.value += operand;
		return last;
	}

	/// Increments this instance's value by {@code operand}; this method returns the value associated with the instance
	/// immediately prior to the addition operation. This method is not thread safe.
	/// @param operand the quantity to add, not null.
	/// @throws NullPointerException if {@code operand} is null.
	/// @return the value associated with this instance immediately before the operand was added.
	/// @since 3.5
	pub fn get_and_add(&mut self, operand: &java::lang::Number) -> f64 {
		/* final */ let last: f64 = self.value;
		self.value += operand.doubleValue();
		return last;
	}

	/// Decrements this instance's value by 1; this method returns the value associated with the instance
	/// immediately prior to the decrement operation. This method is not thread safe.
	/// @return the value associated with the instance before it was decremented.
	/// @since 3.5
	pub fn get_and_decrement(&mut self) -> f64 {
		/* final */ let last: f64 = self.value;
		self.value -= 1;
		return last;
	}

	/// Increments this instance's value by 1; this method returns the value associated with the instance
	/// immediately prior to the increment operation. This method is not thread safe.
	/// @return the value associated with the instance before it was incremented.
	/// @since 3.5
	pub fn get_and_increment(&mut self) -> f64 {
		/* final */ let last: f64 = self.value;
		self.value += 1;
		return last;
	}

	/// Gets the value as a Double instance.
	/// @return the value as a Double, never null.
	/// @deprecated Use {@link #get()}.
	pub fn get_value(&self) -> java::lang::Double {
		return Double::valueOf(self.value);
	}

	/// Returns a suitable hash code for this mutable.
	/// @return a suitable hash code.
	pub fn hash_code(&self) -> i32 {
		/* final */ let bits: i64 = Double::doubleToLongBits(self.value);
		return (bits ^ bits /* unsigned */ >> 32) as i32;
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
	pub fn increment_and_get(&mut self) -> f64 {
		self.value += 1;
		return self.value;
	}

	// shortValue and byteValue rely on Number implementation
	/// Returns the value of this MutableDouble as an int.
	/// @return the numeric value represented by this object after conversion to type int.
	pub fn int_value(&self) -> i32 {
		return self.value as i32;
	}

	/// Checks whether the double value is infinite.
	/// @return true if infinite.
	pub fn is_infinite(&self) -> bool {
		return Double::isInfinite(self.value);
	}

	/// Checks whether the double value is the special NaN value.
	/// @return true if NaN.
	pub fn is_na_n(&self) -> bool {
		return Double::isNaN(self.value);
	}

	/// Returns the value of this MutableDouble as a long.
	/// @return the numeric value represented by this object after conversion to type long.
	pub fn long_value(&self) -> i64 {
		return self.value as i64;
	}

	/// Sets the value.
	/// @param value  the value to set.
	pub fn set_value(&mut self, value: f64) {
		self.value = value;
	}

	/// Sets the value from any Number instance.
	/// @param value  the value to set, not null.
	/// @throws NullPointerException if the object is null.
	pub fn set_value(&mut self, value: &java::lang::Number) {
		self.value = value.doubleValue();
	}

	/// Subtracts a value from the value of this instance.
	/// @param operand  the value to subtract, not null.
	/// @since 2.2
	pub fn subtract(&mut self, operand: f64) {
		self.value -= operand;
	}

	/// Subtracts a value from the value of this instance.
	/// @param operand  the value to subtract, not null.
	/// @throws NullPointerException if the object is null.
	/// @since 2.2
	pub fn subtract(&mut self, operand: &java::lang::Number) {
		self.value -= operand.doubleValue();
	}

	/// Gets this mutable as an instance of Double.
	/// @return a Double instance containing the value from this mutable, never null.
	pub fn to_double(&self) -> java::lang::Double {
		return Double::valueOf(&self.double_value());
	}

	/// Returns the String value of this mutable.
	/// @return the mutable value as a string.
	pub fn to_string(&self) -> java::lang::String {
		return String::valueOf(self.value);
	}
}

impl java::lang::Comparable for MutableDouble {}

impl crate::org::apache::commons::lang3::mutable::mutable::Mutable for MutableDouble {}

impl java::util::function::Supplier for MutableDouble {}

impl java::io::Serializable for MutableDouble {}