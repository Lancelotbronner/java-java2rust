use java::util::Objects;
use crate::org::apache::commons::lang3::validate::Validate;

/// Provides IEEE-754r variants of NumberUtils methods.
/// <p>See: <a href="https://en.wikipedia.org/wiki/IEEE_754r">https://en.wikipedia.org/wiki/IEEE_754r</a></p>
/// @since 2.4
pub struct IEEE754rUtils;

impl IEEE754rUtils {
	/// Returns the maximum value in an array.
	/// @param array  an array, must not be null or empty.
	/// @return the minimum value in the array.
	/// @throws NullPointerException if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.4 Changed signature from max(double[]) to max(double...)
	pub fn max(array: &[f64]) -> f64 {
		Objects::requireNonNull(array, "array");
		Validate::is_true(array.length != 0, "Array cannot be empty.")?;
		// Finds and returns max
		let mut max: f64 = array[0];
		for j in 1..array.length {
			max = crate::org::apache::commons::lang3::math::i_e_e_e754r_utils::IEEE754rUtils::max(array[j], max);
		}
		return max;
	}

	/// Gets the maximum of two {@code double} values.
	/// <p>NaN is only returned if all numbers are NaN as per IEEE-754r.</p>
	/// @param a  value 1.
	/// @param b  value 2.
	/// @return  the largest of the values.
	pub fn max(a: f64, b: f64) -> f64 {
		if Double::isNaN(a) {
			return b;
		}
		if Double::isNaN(b) {
			return a;
		}
		return Math::max(a, b);
	}

	/// Gets the maximum of three {@code double} values.
	/// <p>NaN is only returned if all numbers are NaN as per IEEE-754r.</p>
	/// @param a  value 1.
	/// @param b  value 2.
	/// @param c  value 3.
	/// @return  the largest of the values.
	pub fn max(a: f64, b: f64, c: f64) -> f64 {
		return crate::org::apache::commons::lang3::math::i_e_e_e754r_utils::IEEE754rUtils::max(&crate::org::apache::commons::lang3::math::i_e_e_e754r_utils::IEEE754rUtils::max(a, b), c);
	}

	/// Returns the maximum value in an array.
	/// @param array  an array, must not be null or empty.
	/// @return the minimum value in the array.
	/// @throws NullPointerException if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.4 Changed signature from max(float[]) to max(float...)
	pub fn max(array: &[f32]) -> f32 {
		Objects::requireNonNull(array, "array");
		Validate::is_true(array.length != 0, "Array cannot be empty.")?;
		// Finds and returns max
		let mut max: f32 = array[0];
		for j in 1..array.length {
			max = crate::org::apache::commons::lang3::math::i_e_e_e754r_utils::IEEE754rUtils::max(array[j], max);
		}
		return max;
	}

	/// Gets the maximum of two {@code float} values.
	/// <p>NaN is only returned if all numbers are NaN as per IEEE-754r.</p>
	/// @param a  value 1.
	/// @param b  value 2.
	/// @return  the largest of the values.
	pub fn max(a: f32, b: f32) -> f32 {
		if Float::isNaN(a) {
			return b;
		}
		if Float::isNaN(b) {
			return a;
		}
		return Math::max(a, b);
	}

	/// Gets the maximum of three {@code float} values.
	/// <p>NaN is only returned if all numbers are NaN as per IEEE-754r.</p>
	/// @param a  value 1.
	/// @param b  value 2.
	/// @param c  value 3.
	/// @return  the largest of the values.
	pub fn max(a: f32, b: f32, c: f32) -> f32 {
		return crate::org::apache::commons::lang3::math::i_e_e_e754r_utils::IEEE754rUtils::max(&crate::org::apache::commons::lang3::math::i_e_e_e754r_utils::IEEE754rUtils::max(a, b), c);
	}

	/// Returns the minimum value in an array.
	/// @param array  an array, must not be null or empty.
	/// @return the minimum value in the array.
	/// @throws NullPointerException if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.4 Changed signature from min(double[]) to min(double...).
	pub fn min(array: &[f64]) -> f64 {
		Objects::requireNonNull(array, "array");
		Validate::is_true(array.length != 0, "Array cannot be empty.")?;
		// Finds and returns min
		let mut min: f64 = array[0];
		for i in 1..array.length {
			min = crate::org::apache::commons::lang3::math::i_e_e_e754r_utils::IEEE754rUtils::min(array[i], min);
		}
		return min;
	}

	/// Gets the minimum of two {@code double} values.
	/// <p>NaN is only returned if all numbers are NaN as per IEEE-754r.</p>
	/// @param a  value 1.
	/// @param b  value 2.
	/// @return  the smallest of the values.
	pub fn min(a: f64, b: f64) -> f64 {
		if Double::isNaN(a) {
			return b;
		}
		if Double::isNaN(b) {
			return a;
		}
		return Math::min(a, b);
	}

	/// Gets the minimum of three {@code double} values.
	/// <p>NaN is only returned if all numbers are NaN as per IEEE-754r.</p>
	/// @param a  value 1
	/// @param b  value 2
	/// @param c  value 3
	/// @return  the smallest of the values
	pub fn min(a: f64, b: f64, c: f64) -> f64 {
		return crate::org::apache::commons::lang3::math::i_e_e_e754r_utils::IEEE754rUtils::min(&crate::org::apache::commons::lang3::math::i_e_e_e754r_utils::IEEE754rUtils::min(a, b), c);
	}

	/// Returns the minimum value in an array.
	/// @param array  an array, must not be null or empty.
	/// @return the minimum value in the array.
	/// @throws NullPointerException if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.4 Changed signature from min(float[]) to min(float...).
	pub fn min(array: &[f32]) -> f32 {
		Objects::requireNonNull(array, "array");
		Validate::is_true(array.length != 0, "Array cannot be empty.")?;
		// Finds and returns min
		let mut min: f32 = array[0];
		for i in 1..array.length {
			min = crate::org::apache::commons::lang3::math::i_e_e_e754r_utils::IEEE754rUtils::min(array[i], min);
		}
		return min;
	}

	/// Gets the minimum of two {@code float} values.
	/// <p>NaN is only returned if all numbers are NaN as per IEEE-754r.</p>
	/// @param a  value 1.
	/// @param b  value 2.
	/// @return  the smallest of the values.
	pub fn min(a: f32, b: f32) -> f32 {
		if Float::isNaN(a) {
			return b;
		}
		if Float::isNaN(b) {
			return a;
		}
		return Math::min(a, b);
	}

	/// Gets the minimum of three {@code float} values.
	/// <p>NaN is only returned if all numbers are NaN as per IEEE-754r.</p>
	/// @param a  value 1.
	/// @param b  value 2.
	/// @param c  value 3.
	/// @return  the smallest of the values.
	pub fn min(a: f32, b: f32, c: f32) -> f32 {
		return crate::org::apache::commons::lang3::math::i_e_e_e754r_utils::IEEE754rUtils::min(&crate::org::apache::commons::lang3::math::i_e_e_e754r_utils::IEEE754rUtils::min(a, b), c);
	}

	pub fn new() -> crate::org::apache::commons::lang3::math::i_e_e_e754r_utils::IEEE754rUtils {
		let mut self_ = IEEE754rUtils;
	// empty
		self_
	}
}