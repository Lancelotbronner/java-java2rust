use java::util::Arrays;
use java::util::function::IntFunction;
use crate::org::apache::commons::lang3::function::failable_int_function::FailableIntFunction;

/// Fills and returns arrays in the fluent style.
/// @since 3.14.0
pub struct ArrayFill;

impl ArrayFill {
	/// Fills and returns the given array, assigning the given {@code boolean} value to each element of the array.
	/// @param a   the array to be filled (may be null).
	/// @param val the value to be stored in all elements of the array.
	/// @return the given array.
	/// @see Arrays#fill(boolean[],boolean)
	/// @since 3.18.0
	pub fn fill(a: &[bool], val: bool) -> &[bool] {
		if a != null {
			Arrays::fill(a, val);
		}
		return a;
	}

	/// Fills and returns the given array, assigning the given {@code byte} value to each element of the array.
	/// @param a   the array to be filled (may be null).
	/// @param val the value to be stored in all elements of the array.
	/// @return the given array.
	/// @see Arrays#fill(byte[],byte)
	pub fn fill(a: &[i8], val: i8) -> &[i8] {
		if a != null {
			Arrays::fill(a, val);
		}
		return a;
	}

	/// Fills and returns the given array, assigning the given {@code char} value to each element of the array.
	/// @param a   the array to be filled (may be null).
	/// @param val the value to be stored in all elements of the array.
	/// @return the given array.
	/// @see Arrays#fill(char[],char)
	pub fn fill(a: &[u16], val: u16) -> &[u16] {
		if a != null {
			Arrays::fill(a, val);
		}
		return a;
	}

	/// Fills and returns the given array, assigning the given {@code double} value to each element of the array.
	/// @param a   the array to be filled (may be null).
	/// @param val the value to be stored in all elements of the array.
	/// @return the given array.
	/// @see Arrays#fill(double[],double)
	pub fn fill(a: &[f64], val: f64) -> &[f64] {
		if a != null {
			Arrays::fill(a, val);
		}
		return a;
	}

	/// Fills and returns the given array, assigning the given {@code float} value to each element of the array.
	/// @param a   the array to be filled (may be null).
	/// @param val the value to be stored in all elements of the array.
	/// @return the given array.
	/// @see Arrays#fill(float[],float)
	pub fn fill(a: &[f32], val: f32) -> &[f32] {
		if a != null {
			Arrays::fill(a, val);
		}
		return a;
	}

	/// Fills and returns the given array, assigning the given {@code int} value to each element of the array.
	/// @param a   the array to be filled (may be null).
	/// @param val the value to be stored in all elements of the array.
	/// @return the given array.
	/// @see Arrays#fill(int[],int)
	pub fn fill(a: &[i32], val: i32) -> &[i32] {
		if a != null {
			Arrays::fill(a, val);
		}
		return a;
	}

	/// Fills and returns the given array, assigning the given {@code long} value to each element of the array.
	/// @param a   the array to be filled (may be null).
	/// @param val the value to be stored in all elements of the array.
	/// @return the given array.
	/// @see Arrays#fill(long[],long)
	pub fn fill(a: &[i64], val: i64) -> &[i64] {
		if a != null {
			Arrays::fill(a, val);
		}
		return a;
	}

	/// Fills and returns the given array, assigning the given {@code short} value to each element of the array.
	/// @param a   the array to be filled (may be null).
	/// @param val the value to be stored in all elements of the array.
	/// @return the given array.
	/// @see Arrays#fill(short[],short)
	pub fn fill(a: &[i16], val: i16) -> &[i16] {
		if a != null {
			Arrays::fill(a, val);
		}
		return a;
	}

	/// Fills and returns the given array, using the provided generator supplier to compute each element. Like
	/// {@link Arrays#setAll(Object[], IntFunction)} with exception support.
	/// <p>
	/// If the generator supplier throws an exception, it is relayed to the caller and the array is left in an indeterminate
	/// state.
	/// </p>
	/// @param <T> type of elements of the array.
	/// @param array array to be initialized.
	/// @param generator a function accepting an index and producing the desired value for that position.
	/// @return the input array
	/// @param <E> The kind of thrown exception or error.
	/// @throws E Thrown by the given {@code generator}.
	/// @see Arrays#setAll(Object[], IntFunction)
	/// @since 3.18.0
	pub fn fill<T, E: java::lang::Throwable>(array: &mut [T], generator: &crate::org::apache::commons::lang3::function::failable_int_function::FailableIntFunction) -> &[T] {
		if array != null && generator != null {
			for i in 0..array.length {
				array[i] = generator.apply(i);
			}
		}
		return array;
	}

	/// Fills and returns the given array, assigning the given {@code T} value to each element of the array.
	/// @param <T> the array type.
	/// @param a   the array to be filled (may be null).
	/// @param val the value to be stored in all elements of the array.
	/// @return the given array.
	/// @see Arrays#fill(Object[],Object)
	pub fn fill<T>(a: &[T], val: T) -> &[T] {
		if a != null {
			Arrays::fill(a, val);
		}
		return a;
	}

	fn new() -> crate::org::apache::commons::lang3::array_fill::ArrayFill {
		let mut self_ = ArrayFill;
	// no instances
		self_
	}
}