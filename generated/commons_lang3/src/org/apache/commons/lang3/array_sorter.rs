use java::util::Arrays;
use java::util::Comparator;

/// Sorts and returns arrays in the fluent style.
/// TODO For 4.0, rename to ArraySort, since we cover the sort() method here, see also ArrayFill.
/// @since 3.12.0
pub struct ArraySorter;

impl ArraySorter {
	/// Sorts the given array into ascending order and returns it.
	/// @param array the array to sort (may be null).
	/// @return the given array.
	/// @see Arrays#sort(byte[])
	pub fn sort(array: &[i8]) -> &[i8] {
		if array != null {
			Arrays::sort(array);
		}
		return array;
	}

	/// Sorts the given array into ascending order and returns it.
	/// @param array the array to sort (may be null).
	/// @return the given array.
	/// @see Arrays#sort(char[])
	pub fn sort(array: &[u16]) -> &[u16] {
		if array != null {
			Arrays::sort(array);
		}
		return array;
	}

	/// Sorts the given array into ascending order and returns it.
	/// @param array the array to sort (may be null).
	/// @return the given array.
	/// @see Arrays#sort(double[])
	pub fn sort(array: &[f64]) -> &[f64] {
		if array != null {
			Arrays::sort(array);
		}
		return array;
	}

	/// Sorts the given array into ascending order and returns it.
	/// @param array the array to sort (may be null).
	/// @return the given array.
	/// @see Arrays#sort(float[])
	pub fn sort(array: &[f32]) -> &[f32] {
		if array != null {
			Arrays::sort(array);
		}
		return array;
	}

	/// Sorts the given array into ascending order and returns it.
	/// @param array the array to sort (may be null).
	/// @return the given array.
	/// @see Arrays#sort(int[])
	pub fn sort(array: &[i32]) -> &[i32] {
		if array != null {
			Arrays::sort(array);
		}
		return array;
	}

	/// Sorts the given array into ascending order and returns it.
	/// @param array the array to sort (may be null).
	/// @return the given array.
	/// @see Arrays#sort(long[])
	pub fn sort(array: &[i64]) -> &[i64] {
		if array != null {
			Arrays::sort(array);
		}
		return array;
	}

	/// Sorts the given array into ascending order and returns it.
	/// @param array the array to sort (may be null).
	/// @return the given array.
	/// @see Arrays#sort(short[])
	pub fn sort(array: &[i16]) -> &[i16] {
		if array != null {
			Arrays::sort(array);
		}
		return array;
	}

	/// Sorts the given array into ascending order and returns it.
	/// @param <T> the array type.
	/// @param array the array to sort (may be null).
	/// @return the given array.
	/// @see Arrays#sort(Object[])
	pub fn sort<T>(array: &[T]) -> &[T] {
		if array != null {
			Arrays::sort(array);
		}
		return array;
	}

	/// Sorts the given array into ascending order and returns it.
	/// @param <T> the array type.
	/// @param array the array to sort (may be null).
	/// @param comparator the comparator to determine the order of the array. A {@code null} value uses the elements'
	/// {@link Comparable natural ordering}.
	/// @return the given array.
	/// @see Arrays#sort(Object[])
	pub fn sort<T>(array: &[T], comparator: &java::util::Comparator) -> &[T] {
		if array != null {
			Arrays::sort(array, comparator);
		}
		return array;
	}

	pub fn new() -> crate::org::apache::commons::lang3::array_sorter::ArraySorter {
		let mut self_ = ArraySorter;
	// empty
		self_
	}
}