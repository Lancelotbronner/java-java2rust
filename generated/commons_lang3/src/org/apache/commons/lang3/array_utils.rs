use java::lang::reflect::Array;
use java::lang::reflect::Field;
use java::lang::reflect::Method;
use java::lang::reflect::Type;
use java::security::SecureRandom;
use java::util::Arrays;
use java::util::BitSet;
use java::util::Comparator;
use java::util::Date;
use java::util::HashMap;
use java::util::Map;
use java::util::Objects;
use java::util::Random;
use java::util::concurrent::ThreadLocalRandom;
use java::util::function::Function;
use java::util::function::IntFunction;
use java::util::function::Supplier;
use crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder;
use crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder;
use crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder;
use crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle;
use crate::org::apache::commons::lang3::function::failable_function::FailableFunction;
use crate::org::apache::commons::lang3::mutable::mutable_int::MutableInt;
use crate::org::apache::commons::lang3::stream::int_streams::IntStreams;
use crate::org::apache::commons::lang3::stream::streams::Streams;

/// Operations on arrays, primitive arrays (like {@code int[]}) and
/// primitive wrapper arrays (like {@code Integer[]}).
/// <p>
/// This class tries to handle {@code null} input gracefully.
/// An exception will not be thrown for a {@code null}
/// array input. However, an Object array that contains a {@code null}
/// element may throw an exception. Each method documents its behavior.
/// </p>
/// <p>
/// #ThreadSafe#
/// </p>
/// @since 2.0
pub struct ArrayUtils;

impl ArrayUtils {
	pub const INDEX_NOT_FOUND: i32 = -1;

	/// Copies the given array and adds the given element at the end of the new array.
	/// <p>
	/// The new array contains the same elements of the input
	/// array plus the given element in the last position. The component type of
	/// the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add(null, true)          = [true]
	/// ArrayUtils.add([true], false)       = [true, false]
	/// ArrayUtils.add([true, false], true) = [true, false, true]
	/// </pre>
	/// @param array  the array to copy and add the element to, may be {@code null}
	/// @param element  the object to add at the last index of the new array
	/// @return A new array containing the existing elements plus the new element
	/// @since 2.1
	pub fn add(array: &[bool], element: bool) -> &[bool] {
		/* final */ let new_array: [bool; _] = crate::org::apache::commons::lang3::array_utils::ArrayUtils::copy_array_grow1(array, Boolean::TYPE) as [bool; _];
		new_array[new_array.length - 1] = element;
		return new_array;
	}

	/// Inserts the specified element at the specified position in the array.
	/// Shifts the element currently at that position (if any) and any subsequent
	/// elements to the right (adds one to their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array plus the given element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add(null, 0, true)          = [true]
	/// ArrayUtils.add([true], 0, false)       = [false, true]
	/// ArrayUtils.add([false], 1, true)       = [false, true]
	/// ArrayUtils.add([true, false], 1, true) = [true, true, false]
	/// </pre>
	/// @param array  the array to add the element to, may be {@code null}
	/// @param index  the position of the new object
	/// @param element  the object to add
	/// @return A new array containing the existing elements and the new element
	/// @throws IndexOutOfBoundsException if the index is out of range (index &lt; 0 || index &gt; array.length).
	/// @deprecated this method has been superseded by {@link #insert(int, boolean[], boolean...)} and
	/// may be removed in a future release. Please note the handling of {@code null} input arrays differs
	/// in the new method: inserting {@code X} into a {@code null} array results in {@code null} not {@code X}.
	pub fn add(array: &[bool], index: i32, element: bool) -> &[bool] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, index, &Boolean::valueOf(element), Boolean::TYPE)? as [bool; _];
	}

	/// Copies the given array and adds the given element at the end of the new array.
	/// <p>
	/// The new array contains the same elements of the input
	/// array plus the given element in the last position. The component type of
	/// the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add(null, 0)   = [0]
	/// ArrayUtils.add([1], 0)    = [1, 0]
	/// ArrayUtils.add([1, 0], 1) = [1, 0, 1]
	/// </pre>
	/// @param array  the array to copy and add the element to, may be {@code null}
	/// @param element  the object to add at the last index of the new array
	/// @return A new array containing the existing elements plus the new element
	/// @since 2.1
	pub fn add(array: &[i8], element: i8) -> &[i8] {
		/* final */ let new_array: [i8; _] = crate::org::apache::commons::lang3::array_utils::ArrayUtils::copy_array_grow1(array, Byte::TYPE) as [i8; _];
		new_array[new_array.length - 1] = element;
		return new_array;
	}

	/// Inserts the specified element at the specified position in the array.
	/// Shifts the element currently at that position (if any) and any subsequent
	/// elements to the right (adds one to their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array plus the given element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add([1], 0, 2)         = [2, 1]
	/// ArrayUtils.add([2, 6], 2, 3)      = [2, 6, 3]
	/// ArrayUtils.add([2, 6], 0, 1)      = [1, 2, 6]
	/// ArrayUtils.add([2, 6, 3], 2, 1)   = [2, 6, 1, 3]
	/// </pre>
	/// @param array  the array to add the element to, may be {@code null}
	/// @param index  the position of the new object
	/// @param element  the object to add
	/// @return A new array containing the existing elements and the new element
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt; array.length).
	/// @deprecated this method has been superseded by {@link #insert(int, byte[], byte...)} and
	/// may be removed in a future release. Please note the handling of {@code null} input arrays differs
	/// in the new method: inserting {@code X} into a {@code null} array results in {@code null} not {@code X}.
	pub fn add(array: &[i8], index: i32, element: i8) -> &[i8] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, index, &Byte::valueOf(element), Byte::TYPE)? as [i8; _];
	}

	/// Copies the given array and adds the given element at the end of the new array.
	/// <p>
	/// The new array contains the same elements of the input
	/// array plus the given element in the last position. The component type of
	/// the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add(null, '0')       = ['0']
	/// ArrayUtils.add(['1'], '0')      = ['1', '0']
	/// ArrayUtils.add(['1', '0'], '1') = ['1', '0', '1']
	/// </pre>
	/// @param array  the array to copy and add the element to, may be {@code null}
	/// @param element  the object to add at the last index of the new array
	/// @return A new array containing the existing elements plus the new element
	/// @since 2.1
	pub fn add(array: &[u16], element: u16) -> &[u16] {
		/* final */ let new_array: [char; _] = crate::org::apache::commons::lang3::array_utils::ArrayUtils::copy_array_grow1(array, Character::TYPE) as [char; _];
		new_array[new_array.length - 1] = element;
		return new_array;
	}

	/// Inserts the specified element at the specified position in the array.
	/// Shifts the element currently at that position (if any) and any subsequent
	/// elements to the right (adds one to their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array plus the given element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add(null, 0, 'a')            = ['a']
	/// ArrayUtils.add(['a'], 0, 'b')           = ['b', 'a']
	/// ArrayUtils.add(['a', 'b'], 0, 'c')      = ['c', 'a', 'b']
	/// ArrayUtils.add(['a', 'b'], 1, 'k')      = ['a', 'k', 'b']
	/// ArrayUtils.add(['a', 'b', 'c'], 1, 't') = ['a', 't', 'b', 'c']
	/// </pre>
	/// @param array  the array to add the element to, may be {@code null}
	/// @param index  the position of the new object
	/// @param element  the object to add
	/// @return A new array containing the existing elements and the new element
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt; array.length).
	/// @deprecated this method has been superseded by {@link #insert(int, char[], char...)} and
	/// may be removed in a future release. Please note the handling of {@code null} input arrays differs
	/// in the new method: inserting {@code X} into a {@code null} array results in {@code null} not {@code X}.
	pub fn add(array: &[u16], index: i32, element: u16) -> &[u16] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, index, &Character::valueOf(element), Character::TYPE)? as [char; _];
	}

	/// Copies the given array and adds the given element at the end of the new array.
	/// <p>
	/// The new array contains the same elements of the input
	/// array plus the given element in the last position. The component type of
	/// the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add(null, 0)   = [0]
	/// ArrayUtils.add([1], 0)    = [1, 0]
	/// ArrayUtils.add([1, 0], 1) = [1, 0, 1]
	/// </pre>
	/// @param array  the array to copy and add the element to, may be {@code null}
	/// @param element  the object to add at the last index of the new array
	/// @return A new array containing the existing elements plus the new element
	/// @since 2.1
	pub fn add(array: &[f64], element: f64) -> &[f64] {
		/* final */ let new_array: [f64; _] = crate::org::apache::commons::lang3::array_utils::ArrayUtils::copy_array_grow1(array, Double::TYPE) as [f64; _];
		new_array[new_array.length - 1] = element;
		return new_array;
	}

	/// Inserts the specified element at the specified position in the array.
	/// Shifts the element currently at that position (if any) and any subsequent
	/// elements to the right (adds one to their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array plus the given element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add([1.1], 0, 2.2)              = [2.2, 1.1]
	/// ArrayUtils.add([2.3, 6.4], 2, 10.5)        = [2.3, 6.4, 10.5]
	/// ArrayUtils.add([2.6, 6.7], 0, -4.8)        = [-4.8, 2.6, 6.7]
	/// ArrayUtils.add([2.9, 6.0, 0.3], 2, 1.0)    = [2.9, 6.0, 1.0, 0.3]
	/// </pre>
	/// @param array  the array to add the element to, may be {@code null}
	/// @param index  the position of the new object
	/// @param element  the object to add
	/// @return A new array containing the existing elements and the new element
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt; array.length).
	/// @deprecated this method has been superseded by {@link #insert(int, double[], double...)} and
	/// may be removed in a future release. Please note the handling of {@code null} input arrays differs
	/// in the new method: inserting {@code X} into a {@code null} array results in {@code null} not {@code X}.
	pub fn add(array: &[f64], index: i32, element: f64) -> &[f64] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, index, &Double::valueOf(element), Double::TYPE)? as [f64; _];
	}

	/// Copies the given array and adds the given element at the end of the new array.
	/// <p>
	/// The new array contains the same elements of the input
	/// array plus the given element in the last position. The component type of
	/// the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add(null, 0)   = [0]
	/// ArrayUtils.add([1], 0)    = [1, 0]
	/// ArrayUtils.add([1, 0], 1) = [1, 0, 1]
	/// </pre>
	/// @param array  the array to copy and add the element to, may be {@code null}
	/// @param element  the object to add at the last index of the new array
	/// @return A new array containing the existing elements plus the new element
	/// @since 2.1
	pub fn add(array: &[f32], element: f32) -> &[f32] {
		/* final */ let new_array: [f32; _] = crate::org::apache::commons::lang3::array_utils::ArrayUtils::copy_array_grow1(array, Float::TYPE) as [f32; _];
		new_array[new_array.length - 1] = element;
		return new_array;
	}

	/// Inserts the specified element at the specified position in the array.
	/// Shifts the element currently at that position (if any) and any subsequent
	/// elements to the right (adds one to their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array plus the given element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add([1.1f], 0, 2.2f)               = [2.2f, 1.1f]
	/// ArrayUtils.add([2.3f, 6.4f], 2, 10.5f)        = [2.3f, 6.4f, 10.5f]
	/// ArrayUtils.add([2.6f, 6.7f], 0, -4.8f)        = [-4.8f, 2.6f, 6.7f]
	/// ArrayUtils.add([2.9f, 6.0f, 0.3f], 2, 1.0f)   = [2.9f, 6.0f, 1.0f, 0.3f]
	/// </pre>
	/// @param array  the array to add the element to, may be {@code null}
	/// @param index  the position of the new object
	/// @param element  the object to add
	/// @return A new array containing the existing elements and the new element
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt; array.length).
	/// @deprecated this method has been superseded by {@link #insert(int, float[], float...)} and
	/// may be removed in a future release. Please note the handling of {@code null} input arrays differs
	/// in the new method: inserting {@code X} into a {@code null} array results in {@code null} not {@code X}.
	pub fn add(array: &[f32], index: i32, element: f32) -> &[f32] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, index, &Float::valueOf(element), Float::TYPE)? as [f32; _];
	}

	/// Copies the given array and adds the given element at the end of the new array.
	/// <p>
	/// The new array contains the same elements of the input
	/// array plus the given element in the last position. The component type of
	/// the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add(null, 0)   = [0]
	/// ArrayUtils.add([1], 0)    = [1, 0]
	/// ArrayUtils.add([1, 0], 1) = [1, 0, 1]
	/// </pre>
	/// @param array  the array to copy and add the element to, may be {@code null}
	/// @param element  the object to add at the last index of the new array
	/// @return A new array containing the existing elements plus the new element
	/// @since 2.1
	pub fn add(array: &[i32], element: i32) -> &[i32] {
		/* final */ let new_array: [i32; _] = crate::org::apache::commons::lang3::array_utils::ArrayUtils::copy_array_grow1(array, Integer::TYPE) as [i32; _];
		new_array[new_array.length - 1] = element;
		return new_array;
	}

	/// Inserts the specified element at the specified position in the array.
	/// Shifts the element currently at that position (if any) and any subsequent
	/// elements to the right (adds one to their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array plus the given element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add([1], 0, 2)         = [2, 1]
	/// ArrayUtils.add([2, 6], 2, 10)     = [2, 6, 10]
	/// ArrayUtils.add([2, 6], 0, -4)     = [-4, 2, 6]
	/// ArrayUtils.add([2, 6, 3], 2, 1)   = [2, 6, 1, 3]
	/// </pre>
	/// @param array  the array to add the element to, may be {@code null}
	/// @param index  the position of the new object
	/// @param element  the object to add
	/// @return A new array containing the existing elements and the new element
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt; array.length).
	/// @deprecated this method has been superseded by {@link #insert(int, int[], int...)} and
	/// may be removed in a future release. Please note the handling of {@code null} input arrays differs
	/// in the new method: inserting {@code X} into a {@code null} array results in {@code null} not {@code X}.
	pub fn add(array: &[i32], index: i32, element: i32) -> &[i32] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, index, &Integer::valueOf(element), Integer::TYPE)? as [i32; _];
	}

	/// Inserts the specified element at the specified position in the array.
	/// Shifts the element currently at that position (if any) and any subsequent
	/// elements to the right (adds one to their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array plus the given element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add([1L], 0, 2L)           = [2L, 1L]
	/// ArrayUtils.add([2L, 6L], 2, 10L)      = [2L, 6L, 10L]
	/// ArrayUtils.add([2L, 6L], 0, -4L)      = [-4L, 2L, 6L]
	/// ArrayUtils.add([2L, 6L, 3L], 2, 1L)   = [2L, 6L, 1L, 3L]
	/// </pre>
	/// @param array  the array to add the element to, may be {@code null}
	/// @param index  the position of the new object
	/// @param element  the object to add
	/// @return A new array containing the existing elements and the new element
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt; array.length).
	/// @deprecated this method has been superseded by {@link #insert(int, long[], long...)} and
	/// may be removed in a future release. Please note the handling of {@code null} input arrays differs
	/// in the new method: inserting {@code X} into a {@code null} array results in {@code null} not {@code X}.
	pub fn add(array: &[i64], index: i32, element: i64) -> &[i64] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, index, &Long::valueOf(element), Long::TYPE)? as [i64; _];
	}

	/// Copies the given array and adds the given element at the end of the new array.
	/// <p>
	/// The new array contains the same elements of the input
	/// array plus the given element in the last position. The component type of
	/// the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add(null, 0)   = [0]
	/// ArrayUtils.add([1], 0)    = [1, 0]
	/// ArrayUtils.add([1, 0], 1) = [1, 0, 1]
	/// </pre>
	/// @param array  the array to copy and add the element to, may be {@code null}
	/// @param element  the object to add at the last index of the new array
	/// @return A new array containing the existing elements plus the new element
	/// @since 2.1
	pub fn add(array: &[i64], element: i64) -> &[i64] {
		/* final */ let new_array: [i64; _] = crate::org::apache::commons::lang3::array_utils::ArrayUtils::copy_array_grow1(array, Long::TYPE) as [i64; _];
		new_array[new_array.length - 1] = element;
		return new_array;
	}

	/// Underlying implementation of add(array, index, element) methods.
	/// The last parameter is the class, which may not equal element.getClass
	/// for primitives.
	/// @param array  the array to add the element to, may be {@code null}
	/// @param index  the position of the new object
	/// @param element  the object to add
	/// @param clazz the type of the element being added
	/// @return A new array containing the existing elements and the new element
	fn add(array: &java::lang::Object, index: i32, element: &java::lang::Object, clazz: &java::lang::Class) -> java::lang::Object {
		if array == null {
			if index != 0 {
				return Err(IndexOutOfBoundsException::new("Index: " + index + ", Length: 0"));
			}
			/* final */ let joined_array: Object = Array::newInstance(clazz, 1);
			Array::set(joined_array, 0, element);
			return joined_array;
		}
		/* final */ let length: i32 = Array::getLength(array);
		if index > length || index < 0 {
			return Err(IndexOutOfBoundsException::new("Index: " + index + ", Length: " + length));
		}
		/* final */ let result: Object = crate::org::apache::commons::lang3::array_utils::ArrayUtils::arraycopy(array, 0, 0, index, || Array::newInstance(clazz, length + 1));
		Array::set(result, index, element);
		if index < length {
			System::arraycopy(array, index, result, index + 1, length - index);
		}
		return result;
	}

	/// Inserts the specified element at the specified position in the array.
	/// Shifts the element currently at that position (if any) and any subsequent
	/// elements to the right (adds one to their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array plus the given element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add([1], 0, 2)         = [2, 1]
	/// ArrayUtils.add([2, 6], 2, 10)     = [2, 6, 10]
	/// ArrayUtils.add([2, 6], 0, -4)     = [-4, 2, 6]
	/// ArrayUtils.add([2, 6, 3], 2, 1)   = [2, 6, 1, 3]
	/// </pre>
	/// @param array  the array to add the element to, may be {@code null}
	/// @param index  the position of the new object
	/// @param element  the object to add
	/// @return A new array containing the existing elements and the new element
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt; array.length).
	/// @deprecated this method has been superseded by {@link #insert(int, short[], short...)} and
	/// may be removed in a future release. Please note the handling of {@code null} input arrays differs
	/// in the new method: inserting {@code X} into a {@code null} array results in {@code null} not {@code X}.
	pub fn add(array: &[i16], index: i32, element: i16) -> &[i16] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, index, &Short::valueOf(element), Short::TYPE)? as [i16; _];
	}

	/// Copies the given array and adds the given element at the end of the new array.
	/// <p>
	/// The new array contains the same elements of the input
	/// array plus the given element in the last position. The component type of
	/// the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add(null, 0)   = [0]
	/// ArrayUtils.add([1], 0)    = [1, 0]
	/// ArrayUtils.add([1, 0], 1) = [1, 0, 1]
	/// </pre>
	/// @param array  the array to copy and add the element to, may be {@code null}
	/// @param element  the object to add at the last index of the new array
	/// @return A new array containing the existing elements plus the new element
	/// @since 2.1
	pub fn add(array: &[i16], element: i16) -> &[i16] {
		/* final */ let new_array: [i16; _] = crate::org::apache::commons::lang3::array_utils::ArrayUtils::copy_array_grow1(array, Short::TYPE) as [i16; _];
		new_array[new_array.length - 1] = element;
		return new_array;
	}

	/// Inserts the specified element at the specified position in the array.
	/// Shifts the element currently at that position (if any) and any subsequent
	/// elements to the right (adds one to their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array plus the given element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element.
	/// </p>
	/// <pre>
	/// ArrayUtils.add(null, 0, null)      = IllegalArgumentException
	/// ArrayUtils.add(null, 0, "a")       = ["a"]
	/// ArrayUtils.add(["a"], 1, null)     = ["a", null]
	/// ArrayUtils.add(["a"], 1, "b")      = ["a", "b"]
	/// ArrayUtils.add(["a", "b"], 3, "c") = ["a", "b", "c"]
	/// </pre>
	/// @param <T> the component type of the array
	/// @param array  the array to add the element to, may be {@code null}
	/// @param index  the position of the new object
	/// @param element  the object to add
	/// @return A new array containing the existing elements and the new element
	/// @throws IndexOutOfBoundsException if the index is out of range (index &lt; 0 || index &gt; array.length).
	/// @throws IllegalArgumentException if both array and element are null
	/// @deprecated this method has been superseded by {@link #insert(int, Object[], Object...) insert(int, T[], T...)} and
	/// may be removed in a future release. Please note the handling of {@code null} input arrays differs
	/// in the new method: inserting {@code X} into a {@code null} array results in {@code null} not {@code X}.
	pub fn add<T>(array: &[T], index: i32, element: T) -> &[T] {
		/* final */ let mut clazz: Class;
		if array != null {
			clazz = crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_component_type(array);
		} else if element != null {
			clazz = ObjectUtils::get_class(element);
		} else {
			return Err(IllegalArgumentException::new("Array and element cannot both be null"));
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, index, element, clazz)? as [T; _];
	}

	/// Copies the given array and adds the given element at the end of the new array.
	/// <p>
	/// The new array contains the same elements of the input
	/// array plus the given element in the last position. The component type of
	/// the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned
	/// whose component type is the same as the element, unless the element itself is null,
	/// in which case the return type is Object[]
	/// </p>
	/// <pre>
	/// ArrayUtils.add(null, null)      = IllegalArgumentException
	/// ArrayUtils.add(null, "a")       = ["a"]
	/// ArrayUtils.add(["a"], null)     = ["a", null]
	/// ArrayUtils.add(["a"], "b")      = ["a", "b"]
	/// ArrayUtils.add(["a", "b"], "c") = ["a", "b", "c"]
	/// </pre>
	/// @param <T> the component type of the array
	/// @param array  the array to "add" the element to, may be {@code null}
	/// @param element  the object to add, may be {@code null}
	/// @return A new array containing the existing elements plus the new element
	/// The returned array type will be that of the input array (unless null),
	/// in which case it will have the same type as the element.
	/// If both are null, an IllegalArgumentException is thrown
	/// @throws IllegalArgumentException if both arguments are null
	/// @since 2.1
	pub fn add<T>(array: &[T], element: T) -> &[T] {
		/* final */ let mut r#type: Class;
		if array != null {
			r#type = array.getClass().getComponentType();
		} else if element != null {
			r#type = element.getClass();
		} else {
			return Err(IllegalArgumentException::new("Arguments cannot both be null"));
		}
		/* final */ let new_array: [T; _] = crate::org::apache::commons::lang3::array_utils::ArrayUtils::copy_array_grow1(array, r#type) as [T; _];
		new_array[new_array.length - 1] = element;
		return new_array;
	}

	/// Adds all the elements of the given arrays into a new array.
	/// <p>
	/// The new array contains all of the element of {@code array1} followed
	/// by all of the elements {@code array2}. When an array is returned, it is always
	/// a new array.
	/// </p>
	/// <pre>
	/// ArrayUtils.addAll(array1, null)   = cloned copy of array1
	/// ArrayUtils.addAll(null, array2)   = cloned copy of array2
	/// ArrayUtils.addAll([], [])         = []
	/// ArrayUtils.addAll(null, null)     = null
	/// </pre>
	/// @param array1  the first array whose elements are added to the new array.
	/// @param array2  the second array whose elements are added to the new array.
	/// @return The new boolean[] array or {@code null}.
	/// @since 2.1
	pub fn add_all(array1: &[bool], array2: &[bool]) -> &[bool] {
		if array1 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array2);
		}
		if array2 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array1);
		}
		/* final */ let joined_array: [bool; array1.length + array2.length] = [false; array1.length + array2.length];
		System::arraycopy(array1, 0, joined_array, 0, array1.length);
		System::arraycopy(array2, 0, joined_array, array1.length, array2.length);
		return joined_array;
	}

	/// Adds all the elements of the given arrays into a new array.
	/// <p>
	/// The new array contains all of the element of {@code array1} followed
	/// by all of the elements {@code array2}. When an array is returned, it is always
	/// a new array.
	/// </p>
	/// <pre>
	/// ArrayUtils.addAll(array1, null)   = cloned copy of array1
	/// ArrayUtils.addAll(null, array2)   = cloned copy of array2
	/// ArrayUtils.addAll([], [])         = []
	/// ArrayUtils.addAll(null, null)     = null
	/// </pre>
	/// @param array1  the first array whose elements are added to the new array.
	/// @param array2  the second array whose elements are added to the new array.
	/// @return The new byte[] array or {@code null}.
	/// @since 2.1
	pub fn add_all(array1: &[i8], array2: &[i8]) -> &[i8] {
		if array1 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array2);
		}
		if array2 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array1);
		}
		/* final */ let joined_array: [i8; array1.length + array2.length] = [0; array1.length + array2.length];
		System::arraycopy(array1, 0, joined_array, 0, array1.length);
		System::arraycopy(array2, 0, joined_array, array1.length, array2.length);
		return joined_array;
	}

	/// Adds all the elements of the given arrays into a new array.
	/// <p>
	/// The new array contains all of the element of {@code array1} followed
	/// by all of the elements {@code array2}. When an array is returned, it is always
	/// a new array.
	/// </p>
	/// <pre>
	/// ArrayUtils.addAll(array1, null)   = cloned copy of array1
	/// ArrayUtils.addAll(null, array2)   = cloned copy of array2
	/// ArrayUtils.addAll([], [])         = []
	/// ArrayUtils.addAll(null, null)     = null
	/// </pre>
	/// @param array1  the first array whose elements are added to the new array.
	/// @param array2  the second array whose elements are added to the new array.
	/// @return The new char[] array or {@code null}.
	/// @since 2.1
	pub fn add_all(array1: &[u16], array2: &[u16]) -> &[u16] {
		if array1 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array2);
		}
		if array2 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array1);
		}
		/* final */ let joined_array: [Option<char>; array1.length + array2.length] = [None; array1.length + array2.length];
		System::arraycopy(array1, 0, joined_array, 0, array1.length);
		System::arraycopy(array2, 0, joined_array, array1.length, array2.length);
		return joined_array;
	}

	/// Adds all the elements of the given arrays into a new array.
	/// <p>
	/// The new array contains all of the element of {@code array1} followed
	/// by all of the elements {@code array2}. When an array is returned, it is always
	/// a new array.
	/// </p>
	/// <pre>
	/// ArrayUtils.addAll(array1, null)   = cloned copy of array1
	/// ArrayUtils.addAll(null, array2)   = cloned copy of array2
	/// ArrayUtils.addAll([], [])         = []
	/// ArrayUtils.addAll(null, null)     = null
	/// </pre>
	/// @param array1  the first array whose elements are added to the new array.
	/// @param array2  the second array whose elements are added to the new array.
	/// @return The new double[] array or {@code null}.
	/// @since 2.1
	pub fn add_all(array1: &[f64], array2: &[f64]) -> &[f64] {
		if array1 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array2);
		}
		if array2 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array1);
		}
		/* final */ let joined_array: [f64; array1.length + array2.length] = [0.0; array1.length + array2.length];
		System::arraycopy(array1, 0, joined_array, 0, array1.length);
		System::arraycopy(array2, 0, joined_array, array1.length, array2.length);
		return joined_array;
	}

	/// Adds all the elements of the given arrays into a new array.
	/// <p>
	/// The new array contains all of the element of {@code array1} followed
	/// by all of the elements {@code array2}. When an array is returned, it is always
	/// a new array.
	/// </p>
	/// <pre>
	/// ArrayUtils.addAll(array1, null)   = cloned copy of array1
	/// ArrayUtils.addAll(null, array2)   = cloned copy of array2
	/// ArrayUtils.addAll([], [])         = []
	/// ArrayUtils.addAll(null, null)     = null
	/// </pre>
	/// @param array1  the first array whose elements are added to the new array.
	/// @param array2  the second array whose elements are added to the new array.
	/// @return The new float[] array or {@code null}.
	/// @since 2.1
	pub fn add_all(array1: &[f32], array2: &[f32]) -> &[f32] {
		if array1 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array2);
		}
		if array2 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array1);
		}
		/* final */ let joined_array: [f32; array1.length + array2.length] = [0.0; array1.length + array2.length];
		System::arraycopy(array1, 0, joined_array, 0, array1.length);
		System::arraycopy(array2, 0, joined_array, array1.length, array2.length);
		return joined_array;
	}

	/// Adds all the elements of the given arrays into a new array.
	/// <p>
	/// The new array contains all of the element of {@code array1} followed
	/// by all of the elements {@code array2}. When an array is returned, it is always
	/// a new array.
	/// </p>
	/// <pre>
	/// ArrayUtils.addAll(array1, null)   = cloned copy of array1
	/// ArrayUtils.addAll(null, array2)   = cloned copy of array2
	/// ArrayUtils.addAll([], [])         = []
	/// ArrayUtils.addAll(null, null)     = null
	/// </pre>
	/// @param array1  the first array whose elements are added to the new array.
	/// @param array2  the second array whose elements are added to the new array.
	/// @return The new int[] array or {@code null}.
	/// @since 2.1
	pub fn add_all(array1: &[i32], array2: &[i32]) -> &[i32] {
		if array1 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array2);
		}
		if array2 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array1);
		}
		/* final */ let joined_array: [i32; array1.length + array2.length] = [0; array1.length + array2.length];
		System::arraycopy(array1, 0, joined_array, 0, array1.length);
		System::arraycopy(array2, 0, joined_array, array1.length, array2.length);
		return joined_array;
	}

	/// Adds all the elements of the given arrays into a new array.
	/// <p>
	/// The new array contains all of the element of {@code array1} followed
	/// by all of the elements {@code array2}. When an array is returned, it is always
	/// a new array.
	/// </p>
	/// <pre>
	/// ArrayUtils.addAll(array1, null)   = cloned copy of array1
	/// ArrayUtils.addAll(null, array2)   = cloned copy of array2
	/// ArrayUtils.addAll([], [])         = []
	/// ArrayUtils.addAll(null, null)     = null
	/// </pre>
	/// @param array1  the first array whose elements are added to the new array.
	/// @param array2  the second array whose elements are added to the new array.
	/// @return The new long[] array or {@code null}.
	/// @since 2.1
	pub fn add_all(array1: &[i64], array2: &[i64]) -> &[i64] {
		if array1 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array2);
		}
		if array2 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array1);
		}
		/* final */ let joined_array: [i64; array1.length + array2.length] = [0; array1.length + array2.length];
		System::arraycopy(array1, 0, joined_array, 0, array1.length);
		System::arraycopy(array2, 0, joined_array, array1.length, array2.length);
		return joined_array;
	}

	/// Adds all the elements of the given arrays into a new array.
	/// <p>
	/// The new array contains all of the element of {@code array1} followed
	/// by all of the elements {@code array2}. When an array is returned, it is always
	/// a new array.
	/// </p>
	/// <pre>
	/// ArrayUtils.addAll(array1, null)   = cloned copy of array1
	/// ArrayUtils.addAll(null, array2)   = cloned copy of array2
	/// ArrayUtils.addAll([], [])         = []
	/// ArrayUtils.addAll(null, null)     = null
	/// </pre>
	/// @param array1  the first array whose elements are added to the new array.
	/// @param array2  the second array whose elements are added to the new array.
	/// @return The new short[] array or {@code null}.
	/// @since 2.1
	pub fn add_all(array1: &[i16], array2: &[i16]) -> &[i16] {
		if array1 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array2);
		}
		if array2 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array1);
		}
		/* final */ let joined_array: [i16; array1.length + array2.length] = [0; array1.length + array2.length];
		System::arraycopy(array1, 0, joined_array, 0, array1.length);
		System::arraycopy(array2, 0, joined_array, array1.length, array2.length);
		return joined_array;
	}

	/// Adds all the elements of the given arrays into a new array.
	/// <p>
	/// The new array contains all of the element of {@code array1} followed
	/// by all of the elements {@code array2}. When an array is returned, it is always
	/// a new array.
	/// </p>
	/// <pre>
	/// ArrayUtils.addAll(null, null)     = null
	/// ArrayUtils.addAll(array1, null)   = cloned copy of array1
	/// ArrayUtils.addAll(null, array2)   = cloned copy of array2
	/// ArrayUtils.addAll([], [])         = []
	/// ArrayUtils.addAll(null, null)     = null
	/// ArrayUtils.addAll([null], [null]) = [null, null]
	/// ArrayUtils.addAll(["a", "b", "c"], ["1", "2", "3"]) = ["a", "b", "c", "1", "2", "3"]
	/// </pre>
	/// @param <T> the component type of the array
	/// @param array1  the first array whose elements are added to the new array, may be {@code null}
	/// @param array2  the second array whose elements are added to the new array, may be {@code null}
	/// @return The new array, {@code null} if both arrays are {@code null}.
	/// The type of the new array is the type of the first array,
	/// unless the first array is null, in which case the type is the same as the second array.
	/// @throws IllegalArgumentException if the array types are incompatible
	/// @since 2.1
	pub fn add_all<T>(array1: &[T], array2: &[T]) -> &[T] {
		if array1 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array2);
		}
		if array2 == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array1);
		}
		/* final */ let type1: Class = crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_component_type(array1);
		/* final */ let joined_array: [T; _] = crate::org::apache::commons::lang3::array_utils::ArrayUtils::arraycopy(array1, 0, 0, array1.length, || crate::org::apache::commons::lang3::array_utils::ArrayUtils::new_instance(type1, array1.length + array2.length));
		let r0 = 'try0: {
			System::arraycopy(array2, 0, joined_array, array1.length, array2.length);
			break 'try0 Ok(());
		};
		match r0 {
			Err(ase) if java::lang::instance_of::<ArrayStoreException>(ase) => {
				// Check if problem was due to incompatible types
				/* 
	             * We do this here, rather than before the copy because: - it would be a wasted check most of the time - safer, in case check turns out to be too
	             * strict
	             */ 
				/* final */ let type2: Class = array2.getClass().getComponentType();
				if !type1.isAssignableFrom(type2) {
					break 'try0 Err(IllegalArgumentException::new("Cannot store " + type2.getName() + " in an array of " + type1.getName(), ase));
				}
				// No, so rethrow original
				return Err(ase);
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return joined_array;
	}

	/// Copies the given array and adds the given element at the beginning of the new array.
	/// <p>
	/// The new array contains the same elements of the input array plus the given element in the first position. The
	/// component type of the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned whose component type is the same as the
	/// element.
	/// </p>
	/// <pre>
	/// ArrayUtils.addFirst(null, true)          = [true]
	/// ArrayUtils.addFirst([true], false)       = [false, true]
	/// ArrayUtils.addFirst([true, false], true) = [true, true, false]
	/// </pre>
	/// @param array the array to "add" the element to, may be {@code null}.
	/// @param element the object to add.
	/// @return A new array containing the existing elements plus the new element The returned array type will be that of
	/// the input array (unless null), in which case it will have the same type as the element.
	/// @since 3.10
	pub fn add_first(array: &[bool], element: bool) -> &[bool] {
		return if array == null { crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, element) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::insert(0, array, element)? };
	}

	/// Copies the given array and adds the given element at the beginning of the new array.
	/// <p>
	/// The new array contains the same elements of the input array plus the given element in the first position. The
	/// component type of the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned whose component type is the same as the
	/// element.
	/// </p>
	/// <pre>
	/// ArrayUtils.addFirst(null, 1)   = [1]
	/// ArrayUtils.addFirst([1], 0)    = [0, 1]
	/// ArrayUtils.addFirst([1, 0], 1) = [1, 1, 0]
	/// </pre>
	/// @param array the array to "add" the element to, may be {@code null}.
	/// @param element the object to add.
	/// @return A new array containing the existing elements plus the new element The returned array type will be that of
	/// the input array (unless null), in which case it will have the same type as the element.
	/// @since 3.10
	pub fn add_first(array: &[i8], element: i8) -> &[i8] {
		return if array == null { crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, element) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::insert(0, array, element)? };
	}

	/// Copies the given array and adds the given element at the beginning of the new array.
	/// <p>
	/// The new array contains the same elements of the input array plus the given element in the first position. The
	/// component type of the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned whose component type is the same as the
	/// element.
	/// </p>
	/// <pre>
	/// ArrayUtils.addFirst(null, '1')       = ['1']
	/// ArrayUtils.addFirst(['1'], '0')      = ['0', '1']
	/// ArrayUtils.addFirst(['1', '0'], '1') = ['1', '1', '0']
	/// </pre>
	/// @param array the array to "add" the element to, may be {@code null}.
	/// @param element the object to add.
	/// @return A new array containing the existing elements plus the new element The returned array type will be that of
	/// the input array (unless null), in which case it will have the same type as the element.
	/// @since 3.10
	pub fn add_first(array: &[u16], element: u16) -> &[u16] {
		return if array == null { crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, element) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::insert(0, array, element)? };
	}

	/// Copies the given array and adds the given element at the beginning of the new array.
	/// <p>
	/// The new array contains the same elements of the input array plus the given element in the first position. The
	/// component type of the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned whose component type is the same as the
	/// element.
	/// </p>
	/// <pre>
	/// ArrayUtils.addFirst(null, 1)   = [1]
	/// ArrayUtils.addFirst([1], 0)    = [0, 1]
	/// ArrayUtils.addFirst([1, 0], 1) = [1, 1, 0]
	/// </pre>
	/// @param array the array to "add" the element to, may be {@code null}.
	/// @param element the object to add.
	/// @return A new array containing the existing elements plus the new element The returned array type will be that of
	/// the input array (unless null), in which case it will have the same type as the element.
	/// @since 3.10
	pub fn add_first(array: &[f64], element: f64) -> &[f64] {
		return if array == null { crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, element) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::insert(0, array, element)? };
	}

	/// Copies the given array and adds the given element at the beginning of the new array.
	/// <p>
	/// The new array contains the same elements of the input array plus the given element in the first position. The
	/// component type of the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned whose component type is the same as the
	/// element.
	/// </p>
	/// <pre>
	/// ArrayUtils.addFirst(null, 1)   = [1]
	/// ArrayUtils.addFirst([1], 0)    = [0, 1]
	/// ArrayUtils.addFirst([1, 0], 1) = [1, 1, 0]
	/// </pre>
	/// @param array the array to "add" the element to, may be {@code null}.
	/// @param element the object to add.
	/// @return A new array containing the existing elements plus the new element The returned array type will be that of
	/// the input array (unless null), in which case it will have the same type as the element.
	/// @since 3.10
	pub fn add_first(array: &[f32], element: f32) -> &[f32] {
		return if array == null { crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, element) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::insert(0, array, element)? };
	}

	/// Copies the given array and adds the given element at the beginning of the new array.
	/// <p>
	/// The new array contains the same elements of the input array plus the given element in the first position. The
	/// component type of the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned whose component type is the same as the
	/// element.
	/// </p>
	/// <pre>
	/// ArrayUtils.addFirst(null, 1)   = [1]
	/// ArrayUtils.addFirst([1], 0)    = [0, 1]
	/// ArrayUtils.addFirst([1, 0], 1) = [1, 1, 0]
	/// </pre>
	/// @param array the array to "add" the element to, may be {@code null}.
	/// @param element the object to add.
	/// @return A new array containing the existing elements plus the new element The returned array type will be that of
	/// the input array (unless null), in which case it will have the same type as the element.
	/// @since 3.10
	pub fn add_first(array: &[i32], element: i32) -> &[i32] {
		return if array == null { crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, element) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::insert(0, array, element)? };
	}

	/// Copies the given array and adds the given element at the beginning of the new array.
	/// <p>
	/// The new array contains the same elements of the input array plus the given element in the first position. The
	/// component type of the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned whose component type is the same as the
	/// element.
	/// </p>
	/// <pre>
	/// ArrayUtils.addFirst(null, 1)   = [1]
	/// ArrayUtils.addFirst([1], 0)    = [0, 1]
	/// ArrayUtils.addFirst([1, 0], 1) = [1, 1, 0]
	/// </pre>
	/// @param array the array to "add" the element to, may be {@code null}.
	/// @param element the object to add.
	/// @return A new array containing the existing elements plus the new element The returned array type will be that of
	/// the input array (unless null), in which case it will have the same type as the element.
	/// @since 3.10
	pub fn add_first(array: &[i64], element: i64) -> &[i64] {
		return if array == null { crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, element) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::insert(0, array, element)? };
	}

	/// Copies the given array and adds the given element at the beginning of the new array.
	/// <p>
	/// The new array contains the same elements of the input array plus the given element in the first position. The
	/// component type of the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned whose component type is the same as the
	/// element.
	/// </p>
	/// <pre>
	/// ArrayUtils.addFirst(null, 1)   = [1]
	/// ArrayUtils.addFirst([1], 0)    = [0, 1]
	/// ArrayUtils.addFirst([1, 0], 1) = [1, 1, 0]
	/// </pre>
	/// @param array the array to "add" the element to, may be {@code null}.
	/// @param element the object to add.
	/// @return A new array containing the existing elements plus the new element The returned array type will be that of
	/// the input array (unless null), in which case it will have the same type as the element.
	/// @since 3.10
	pub fn add_first(array: &[i16], element: i16) -> &[i16] {
		return if array == null { crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, element) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::insert(0, array, element)? };
	}

	/// Copies the given array and adds the given element at the beginning of the new array.
	/// <p>
	/// The new array contains the same elements of the input array plus the given element in the first position. The
	/// component type of the new array is the same as that of the input array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, a new one element array is returned whose component type is the same as the
	/// element, unless the element itself is null, in which case the return type is Object[]
	/// </p>
	/// <pre>
	/// ArrayUtils.addFirst(null, null)      = IllegalArgumentException
	/// ArrayUtils.addFirst(null, "a")       = ["a"]
	/// ArrayUtils.addFirst(["a"], null)     = [null, "a"]
	/// ArrayUtils.addFirst(["a"], "b")      = ["b", "a"]
	/// ArrayUtils.addFirst(["a", "b"], "c") = ["c", "a", "b"]
	/// </pre>
	/// @param <T> the component type of the array
	/// @param array the array to "add" the element to, may be {@code null}
	/// @param element the object to add, may be {@code null}
	/// @return A new array containing the existing elements plus the new element The returned array type will be that of
	/// the input array (unless null), in which case it will have the same type as the element. If both are null,
	/// an IllegalArgumentException is thrown
	/// @throws IllegalArgumentException if both arguments are null
	/// @since 3.10
	pub fn add_first<T>(array: &[T], element: T) -> &[T] {
		return if array == null { crate::org::apache::commons::lang3::array_utils::ArrayUtils::add(array, element) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::insert(0, array, element)? };
	}

	/// A fluent version of {@link System#arraycopy(Object, int, Object, int, int)} that returns the destination array.
	/// @param <T>       the type.
	/// @param source    the source array.
	/// @param sourcePos starting position in the source array.
	/// @param destPos   starting position in the destination data.
	/// @param length    the number of array elements to be copied.
	/// @param allocator allocates the array to populate and return.
	/// @return dest
	/// @throws IndexOutOfBoundsException if copying would cause access of data outside array bounds.
	/// @throws ArrayStoreException       if an element in the {@code src} array could not be stored into the {@code dest} array because of a type
	/// mismatch.
	/// @throws NullPointerException      if either {@code src} or {@code dest} is {@code null}.
	/// @since 3.15.0
	pub fn arraycopy<T>(source: T, source_pos: i32, dest_pos: i32, length: i32, allocator: &java::util::function::Function) -> T {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::arraycopy(source, source_pos, &allocator.apply(length), dest_pos, length);
	}

	/// A fluent version of {@link System#arraycopy(Object, int, Object, int, int)} that returns the destination array.
	/// @param <T>       the type.
	/// @param source    the source array.
	/// @param sourcePos starting position in the source array.
	/// @param destPos   starting position in the destination data.
	/// @param length    the number of array elements to be copied.
	/// @param allocator allocates the array to populate and return.
	/// @return dest
	/// @throws IndexOutOfBoundsException if copying would cause access of data outside array bounds.
	/// @throws ArrayStoreException       if an element in the {@code src} array could not be stored into the {@code dest} array because of a type
	/// mismatch.
	/// @throws NullPointerException      if either {@code src} or {@code dest} is {@code null}.
	/// @since 3.15.0
	pub fn arraycopy<T>(source: T, source_pos: i32, dest_pos: i32, length: i32, allocator: &java::util::function::Supplier) -> T {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::arraycopy(source, source_pos, &allocator.get(), dest_pos, length);
	}

	/// A fluent version of {@link System#arraycopy(Object, int, Object, int, int)} that returns the destination array.
	/// @param <T>       the type
	/// @param source    the source array.
	/// @param sourcePos starting position in the source array.
	/// @param dest      the destination array.
	/// @param destPos   starting position in the destination data.
	/// @param length    the number of array elements to be copied.
	/// @return dest
	/// @throws IndexOutOfBoundsException if copying would cause access of data outside array bounds.
	/// @throws ArrayStoreException       if an element in the {@code src} array could not be stored into the {@code dest} array because of a type
	/// mismatch.
	/// @throws NullPointerException      if either {@code src} or {@code dest} is {@code null}.
	/// @since 3.15.0
	pub fn arraycopy<T>(source: T, source_pos: i32, dest: T, dest_pos: i32, length: i32) -> T {
		System::arraycopy(source, source_pos, dest, dest_pos, length);
		return dest;
	}

	/// Clones an array or returns {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array the array to clone, may be {@code null}
	/// @return the cloned array, {@code null} if {@code null} input
	pub fn clone(array: &[bool]) -> &[bool] {
		return if array != null { array.clone() } else { null };
	}

	/// Clones an array or returns {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array the array to clone, may be {@code null}
	/// @return the cloned array, {@code null} if {@code null} input
	pub fn clone(array: &[i8]) -> &[i8] {
		return if array != null { array.clone() } else { null };
	}

	/// Clones an array or returns {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array the array to clone, may be {@code null}
	/// @return the cloned array, {@code null} if {@code null} input
	pub fn clone(array: &[u16]) -> &[u16] {
		return if array != null { array.clone() } else { null };
	}

	/// Clones an array or returns {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array the array to clone, may be {@code null}
	/// @return the cloned array, {@code null} if {@code null} input
	pub fn clone(array: &[f64]) -> &[f64] {
		return if array != null { array.clone() } else { null };
	}

	/// Clones an array or returns {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array the array to clone, may be {@code null}
	/// @return the cloned array, {@code null} if {@code null} input
	pub fn clone(array: &[f32]) -> &[f32] {
		return if array != null { array.clone() } else { null };
	}

	/// Clones an array or returns {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array the array to clone, may be {@code null}
	/// @return the cloned array, {@code null} if {@code null} input
	pub fn clone(array: &[i32]) -> &[i32] {
		return if array != null { array.clone() } else { null };
	}

	/// Clones an array or returns {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array the array to clone, may be {@code null}
	/// @return the cloned array, {@code null} if {@code null} input
	pub fn clone(array: &[i64]) -> &[i64] {
		return if array != null { array.clone() } else { null };
	}

	/// Clones an array or returns {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array the array to clone, may be {@code null}
	/// @return the cloned array, {@code null} if {@code null} input
	pub fn clone(array: &[i16]) -> &[i16] {
		return if array != null { array.clone() } else { null };
	}

	/// Shallow clones an array or returns {@code null}.
	/// <p>
	/// The objects in the array are not cloned, thus there is no special handling for multi-dimensional arrays.
	/// </p>
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param <T>   the component type of the array
	/// @param array the array to shallow clone, may be {@code null}
	/// @return the cloned array, {@code null} if {@code null} input
	pub fn clone<T>(array: &[T]) -> &[T] {
		return if array != null { array.clone() } else { null };
	}

	/// Checks if the value is in the given array.
	/// <p>
	/// The method returns {@code false} if a {@code null} array is passed in.
	/// </p>
	/// @param array  the array to search
	/// @param valueToFind  the value to find
	/// @return {@code true} if the array contains the object
	pub fn contains(array: &[bool], value_to_find: bool) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find) != crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Checks if the value is in the given array.
	/// <p>
	/// The method returns {@code false} if a {@code null} array is passed in.
	/// </p>
	/// <p>
	/// If the {@code array} elements you are searching implement {@link Comparator}, consider whether it is worth using
	/// {@link Arrays#sort(byte[])} and {@link Arrays#binarySearch(byte[], byte)}.
	/// </p>
	/// @param array  the array to search
	/// @param valueToFind  the value to find
	/// @return {@code true} if the array contains the object
	pub fn contains(array: &[i8], value_to_find: i8) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find) != crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Checks if the value is in the given array.
	/// <p>
	/// The method returns {@code false} if a {@code null} array is passed in.
	/// </p>
	/// <p>
	/// If the {@code array} elements you are searching implement {@link Comparator}, consider whether it is worth using
	/// {@link Arrays#sort(char[])} and {@link Arrays#binarySearch(char[], char)}.
	/// </p>
	/// @param array  the array to search
	/// @param valueToFind  the value to find
	/// @return {@code true} if the array contains the object
	/// @since 2.1
	pub fn contains(array: &[u16], value_to_find: u16) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find) != crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Checks if the value is in the given array.
	/// <p>
	/// The method returns {@code false} if a {@code null} array is passed in.
	/// </p>
	/// <p>
	/// If the {@code array} elements you are searching implement {@link Comparator}, consider whether it is worth using
	/// {@link Arrays#sort(double[])} and {@link Arrays#binarySearch(double[], double)}.
	/// </p>
	/// @param array  the array to search
	/// @param valueToFind  the value to find
	/// @return {@code true} if the array contains the object
	pub fn contains(array: &[f64], value_to_find: f64) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find) != crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Checks if a value falling within the given tolerance is in the
	/// given array.  If the array contains a value within the inclusive range
	/// defined by (value - tolerance) to (value + tolerance).
	/// <p>
	/// The method returns {@code false} if a {@code null} array
	/// is passed in.
	/// </p>
	/// <p>
	/// If the {@code array} elements you are searching implement {@link Comparator}, consider whether it is worth using
	/// {@link Arrays#sort(double[])} and {@link Arrays#binarySearch(double[], double)}.
	/// </p>
	/// @param array  the array to search
	/// @param valueToFind  the value to find
	/// @param tolerance  the array contains the tolerance of the search
	/// @return true if value falling within tolerance is in array
	pub fn contains(array: &[f64], value_to_find: f64, tolerance: f64) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, 0, tolerance) != crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Checks if the value is in the given array.
	/// <p>
	/// The method returns {@code false} if a {@code null} array is passed in.
	/// </p>
	/// <p>
	/// If the {@code array} elements you are searching implement {@link Comparator}, consider whether it is worth using
	/// {@link Arrays#sort(float[])} and {@link Arrays#binarySearch(float[], float)}.
	/// </p>
	/// @param array  the array to search
	/// @param valueToFind  the value to find
	/// @return {@code true} if the array contains the object
	pub fn contains(array: &[f32], value_to_find: f32) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find) != crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Checks if the value is in the given array.
	/// <p>
	/// The method returns {@code false} if a {@code null} array is passed in.
	/// </p>
	/// <p>
	/// If the {@code array} elements you are searching implement {@link Comparator}, consider whether it is worth using
	/// {@link Arrays#sort(int[])} and {@link Arrays#binarySearch(int[], int)}.
	/// </p>
	/// @param array  the array to search
	/// @param valueToFind  the value to find
	/// @return {@code true} if the array contains the object
	pub fn contains(array: &[i32], value_to_find: i32) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find) != crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Checks if the value is in the given array.
	/// <p>
	/// The method returns {@code false} if a {@code null} array is passed in.
	/// </p>
	/// <p>
	/// If the {@code array} elements you are searching implement {@link Comparator}, consider whether it is worth using
	/// {@link Arrays#sort(long[])} and {@link Arrays#binarySearch(long[], long)}.
	/// </p>
	/// @param array  the array to search
	/// @param valueToFind  the value to find
	/// @return {@code true} if the array contains the object
	pub fn contains(array: &[i64], value_to_find: i64) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find) != crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Checks if the object is in the given array.
	/// <p>
	/// The method returns {@code false} if a {@code null} array is passed in.
	/// </p>
	/// <p>
	/// If the {@code array} elements you are searching implement {@link Comparator}, consider whether it is worth using
	/// {@link Arrays#sort(Object[], Comparator)} and {@link Arrays#binarySearch(Object[], Object)}.
	/// </p>
	/// @param array  the array to search, may be {@code null}.
	/// @param objectToFind  the object to find, may be {@code null}.
	/// @return {@code true} if the array contains the object
	pub fn contains(array: &[java::lang::Object], object_to_find: &java::lang::Object) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, object_to_find) != crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Checks if the value is in the given array.
	/// <p>
	/// The method returns {@code false} if a {@code null} array is passed in.
	/// </p>
	/// <p>
	/// If the {@code array} elements you are searching implement {@link Comparator}, consider whether it is worth using
	/// {@link Arrays#sort(short[])} and {@link Arrays#binarySearch(short[], short)}.
	/// </p>
	/// @param array  the array to search
	/// @param valueToFind  the value to find
	/// @return {@code true} if the array contains the object
	pub fn contains(array: &[i16], value_to_find: i16) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find) != crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Checks if any of the ints are in the given array.
	/// <p>
	/// The method returns {@code false} if a {@code null} array is passed in.
	/// </p>
	/// <p>
	/// If the {@code array} elements you are searching implement {@link Comparator}, consider whether it is worth using
	/// {@link Arrays#sort(int[])} and {@link Arrays#binarySearch(int[], int)}.
	/// </p>
	/// @param array         the array to search
	/// @param objectsToFind any of the ints to find
	/// @return {@code true} if the array contains any of the ints
	/// @since 3.18.0
	pub fn contains_any(array: &[i32], objects_to_find: &[i32]) -> bool {
		return IntStreams::of(objects_to_find).anyMatch(|e| crate::org::apache::commons::lang3::array_utils::ArrayUtils::contains(array, e));
	}

	/// Checks if any of the objects are in the given array.
	/// <p>
	/// The method returns {@code false} if a {@code null} array is passed in.
	/// </p>
	/// <p>
	/// If the {@code array} elements you are searching implement {@link Comparator}, consider whether it is worth using
	/// {@link Arrays#sort(Object[], Comparator)} and {@link Arrays#binarySearch(Object[], Object)}.
	/// </p>
	/// @param array         the array to search, may be {@code null}.
	/// @param objectsToFind any of the objects to find, may be {@code null}.
	/// @return {@code true} if the array contains any of the objects
	/// @since 3.13.0
	pub fn contains_any(array: &[java::lang::Object], objects_to_find: &[java::lang::Object]) -> bool {
		return Streams::of(objects_to_find).anyMatch(|e| crate::org::apache::commons::lang3::array_utils::ArrayUtils::contains(array, e));
	}

	/// Returns a copy of the given array of size 1 greater than the argument.
	/// The last value of the array is left to the default value.
	/// @param array The array to copy, must not be {@code null}.
	/// @param newArrayComponentType If {@code array} is {@code null}, create a
	/// size 1 array of this type.
	/// @return A new copy of the array of size 1 greater than the input.
	fn copy_array_grow1(array: &java::lang::Object, new_array_component_type: &java::lang::Class) -> java::lang::Object {
		if array != null {
			/* final */ let array_length: i32 = Array::getLength(array);
			/* final */ let new_array: Object = Array::newInstance(&array.getClass().getComponentType(), array_length + 1);
			System::arraycopy(array, 0, new_array, 0, array_length);
			return new_array;
		}
		return Array::newInstance(new_array_component_type, 1);
	}

	/// Gets the nTh element of an array or null if the index is out of bounds or the array is null.
	/// @param <T> The type of array elements.
	/// @param array The array to index.
	/// @param index The index
	/// @return the nTh element of an array or null if the index is out of bounds or the array is null.
	/// @since 3.11
	pub fn get<T>(array: &[T], index: i32) -> T {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::get(array, index, null);
	}

	/// Gets the nTh element of an array or a default value if the index is out of bounds.
	/// @param <T> The type of array elements.
	/// @param array The array to index.
	/// @param index The index
	/// @param defaultValue The return value of the given index is out of bounds.
	/// @return the nTh element of an array or a default value if the index is out of bounds.
	/// @since 3.11
	pub fn get<T>(array: &[T], index: i32, default_value: T) -> T {
		return if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_array_index_valid(array, index) { array[index] } else { default_value };
	}

	/// Gets an array's component type.
	/// @param <T> The array type.
	/// @param array The array.
	/// @return The component type.
	/// @since 3.13.0
	pub fn get_component_type<T>(array: &[T]) -> java::lang::Class {
		return ClassUtils::get_component_type(&ObjectUtils::get_class(array));
	}

	/// Gets the length of the specified array.
	/// This method can deal with {@link Object} arrays and with primitive arrays.
	/// <p>
	/// If the input array is {@code null}, {@code 0} is returned.
	/// </p>
	/// <pre>
	/// ArrayUtils.getLength(null)            = 0
	/// ArrayUtils.getLength([])              = 0
	/// ArrayUtils.getLength([null])          = 1
	/// ArrayUtils.getLength([true, false])   = 2
	/// ArrayUtils.getLength([1, 2, 3])       = 3
	/// ArrayUtils.getLength(["a", "b", "c"]) = 3
	/// </pre>
	/// @param array  the array to retrieve the length from, may be {@code null}.
	/// @return The length of the array, or {@code 0} if the array is {@code null}
	/// @throws IllegalArgumentException if the object argument is not an array.
	/// @since 2.1
	pub fn get_length(array: &java::lang::Object) -> i32 {
		return if array != null { Array::getLength(array) } else { 0 };
	}

	/// Gets a hash code for an array handling multidimensional arrays correctly.
	/// <p>
	/// Multi-dimensional primitive arrays are also handled correctly by this method.
	/// </p>
	/// @param array  the array to get a hash code for, {@code null} returns zero
	/// @return a hash code for the array
	pub fn hash_code(array: &java::lang::Object) -> i32 {
		return HashCodeBuilder::new().append(array).to_hash_code();
	}

	fn increment<K>(occurrences: &java::util::Map, boxed: K) {
		occurrences.computeIfAbsent(boxed, |k| MutableInt::new()).increment();
	}

	/// Finds the indices of the given value in the array.
	/// <p>
	/// This method returns an empty BitSet for a {@code null} input array.
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[bool], value_to_find: bool) -> java::util::BitSet {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, value_to_find, 0);
	}

	/// Finds the indices of the given value in the array starting at the given index.
	/// <p>
	/// This method returns an empty BitSet for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return an empty BitSet ({@code -1}).
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null}
	/// array input
	/// @since 3.10
	pub fn indexes_of(array: &[bool], value_to_find: bool, mut start_index: i32) -> java::util::BitSet {
		/* final */ let bit_set: BitSet = BitSet::new();
		if array == null {
			return bit_set;
		}
		while start_index < array.length {
			start_index = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, start_index);
			if start_index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND {
				break;
			}
			bit_set.set(start_index);
			start_index += 1;
		}
		return bit_set;
	}

	/// Finds the indices of the given value in the array.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[i8], value_to_find: i8) -> java::util::BitSet {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, value_to_find, 0);
	}

	/// Finds the indices of the given value in the array starting at the given index.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// <p>A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return an empty BitSet.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[i8], value_to_find: i8, mut start_index: i32) -> java::util::BitSet {
		/* final */ let bit_set: BitSet = BitSet::new();
		if array == null {
			return bit_set;
		}
		while start_index < array.length {
			start_index = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, start_index);
			if start_index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND {
				break;
			}
			bit_set.set(start_index);
			start_index += 1;
		}
		return bit_set;
	}

	/// Finds the indices of the given value in the array.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[u16], value_to_find: u16) -> java::util::BitSet {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, value_to_find, 0);
	}

	/// Finds the indices of the given value in the array starting at the given index.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// <p>A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return an empty BitSet.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[u16], value_to_find: u16, mut start_index: i32) -> java::util::BitSet {
		/* final */ let bit_set: BitSet = BitSet::new();
		if array == null {
			return bit_set;
		}
		while start_index < array.length {
			start_index = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, start_index);
			if start_index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND {
				break;
			}
			bit_set.set(start_index);
			start_index += 1;
		}
		return bit_set;
	}

	/// Finds the indices of the given value in the array.
	/// <p>This method returns empty BitSet for a {@code null} input array.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[f64], value_to_find: f64) -> java::util::BitSet {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, value_to_find, 0);
	}

	/// Finds the indices of the given value within a given tolerance in the array.
	/// <p>
	/// This method will return all the indices of the value which fall between the region
	/// defined by valueToFind - tolerance and valueToFind + tolerance, each time between the nearest integers.
	/// </p>
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param tolerance tolerance of the search
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[f64], value_to_find: f64, tolerance: f64) -> java::util::BitSet {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, value_to_find, 0, tolerance);
	}

	/// Finds the indices of the given value in the array starting at the given index.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// <p>A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return an empty BitSet.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return a BitSet of the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[f64], value_to_find: f64, mut start_index: i32) -> java::util::BitSet {
		/* final */ let bit_set: BitSet = BitSet::new();
		if array == null {
			return bit_set;
		}
		while start_index < array.length {
			start_index = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, start_index);
			if start_index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND {
				break;
			}
			bit_set.set(start_index);
			start_index += 1;
		}
		return bit_set;
	}

	/// Finds the indices of the given value in the array starting at the given index.
	/// <p>
	/// This method will return the indices of the values which fall between the region
	/// defined by valueToFind - tolerance and valueToFind + tolerance, between the nearest integers.
	/// </p>
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// <p>A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return an empty BitSet.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @param tolerance tolerance of the search
	/// @return a BitSet of the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[f64], value_to_find: f64, mut start_index: i32, tolerance: f64) -> java::util::BitSet {
		/* final */ let bit_set: BitSet = BitSet::new();
		if array == null {
			return bit_set;
		}
		while start_index < array.length {
			start_index = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, start_index, tolerance);
			if start_index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND {
				break;
			}
			bit_set.set(start_index);
			start_index += 1;
		}
		return bit_set;
	}

	/// Finds the indices of the given value in the array.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[f32], value_to_find: f32) -> java::util::BitSet {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, value_to_find, 0);
	}

	/// Finds the indices of the given value in the array starting at the given index.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// <p>A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return empty BitSet.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[f32], value_to_find: f32, mut start_index: i32) -> java::util::BitSet {
		/* final */ let bit_set: BitSet = BitSet::new();
		if array == null {
			return bit_set;
		}
		while start_index < array.length {
			start_index = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, start_index);
			if start_index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND {
				break;
			}
			bit_set.set(start_index);
			start_index += 1;
		}
		return bit_set;
	}

	/// Finds the indices of the given value in the array.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[i32], value_to_find: i32) -> java::util::BitSet {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, value_to_find, 0);
	}

	/// Finds the indices of the given value in the array starting at the given index.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// <p>A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return an empty BitSet.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[i32], value_to_find: i32, mut start_index: i32) -> java::util::BitSet {
		/* final */ let bit_set: BitSet = BitSet::new();
		if array == null {
			return bit_set;
		}
		while start_index < array.length {
			start_index = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, start_index);
			if start_index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND {
				break;
			}
			bit_set.set(start_index);
			start_index += 1;
		}
		return bit_set;
	}

	/// Finds the indices of the given value in the array.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[i64], value_to_find: i64) -> java::util::BitSet {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, value_to_find, 0);
	}

	/// Finds the indices of the given value in the array starting at the given index.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// <p>A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return an empty BitSet.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[i64], value_to_find: i64, mut start_index: i32) -> java::util::BitSet {
		/* final */ let bit_set: BitSet = BitSet::new();
		if array == null {
			return bit_set;
		}
		while start_index < array.length {
			start_index = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, start_index);
			if start_index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND {
				break;
			}
			bit_set.set(start_index);
			start_index += 1;
		}
		return bit_set;
	}

	/// Finds the indices of the given object in the array.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// @param array  the array to search for the object, may be {@code null}.
	/// @param objectToFind  the object to find, may be {@code null}.
	/// @return a BitSet of all the indices of the object within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[java::lang::Object], object_to_find: &java::lang::Object) -> java::util::BitSet {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, object_to_find, 0);
	}

	/// Finds the indices of the given object in the array starting at the given index.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// <p>A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return an empty BitSet.</p>
	/// @param array  the array to search for the object, may be {@code null}.
	/// @param objectToFind  the object to find, may be {@code null}.
	/// @param startIndex  the index to start searching at
	/// @return a BitSet of all the indices of the object within the array starting at the index,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[java::lang::Object], object_to_find: &java::lang::Object, mut start_index: i32) -> java::util::BitSet {
		/* final */ let bit_set: BitSet = BitSet::new();
		if array == null {
			return bit_set;
		}
		while start_index < array.length {
			start_index = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, object_to_find, start_index);
			if start_index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND {
				break;
			}
			bit_set.set(start_index);
			start_index += 1;
		}
		return bit_set;
	}

	/// Finds the indices of the given value in the array.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[i16], value_to_find: i16) -> java::util::BitSet {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, value_to_find, 0);
	}

	/// Finds the indices of the given value in the array starting at the given index.
	/// <p>This method returns an empty BitSet for a {@code null} input array.</p>
	/// <p>A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return an empty BitSet.</p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return a BitSet of all the indices of the value within the array,
	/// an empty BitSet if not found or {@code null} array input
	/// @since 3.10
	pub fn indexes_of(array: &[i16], value_to_find: i16, mut start_index: i32) -> java::util::BitSet {
		/* final */ let bit_set: BitSet = BitSet::new();
		if array == null {
			return bit_set;
		}
		while start_index < array.length {
			start_index = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, start_index);
			if start_index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND {
				break;
			}
			bit_set.set(start_index);
			start_index += 1;
		}
		return bit_set;
	}

	/// Finds the index of the given value in the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[bool], value_to_find: bool) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, 0);
	}

	/// Finds the index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return {@link #INDEX_NOT_FOUND} ({@code -1}).
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null}
	/// array input
	pub fn index_of(array: &[bool], value_to_find: bool, start_index: i32) -> i32 {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		for i in crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index)..array.length {
			if value_to_find == array[i] {
				return i;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the index of the given value in the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[i8], value_to_find: i8) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, 0);
	}

	/// Finds the index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return {@link #INDEX_NOT_FOUND} ({@code -1}).
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[i8], value_to_find: i8, start_index: i32) -> i32 {
		if array == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		for i in crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index)..array.length {
			if value_to_find == array[i] {
				return i;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the index of the given value in the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	/// @since 2.1
	pub fn index_of(array: &[u16], value_to_find: u16) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, 0);
	}

	/// Finds the index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return {@link #INDEX_NOT_FOUND} ({@code -1}).
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	/// @since 2.1
	pub fn index_of(array: &[u16], value_to_find: u16, start_index: i32) -> i32 {
		if array == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		for i in crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index)..array.length {
			if value_to_find == array[i] {
				return i;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the index of the given value in the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[f64], value_to_find: f64) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, 0);
	}

	/// Finds the index of the given value within a given tolerance in the array.
	/// This method will return the index of the first value which falls between the region
	/// defined by valueToFind - tolerance and valueToFind + tolerance.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param tolerance tolerance of the search
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[f64], value_to_find: f64, tolerance: f64) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, 0, tolerance);
	}

	/// Finds the index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return {@link #INDEX_NOT_FOUND} ({@code -1}).
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[f64], value_to_find: f64, start_index: i32) -> i32 {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		/* final */ let search_na_n: bool = Double::isNaN(value_to_find);
		for i in crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index)..array.length {
			/* final */ let element: f64 = array[i];
			if value_to_find == element || search_na_n && Double::isNaN(element) {
				return i;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the index of the given value in the array starting at the given index.
	/// This method will return the index of the first value which falls between the region
	/// defined by valueToFind - tolerance and valueToFind + tolerance.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return {@link #INDEX_NOT_FOUND} ({@code -1}).
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @param tolerance tolerance of the search
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[f64], value_to_find: f64, start_index: i32, tolerance: f64) -> i32 {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		/* final */ let min: f64 = value_to_find - tolerance;
		/* final */ let max: f64 = value_to_find + tolerance;
		for i in crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index)..array.length {
			if array[i] >= min && array[i] <= max {
				return i;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the index of the given value in the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[f32], value_to_find: f32) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, 0);
	}

	/// Finds the index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return {@link #INDEX_NOT_FOUND} ({@code -1}).
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[f32], value_to_find: f32, start_index: i32) -> i32 {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		/* final */ let search_na_n: bool = Float::isNaN(value_to_find);
		for i in crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index)..array.length {
			/* final */ let element: f32 = array[i];
			if value_to_find == element || search_na_n && Float::isNaN(element) {
				return i;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the index of the given value in the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[i32], value_to_find: i32) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, 0);
	}

	/// Finds the index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return {@link #INDEX_NOT_FOUND} ({@code -1}).
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[i32], value_to_find: i32, start_index: i32) -> i32 {
		if array == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		for i in crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index)..array.length {
			if value_to_find == array[i] {
				return i;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the index of the given value in the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array the array to search for the object, may be {@code null}
	/// @param valueToFind the value to find
	/// @return the index of the value within the array, {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null}
	/// array input
	pub fn index_of(array: &[i64], value_to_find: i64) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, 0);
	}

	/// Finds the index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return {@link #INDEX_NOT_FOUND} ({@code -1}).
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[i64], value_to_find: i64, start_index: i32) -> i32 {
		if array == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		for i in crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index)..array.length {
			if value_to_find == array[i] {
				return i;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the index of the given object in the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}.
	/// @param objectToFind  the object to find, may be {@code null}.
	/// @return the index of the object within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[java::lang::Object], object_to_find: &java::lang::Object) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, object_to_find, 0);
	}

	/// Finds the index of the given object in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return {@link #INDEX_NOT_FOUND} ({@code -1}).
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}.
	/// @param objectToFind  the object to find, may be {@code null}.
	/// @param startIndex  the index to start searching at
	/// @return the index of the object within the array starting at the index,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[java::lang::Object], object_to_find: &java::lang::Object, mut start_index: i32) -> i32 {
		if array == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		start_index = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index);
		if object_to_find == null {
			for i in start_index..array.length {
				if array[i] == null {
					return i;
				}
			}
		} else {
			for i in start_index..array.length {
				if object_to_find.equals(array[i]) {
					return i;
				}
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the index of the given value in the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[i16], value_to_find: i16) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, value_to_find, 0);
	}

	/// Finds the index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex is treated as zero. A startIndex larger than the array
	/// length will return {@link #INDEX_NOT_FOUND} ({@code -1}).
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the index to start searching at
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn index_of(array: &[i16], value_to_find: i16, start_index: i32) -> i32 {
		if array == null {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		for i in crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index)..array.length {
			if value_to_find == array[i] {
				return i;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Inserts elements into an array at the given index (starting from zero).
	/// <p>When an array is returned, it is always a new array.</p>
	/// <pre>
	/// ArrayUtils.insert(index, null, null)      = null
	/// ArrayUtils.insert(index, array, null)     = cloned copy of 'array'
	/// ArrayUtils.insert(index, null, values)    = null
	/// </pre>
	/// @param index the position within {@code array} to insert the new values
	/// @param array the array to insert the values into, may be {@code null}
	/// @param values the new values to insert, may be {@code null}
	/// @return The new array or {@code null} if the given array is {@code null}.
	/// @throws IndexOutOfBoundsException if {@code array} is provided
	/// and either {@code index < 0} or {@code index > array.length}
	/// @since 3.6
	pub fn insert(index: i32, array: &[bool], values: &[bool]) -> &[bool] {
		if array == null {
			unimplemented!();
		}
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		if index < 0 || index > array.length {
			return Err(IndexOutOfBoundsException::new("Index: " + index + ", Length: " + array.length));
		}
		/* final */ let result: [bool; array.length + values.length] = [false; array.length + values.length];
		System::arraycopy(values, 0, result, index, values.length);
		if index > 0 {
			System::arraycopy(array, 0, result, 0, index);
		}
		if index < array.length {
			System::arraycopy(array, index, result, index + values.length, array.length - index);
		}
		return result;
	}

	/// Inserts elements into an array at the given index (starting from zero).
	/// <p>When an array is returned, it is always a new array.</p>
	/// <pre>
	/// ArrayUtils.insert(index, null, null)      = null
	/// ArrayUtils.insert(index, array, null)     = cloned copy of 'array'
	/// ArrayUtils.insert(index, null, values)    = null
	/// </pre>
	/// @param index the position within {@code array} to insert the new values
	/// @param array the array to insert the values into, may be {@code null}
	/// @param values the new values to insert, may be {@code null}
	/// @return The new array or {@code null} if the given array is {@code null}.
	/// @throws IndexOutOfBoundsException if {@code array} is provided
	/// and either {@code index < 0} or {@code index > array.length}
	/// @since 3.6
	pub fn insert(index: i32, array: &[i8], values: &[i8]) -> &[i8] {
		if array == null {
			unimplemented!();
		}
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		if index < 0 || index > array.length {
			return Err(IndexOutOfBoundsException::new("Index: " + index + ", Length: " + array.length));
		}
		/* final */ let result: [i8; array.length + values.length] = [0; array.length + values.length];
		System::arraycopy(values, 0, result, index, values.length);
		if index > 0 {
			System::arraycopy(array, 0, result, 0, index);
		}
		if index < array.length {
			System::arraycopy(array, index, result, index + values.length, array.length - index);
		}
		return result;
	}

	/// Inserts elements into an array at the given index (starting from zero).
	/// <p>When an array is returned, it is always a new array.</p>
	/// <pre>
	/// ArrayUtils.insert(index, null, null)      = null
	/// ArrayUtils.insert(index, array, null)     = cloned copy of 'array'
	/// ArrayUtils.insert(index, null, values)    = null
	/// </pre>
	/// @param index the position within {@code array} to insert the new values
	/// @param array the array to insert the values into, may be {@code null}
	/// @param values the new values to insert, may be {@code null}
	/// @return The new array or {@code null} if the given array is {@code null}.
	/// @throws IndexOutOfBoundsException if {@code array} is provided
	/// and either {@code index < 0} or {@code index > array.length}
	/// @since 3.6
	pub fn insert(index: i32, array: &[u16], values: &[u16]) -> &[u16] {
		if array == null {
			unimplemented!();
		}
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		if index < 0 || index > array.length {
			return Err(IndexOutOfBoundsException::new("Index: " + index + ", Length: " + array.length));
		}
		/* final */ let result: [Option<char>; array.length + values.length] = [None; array.length + values.length];
		System::arraycopy(values, 0, result, index, values.length);
		if index > 0 {
			System::arraycopy(array, 0, result, 0, index);
		}
		if index < array.length {
			System::arraycopy(array, index, result, index + values.length, array.length - index);
		}
		return result;
	}

	/// Inserts elements into an array at the given index (starting from zero).
	/// <p>When an array is returned, it is always a new array.</p>
	/// <pre>
	/// ArrayUtils.insert(index, null, null)      = null
	/// ArrayUtils.insert(index, array, null)     = cloned copy of 'array'
	/// ArrayUtils.insert(index, null, values)    = null
	/// </pre>
	/// @param index the position within {@code array} to insert the new values
	/// @param array the array to insert the values into, may be {@code null}
	/// @param values the new values to insert, may be {@code null}
	/// @return The new array or {@code null} if the given array is {@code null}.
	/// @throws IndexOutOfBoundsException if {@code array} is provided
	/// and either {@code index < 0} or {@code index > array.length}
	/// @since 3.6
	pub fn insert(index: i32, array: &[f64], values: &[f64]) -> &[f64] {
		if array == null {
			unimplemented!();
		}
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		if index < 0 || index > array.length {
			return Err(IndexOutOfBoundsException::new("Index: " + index + ", Length: " + array.length));
		}
		/* final */ let result: [f64; array.length + values.length] = [0.0; array.length + values.length];
		System::arraycopy(values, 0, result, index, values.length);
		if index > 0 {
			System::arraycopy(array, 0, result, 0, index);
		}
		if index < array.length {
			System::arraycopy(array, index, result, index + values.length, array.length - index);
		}
		return result;
	}

	/// Inserts elements into an array at the given index (starting from zero).
	/// <p>When an array is returned, it is always a new array.</p>
	/// <pre>
	/// ArrayUtils.insert(index, null, null)      = null
	/// ArrayUtils.insert(index, array, null)     = cloned copy of 'array'
	/// ArrayUtils.insert(index, null, values)    = null
	/// </pre>
	/// @param index the position within {@code array} to insert the new values
	/// @param array the array to insert the values into, may be {@code null}
	/// @param values the new values to insert, may be {@code null}
	/// @return The new array or {@code null} if the given array is {@code null}.
	/// @throws IndexOutOfBoundsException if {@code array} is provided
	/// and either {@code index < 0} or {@code index > array.length}
	/// @since 3.6
	pub fn insert(index: i32, array: &[f32], values: &[f32]) -> &[f32] {
		if array == null {
			unimplemented!();
		}
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		if index < 0 || index > array.length {
			return Err(IndexOutOfBoundsException::new("Index: " + index + ", Length: " + array.length));
		}
		/* final */ let result: [f32; array.length + values.length] = [0.0; array.length + values.length];
		System::arraycopy(values, 0, result, index, values.length);
		if index > 0 {
			System::arraycopy(array, 0, result, 0, index);
		}
		if index < array.length {
			System::arraycopy(array, index, result, index + values.length, array.length - index);
		}
		return result;
	}

	/// Inserts elements into an array at the given index (starting from zero).
	/// <p>When an array is returned, it is always a new array.</p>
	/// <pre>
	/// ArrayUtils.insert(index, null, null)      = null
	/// ArrayUtils.insert(index, array, null)     = cloned copy of 'array'
	/// ArrayUtils.insert(index, null, values)    = null
	/// </pre>
	/// @param index the position within {@code array} to insert the new values
	/// @param array the array to insert the values into, may be {@code null}
	/// @param values the new values to insert, may be {@code null}
	/// @return The new array or {@code null} if the given array is {@code null}.
	/// @throws IndexOutOfBoundsException if {@code array} is provided
	/// and either {@code index < 0} or {@code index > array.length}
	/// @since 3.6
	pub fn insert(index: i32, array: &[i32], values: &[i32]) -> &[i32] {
		if array == null {
			unimplemented!();
		}
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		if index < 0 || index > array.length {
			return Err(IndexOutOfBoundsException::new("Index: " + index + ", Length: " + array.length));
		}
		/* final */ let result: [i32; array.length + values.length] = [0; array.length + values.length];
		System::arraycopy(values, 0, result, index, values.length);
		if index > 0 {
			System::arraycopy(array, 0, result, 0, index);
		}
		if index < array.length {
			System::arraycopy(array, index, result, index + values.length, array.length - index);
		}
		return result;
	}

	/// Inserts elements into an array at the given index (starting from zero).
	/// <p>When an array is returned, it is always a new array.</p>
	/// <pre>
	/// ArrayUtils.insert(index, null, null)      = null
	/// ArrayUtils.insert(index, array, null)     = cloned copy of 'array'
	/// ArrayUtils.insert(index, null, values)    = null
	/// </pre>
	/// @param index the position within {@code array} to insert the new values
	/// @param array the array to insert the values into, may be {@code null}
	/// @param values the new values to insert, may be {@code null}
	/// @return The new array or {@code null} if the given array is {@code null}.
	/// @throws IndexOutOfBoundsException if {@code array} is provided
	/// and either {@code index < 0} or {@code index > array.length}
	/// @since 3.6
	pub fn insert(index: i32, array: &[i64], values: &[i64]) -> &[i64] {
		if array == null {
			unimplemented!();
		}
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		if index < 0 || index > array.length {
			return Err(IndexOutOfBoundsException::new("Index: " + index + ", Length: " + array.length));
		}
		/* final */ let result: [i64; array.length + values.length] = [0; array.length + values.length];
		System::arraycopy(values, 0, result, index, values.length);
		if index > 0 {
			System::arraycopy(array, 0, result, 0, index);
		}
		if index < array.length {
			System::arraycopy(array, index, result, index + values.length, array.length - index);
		}
		return result;
	}

	/// Inserts elements into an array at the given index (starting from zero).
	/// <p>When an array is returned, it is always a new array.</p>
	/// <pre>
	/// ArrayUtils.insert(index, null, null)      = null
	/// ArrayUtils.insert(index, array, null)     = cloned copy of 'array'
	/// ArrayUtils.insert(index, null, values)    = null
	/// </pre>
	/// @param index the position within {@code array} to insert the new values
	/// @param array the array to insert the values into, may be {@code null}
	/// @param values the new values to insert, may be {@code null}
	/// @return The new array or {@code null} if the given array is {@code null}.
	/// @throws IndexOutOfBoundsException if {@code array} is provided
	/// and either {@code index < 0} or {@code index > array.length}
	/// @since 3.6
	pub fn insert(index: i32, array: &[i16], values: &[i16]) -> &[i16] {
		if array == null {
			unimplemented!();
		}
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		if index < 0 || index > array.length {
			return Err(IndexOutOfBoundsException::new("Index: " + index + ", Length: " + array.length));
		}
		/* final */ let result: [i16; array.length + values.length] = [0; array.length + values.length];
		System::arraycopy(values, 0, result, index, values.length);
		if index > 0 {
			System::arraycopy(array, 0, result, 0, index);
		}
		if index < array.length {
			System::arraycopy(array, index, result, index + values.length, array.length - index);
		}
		return result;
	}

	/// Inserts elements into an array at the given index (starting from zero).
	/// <p>When an array is returned, it is always a new array.</p>
	/// <pre>
	/// ArrayUtils.insert(index, null, null)      = null
	/// ArrayUtils.insert(index, array, null)     = cloned copy of 'array'
	/// ArrayUtils.insert(index, null, values)    = null
	/// </pre>
	/// @param <T> The type of elements in {@code array} and {@code values}
	/// @param index the position within {@code array} to insert the new values
	/// @param array the array to insert the values into, may be {@code null}
	/// @param values the new values to insert, may be {@code null}
	/// @return The new array or {@code null} if the given array is {@code null}.
	/// @throws IndexOutOfBoundsException if {@code array} is provided
	/// and either {@code index < 0} or {@code index > array.length}
	/// @since 3.6
	pub fn insert<T>(index: i32, array: &[T], values: &[T]) -> &[T] {
		/* 
	         * Note on use of @SafeVarargs:
	         *
	         * By returning null when 'array' is null, we avoid returning the vararg
	         * array to the caller. We also avoid relying on the type of the vararg
	         * array, by inspecting the component type of 'array'.
	         */ 
		if array == null {
			unimplemented!();
		}
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		if index < 0 || index > array.length {
			return Err(IndexOutOfBoundsException::new("Index: " + index + ", Length: " + array.length));
		}
		/* final */ let r#type: Class = crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_component_type(array);
		/* final */ let length: i32 = array.length + values.length;
		/* final */ let result: [T; _] = crate::org::apache::commons::lang3::array_utils::ArrayUtils::new_instance(r#type, length);
		System::arraycopy(values, 0, result, index, values.length);
		if index > 0 {
			System::arraycopy(array, 0, result, 0, index);
		}
		if index < array.length {
			System::arraycopy(array, index, result, index + values.length, array.length - index);
		}
		return result;
	}

	/// Checks if an array is empty or {@code null}.
	/// @param array the array to test
	/// @return {@code true} if the array is empty or {@code null}
	fn is_array_empty(array: &java::lang::Object) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array) == 0;
	}

	/// Tests whether a given array can safely be accessed at the given index.
	/// <pre>
	/// ArrayUtils.isArrayIndexValid(null, 0)       = false
	/// ArrayUtils.isArrayIndexValid([], 0)         = false
	/// ArrayUtils.isArrayIndexValid(["a"], 0)      = true
	/// </pre>
	/// @param <T> the component type of the array
	/// @param array the array to inspect, may be {@code null}.
	/// @param index the index of the array to be inspected
	/// @return Whether the given index is safely-accessible in the given array
	/// @since 3.8
	pub fn is_array_index_valid<T>(array: &[T], index: i32) -> bool {
		return index >= 0 && crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array) > index;
	}

	/// Tests whether an array of primitive booleans is empty or {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is empty or {@code null}
	/// @since 2.1
	pub fn is_empty(array: &[bool]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_array_empty(array);
	}

	/// Tests whether an array of primitive bytes is empty or {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is empty or {@code null}
	/// @since 2.1
	pub fn is_empty(array: &[i8]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_array_empty(array);
	}

	/// Tests whether an array of primitive chars is empty or {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is empty or {@code null}
	/// @since 2.1
	pub fn is_empty(array: &[u16]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_array_empty(array);
	}

	/// Tests whether an array of primitive doubles is empty or {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is empty or {@code null}
	/// @since 2.1
	pub fn is_empty(array: &[f64]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_array_empty(array);
	}

	/// Tests whether an array of primitive floats is empty or {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is empty or {@code null}
	/// @since 2.1
	pub fn is_empty(array: &[f32]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_array_empty(array);
	}

	/// Tests whether an array of primitive ints is empty or {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is empty or {@code null}
	/// @since 2.1
	pub fn is_empty(array: &[i32]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_array_empty(array);
	}

	/// Tests whether an array of primitive longs is empty or {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is empty or {@code null}
	/// @since 2.1
	pub fn is_empty(array: &[i64]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_array_empty(array);
	}

	/// Tests whether an array of Objects is empty or {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is empty or {@code null}
	/// @since 2.1
	pub fn is_empty(array: &[java::lang::Object]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_array_empty(array);
	}

	/// Tests whether an array of primitive shorts is empty or {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is empty or {@code null}
	/// @since 2.1
	pub fn is_empty(array: &[i16]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_array_empty(array);
	}

	/// Tests whether two arrays have equal content, using equals(), handling multidimensional arrays
	/// correctly.
	/// <p>
	/// Multi-dimensional primitive arrays are also handled correctly by this method.
	/// </p>
	/// @param array1  the left-hand side array to compare, may be {@code null}
	/// @param array2  the right-hand side array to compare, may be {@code null}
	/// @return {@code true} if the arrays are equal
	/// @deprecated this method has been replaced by {@code java.util.Objects.deepEquals(Object, Object)} and will be
	/// removed from future releases.
	pub fn is_equals(array1: &java::lang::Object, array2: &java::lang::Object) -> bool {
		return EqualsBuilder::new().append(array1, array2).is_equals();
	}

	/// Tests whether an array of primitive booleans is not empty and not {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is not empty and not {@code null}
	/// @since 2.5
	pub fn is_not_empty(array: &[bool]) -> bool {
		return !crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array);
	}

	/// Tests whether an array of primitive bytes is not empty and not {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is not empty and not {@code null}
	/// @since 2.5
	pub fn is_not_empty(array: &[i8]) -> bool {
		return !crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array);
	}

	/// Tests whether an array of primitive chars is not empty and not {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is not empty and not {@code null}
	/// @since 2.5
	pub fn is_not_empty(array: &[u16]) -> bool {
		return !crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array);
	}

	/// Tests whether an array of primitive doubles is not empty and not {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is not empty and not {@code null}
	/// @since 2.5
	pub fn is_not_empty(array: &[f64]) -> bool {
		return !crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array);
	}

	/// Tests whether an array of primitive floats is not empty and not {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is not empty and not {@code null}
	/// @since 2.5
	pub fn is_not_empty(array: &[f32]) -> bool {
		return !crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array);
	}

	/// Tests whether an array of primitive ints is not empty and not {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is not empty and not {@code null}
	/// @since 2.5
	pub fn is_not_empty(array: &[i32]) -> bool {
		return !crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array);
	}

	/// Tests whether an array of primitive longs is not empty and not {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is not empty and not {@code null}
	/// @since 2.5
	pub fn is_not_empty(array: &[i64]) -> bool {
		return !crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array);
	}

	/// Tests whether an array of primitive shorts is not empty and not {@code null}.
	/// @param array  the array to test
	/// @return {@code true} if the array is not empty and not {@code null}
	/// @since 2.5
	pub fn is_not_empty(array: &[i16]) -> bool {
		return !crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array);
	}

	/// Tests whether an array of Objects is not empty and not {@code null}.
	/// @param <T> the component type of the array
	/// @param array  the array to test
	/// @return {@code true} if the array is not empty and not {@code null}
	/// @since 2.5
	pub fn is_not_empty<T>(array: &[T]) -> bool {
		return !crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array);
	}

	/// Tests whether two arrays are the same length, treating
	/// {@code null} arrays as length {@code 0}.
	/// @param array1 the first array, may be {@code null}
	/// @param array2 the second array, may be {@code null}
	/// @return {@code true} if length of arrays matches, treating
	/// {@code null} as an empty array
	pub fn is_same_length(array1: &[bool], array2: &[bool]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array1) == crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array2);
	}

	/// Tests whether two arrays are the same length, treating
	/// {@code null} arrays as length {@code 0}.
	/// @param array1 the first array, may be {@code null}
	/// @param array2 the second array, may be {@code null}
	/// @return {@code true} if length of arrays matches, treating
	/// {@code null} as an empty array
	pub fn is_same_length(array1: &[i8], array2: &[i8]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array1) == crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array2);
	}

	/// Tests whether two arrays are the same length, treating
	/// {@code null} arrays as length {@code 0}.
	/// @param array1 the first array, may be {@code null}
	/// @param array2 the second array, may be {@code null}
	/// @return {@code true} if length of arrays matches, treating
	/// {@code null} as an empty array
	pub fn is_same_length(array1: &[u16], array2: &[u16]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array1) == crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array2);
	}

	/// Tests whether two arrays are the same length, treating
	/// {@code null} arrays as length {@code 0}.
	/// @param array1 the first array, may be {@code null}
	/// @param array2 the second array, may be {@code null}
	/// @return {@code true} if length of arrays matches, treating
	/// {@code null} as an empty array
	pub fn is_same_length(array1: &[f64], array2: &[f64]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array1) == crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array2);
	}

	/// Tests whether two arrays are the same length, treating
	/// {@code null} arrays as length {@code 0}.
	/// @param array1 the first array, may be {@code null}
	/// @param array2 the second array, may be {@code null}
	/// @return {@code true} if length of arrays matches, treating
	/// {@code null} as an empty array
	pub fn is_same_length(array1: &[f32], array2: &[f32]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array1) == crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array2);
	}

	/// Tests whether two arrays are the same length, treating
	/// {@code null} arrays as length {@code 0}.
	/// @param array1 the first array, may be {@code null}
	/// @param array2 the second array, may be {@code null}
	/// @return {@code true} if length of arrays matches, treating
	/// {@code null} as an empty array
	pub fn is_same_length(array1: &[i32], array2: &[i32]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array1) == crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array2);
	}

	/// Tests whether two arrays are the same length, treating
	/// {@code null} arrays as length {@code 0}.
	/// @param array1 the first array, may be {@code null}
	/// @param array2 the second array, may be {@code null}
	/// @return {@code true} if length of arrays matches, treating
	/// {@code null} as an empty array
	pub fn is_same_length(array1: &[i64], array2: &[i64]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array1) == crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array2);
	}

	/// Tests whether two arrays are the same length, treating
	/// {@code null} arrays as length {@code 0}.
	/// <p>
	/// Any multi-dimensional aspects of the arrays are ignored.
	/// </p>
	/// @param array1 the first array, may be {@code null}
	/// @param array2 the second array, may be {@code null}
	/// @return {@code true} if length of arrays matches, treating
	/// {@code null} as an empty array
	/// @since 3.11
	pub fn is_same_length(array1: &java::lang::Object, array2: &java::lang::Object) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array1) == crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array2);
	}

	/// Tests whether two arrays are the same length, treating
	/// {@code null} arrays as length {@code 0}.
	/// <p>
	/// Any multi-dimensional aspects of the arrays are ignored.
	/// </p>
	/// @param array1 the first array, may be {@code null}
	/// @param array2 the second array, may be {@code null}
	/// @return {@code true} if length of arrays matches, treating
	/// {@code null} as an empty array
	pub fn is_same_length(array1: &[java::lang::Object], array2: &[java::lang::Object]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array1) == crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array2);
	}

	/// Tests whether two arrays are the same length, treating
	/// {@code null} arrays as length {@code 0}.
	/// @param array1 the first array, may be {@code null}
	/// @param array2 the second array, may be {@code null}
	/// @return {@code true} if length of arrays matches, treating
	/// {@code null} as an empty array
	pub fn is_same_length(array1: &[i16], array2: &[i16]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array1) == crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array2);
	}

	/// Tests whether two arrays are the same type taking into account
	/// multidimensional arrays.
	/// @param array1 the first array, must not be {@code null}
	/// @param array2 the second array, must not be {@code null}
	/// @return {@code true} if type of arrays matches
	/// @throws IllegalArgumentException if either array is {@code null}
	pub fn is_same_type(array1: &java::lang::Object, array2: &java::lang::Object) -> bool {
		if array1 == null || array2 == null {
			return Err(IllegalArgumentException::new("The Array must not be null"));
		}
		return array1.getClass().getName().equals(&array2.getClass().getName());
	}

	/// Tests whether whether the provided array is sorted according to natural ordering
	/// ({@code false} before {@code true}).
	/// @param array the array to check
	/// @return whether the array is sorted according to natural ordering
	/// @since 3.4
	pub fn is_sorted(array: &[bool]) -> bool {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array) < 2 {
			return true;
		}
		let mut previous: bool = array[0];
		/* final */ let n: i32 = array.length;
		for i in 1..n {
			/* final */ let current: bool = array[i];
			if BooleanUtils::compare(previous, current) > 0 {
				return false;
			}
			previous = current;
		}
		return true;
	}

	/// Tests whether the provided array is sorted according to natural ordering.
	/// @param array the array to check
	/// @return whether the array is sorted according to natural ordering
	/// @since 3.4
	pub fn is_sorted(array: &[i8]) -> bool {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array) < 2 {
			return true;
		}
		let mut previous: i8 = array[0];
		/* final */ let n: i32 = array.length;
		for i in 1..n {
			/* final */ let current: i8 = array[i];
			if Byte::compare(previous, current) > 0 {
				return false;
			}
			previous = current;
		}
		return true;
	}

	/// Tests whether the provided array is sorted according to natural ordering.
	/// @param array the array to check
	/// @return whether the array is sorted according to natural ordering
	/// @since 3.4
	pub fn is_sorted(array: &[u16]) -> bool {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array) < 2 {
			return true;
		}
		let mut previous: char = array[0];
		/* final */ let n: i32 = array.length;
		for i in 1..n {
			/* final */ let current: char = array[i];
			if CharUtils::compare(previous, current) > 0 {
				return false;
			}
			previous = current;
		}
		return true;
	}

	/// Tests whether the provided array is sorted according to natural ordering.
	/// @param array the array to check
	/// @return whether the array is sorted according to natural ordering
	/// @since 3.4
	pub fn is_sorted(array: &[f64]) -> bool {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array) < 2 {
			return true;
		}
		let mut previous: f64 = array[0];
		/* final */ let n: i32 = array.length;
		for i in 1..n {
			/* final */ let current: f64 = array[i];
			if Double::compare(previous, current) > 0 {
				return false;
			}
			previous = current;
		}
		return true;
	}

	/// Tests whether the provided array is sorted according to natural ordering.
	/// @param array the array to check
	/// @return whether the array is sorted according to natural ordering
	/// @since 3.4
	pub fn is_sorted(array: &[f32]) -> bool {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array) < 2 {
			return true;
		}
		let mut previous: f32 = array[0];
		/* final */ let n: i32 = array.length;
		for i in 1..n {
			/* final */ let current: f32 = array[i];
			if Float::compare(previous, current) > 0 {
				return false;
			}
			previous = current;
		}
		return true;
	}

	/// Tests whether the provided array is sorted according to natural ordering.
	/// @param array the array to check
	/// @return whether the array is sorted according to natural ordering
	/// @since 3.4
	pub fn is_sorted(array: &[i32]) -> bool {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array) < 2 {
			return true;
		}
		let mut previous: i32 = array[0];
		/* final */ let n: i32 = array.length;
		for i in 1..n {
			/* final */ let current: i32 = array[i];
			if Integer::compare(previous, current) > 0 {
				return false;
			}
			previous = current;
		}
		return true;
	}

	/// Tests whether the provided array is sorted according to natural ordering.
	/// @param array the array to check
	/// @return whether the array is sorted according to natural ordering
	/// @since 3.4
	pub fn is_sorted(array: &[i64]) -> bool {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array) < 2 {
			return true;
		}
		let mut previous: i64 = array[0];
		/* final */ let n: i32 = array.length;
		for i in 1..n {
			/* final */ let current: i64 = array[i];
			if Long::compare(previous, current) > 0 {
				return false;
			}
			previous = current;
		}
		return true;
	}

	/// Tests whether the provided array is sorted according to natural ordering.
	/// @param array the array to check
	/// @return whether the array is sorted according to natural ordering
	/// @since 3.4
	pub fn is_sorted(array: &[i16]) -> bool {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array) < 2 {
			return true;
		}
		let mut previous: i16 = array[0];
		/* final */ let n: i32 = array.length;
		for i in 1..n {
			/* final */ let current: i16 = array[i];
			if Short::compare(previous, current) > 0 {
				return false;
			}
			previous = current;
		}
		return true;
	}

	/// Tests whether the provided array is sorted according to the class's
	/// {@code compareTo} method.
	/// @param array the array to check
	/// @param <T> the datatype of the array to check, it must implement {@link Comparable}
	/// @return whether the array is sorted
	/// @since 3.4
	pub fn is_sorted<T: java::lang::Comparable>(array: &[T]) -> bool {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_sorted(array, Comparable::compareTo);
	}

	/// Tests whether the provided array is sorted according to the provided {@link Comparator}.
	/// @param array the array to check
	/// @param comparator the {@link Comparator} to compare over
	/// @param <T> the datatype of the array
	/// @return whether the array is sorted
	/// @throws NullPointerException if {@code comparator} is {@code null}
	/// @since 3.4
	pub fn is_sorted<T>(array: &[T], comparator: &java::util::Comparator) -> bool {
		Objects::requireNonNull(comparator, "comparator");
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array) < 2 {
			return true;
		}
		let mut previous: T = array[0];
		/* final */ let n: i32 = array.length;
		for i in 1..n {
			/* final */ let current: T = array[i];
			if comparator.compare(previous, current) > 0 {
				return false;
			}
			previous = current;
		}
		return true;
	}

	/// Finds the last index of the given value within the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) if
	/// {@code null} array input.
	/// </p>
	/// @param array  the array to traverse backwards looking for the object, may be {@code null}
	/// @param valueToFind  the object to find
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[bool], value_to_find: bool) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::last_index_of(array, value_to_find, Integer::MAX_VALUE);
	}

	/// Finds the last index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex will return {@link #INDEX_NOT_FOUND} ({@code -1}). A startIndex larger than
	/// the array length will search from the end of the array.
	/// </p>
	/// @param array  the array to traverse for looking for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the start index to traverse backwards from
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[bool], value_to_find: bool, mut start_index: i32) -> i32 {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || start_index < 0 {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		if start_index >= array.length {
			start_index = array.length - 1;
		}
		{
			let mut i: i32 = start_index;
			while i >= 0 {
				if value_to_find == array[i] {
					return i;
				}
				i -= 1;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the last index of the given value within the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to traverse backwards looking for the object, may be {@code null}
	/// @param valueToFind  the object to find
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[i8], value_to_find: i8) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::last_index_of(array, value_to_find, Integer::MAX_VALUE);
	}

	/// Finds the last index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex will return {@link #INDEX_NOT_FOUND} ({@code -1}). A startIndex larger than the
	/// array length will search from the end of the array.
	/// </p>
	/// @param array  the array to traverse for looking for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the start index to traverse backwards from
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[i8], value_to_find: i8, mut start_index: i32) -> i32 {
		if array == null || start_index < 0 {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		if start_index >= array.length {
			start_index = array.length - 1;
		}
		{
			let mut i: i32 = start_index;
			while i >= 0 {
				if value_to_find == array[i] {
					return i;
				}
				i -= 1;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the last index of the given value within the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to traverse backwards looking for the object, may be {@code null}
	/// @param valueToFind  the object to find
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	/// @since 2.1
	pub fn last_index_of(array: &[u16], value_to_find: u16) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::last_index_of(array, value_to_find, Integer::MAX_VALUE);
	}

	/// Finds the last index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex will return {@link #INDEX_NOT_FOUND} ({@code -1}). A startIndex larger than the
	/// array length will search from the end of the array.
	/// </p>
	/// @param array  the array to traverse for looking for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the start index to traverse backwards from
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	/// @since 2.1
	pub fn last_index_of(array: &[u16], value_to_find: u16, mut start_index: i32) -> i32 {
		if array == null || start_index < 0 {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		if start_index >= array.length {
			start_index = array.length - 1;
		}
		{
			let mut i: i32 = start_index;
			while i >= 0 {
				if value_to_find == array[i] {
					return i;
				}
				i -= 1;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the last index of the given value within the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to traverse backwards looking for the object, may be {@code null}
	/// @param valueToFind  the object to find
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[f64], value_to_find: f64) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::last_index_of(array, value_to_find, Integer::MAX_VALUE);
	}

	/// Finds the last index of the given value within a given tolerance in the array.
	/// This method will return the index of the last value which falls between the region
	/// defined by valueToFind - tolerance and valueToFind + tolerance.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to search for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param tolerance tolerance of the search
	/// @return the index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[f64], value_to_find: f64, tolerance: f64) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::last_index_of(array, value_to_find, Integer::MAX_VALUE, tolerance);
	}

	/// Finds the last index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex will return {@link #INDEX_NOT_FOUND} ({@code -1}). A startIndex larger than the
	/// array length will search from the end of the array.
	/// </p>
	/// @param array  the array to traverse for looking for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the start index to traverse backwards from
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[f64], value_to_find: f64, mut start_index: i32) -> i32 {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || start_index < 0 {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		if start_index >= array.length {
			start_index = array.length - 1;
		}
		{
			let mut i: i32 = start_index;
			while i >= 0 {
				if value_to_find == array[i] {
					return i;
				}
				i -= 1;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the last index of the given value in the array starting at the given index.
	/// This method will return the index of the last value which falls between the region
	/// defined by valueToFind - tolerance and valueToFind + tolerance.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex will return {@link #INDEX_NOT_FOUND} ({@code -1}). A startIndex larger than the
	/// array length will search from the end of the array.
	/// </p>
	/// @param array  the array to traverse for looking for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the start index to traverse backwards from
	/// @param tolerance  search for value within plus/minus this amount
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[f64], value_to_find: f64, mut start_index: i32, tolerance: f64) -> i32 {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || start_index < 0 {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		if start_index >= array.length {
			start_index = array.length - 1;
		}
		/* final */ let min: f64 = value_to_find - tolerance;
		/* final */ let max: f64 = value_to_find + tolerance;
		{
			let mut i: i32 = start_index;
			while i >= 0 {
				if array[i] >= min && array[i] <= max {
					return i;
				}
				i -= 1;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the last index of the given value within the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to traverse backwards looking for the object, may be {@code null}
	/// @param valueToFind  the object to find
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[f32], value_to_find: f32) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::last_index_of(array, value_to_find, Integer::MAX_VALUE);
	}

	/// Finds the last index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex will return {@link #INDEX_NOT_FOUND} ({@code -1}). A startIndex larger than the
	/// array length will search from the end of the array.
	/// </p>
	/// @param array  the array to traverse for looking for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the start index to traverse backwards from
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[f32], value_to_find: f32, mut start_index: i32) -> i32 {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || start_index < 0 {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		if start_index >= array.length {
			start_index = array.length - 1;
		}
		{
			let mut i: i32 = start_index;
			while i >= 0 {
				if value_to_find == array[i] {
					return i;
				}
				i -= 1;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the last index of the given value within the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to traverse backwards looking for the object, may be {@code null}
	/// @param valueToFind  the object to find
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[i32], value_to_find: i32) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::last_index_of(array, value_to_find, Integer::MAX_VALUE);
	}

	/// Finds the last index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex will return {@link #INDEX_NOT_FOUND} ({@code -1}). A startIndex larger than the
	/// array length will search from the end of the array.
	/// </p>
	/// @param array  the array to traverse for looking for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the start index to traverse backwards from
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[i32], value_to_find: i32, mut start_index: i32) -> i32 {
		if array == null || start_index < 0 {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		if start_index >= array.length {
			start_index = array.length - 1;
		}
		{
			let mut i: i32 = start_index;
			while i >= 0 {
				if value_to_find == array[i] {
					return i;
				}
				i -= 1;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the last index of the given value within the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to traverse backwards looking for the object, may be {@code null}
	/// @param valueToFind  the object to find
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[i64], value_to_find: i64) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::last_index_of(array, value_to_find, Integer::MAX_VALUE);
	}

	/// Finds the last index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex will return {@link #INDEX_NOT_FOUND} ({@code -1}). A startIndex larger than the
	/// array length will search from the end of the array.
	/// </p>
	/// @param array  the array to traverse for looking for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the start index to traverse backwards from
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[i64], value_to_find: i64, mut start_index: i32) -> i32 {
		if array == null || start_index < 0 {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		if start_index >= array.length {
			start_index = array.length - 1;
		}
		{
			let mut i: i32 = start_index;
			while i >= 0 {
				if value_to_find == array[i] {
					return i;
				}
				i -= 1;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the last index of the given object within the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to traverse backwards looking for the object, may be {@code null}
	/// @param objectToFind  the object to find, may be {@code null}
	/// @return the last index of the object within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[java::lang::Object], object_to_find: &java::lang::Object) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::last_index_of(array, object_to_find, Integer::MAX_VALUE);
	}

	/// Finds the last index of the given object in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex will return {@link #INDEX_NOT_FOUND} ({@code -1}). A startIndex larger than
	/// the array length will search from the end of the array.
	/// </p>
	/// @param array  the array to traverse for looking for the object, may be {@code null}
	/// @param objectToFind  the object to find, may be {@code null}
	/// @param startIndex  the start index to traverse backwards from
	/// @return the last index of the object within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[java::lang::Object], object_to_find: &java::lang::Object, mut start_index: i32) -> i32 {
		if array == null || start_index < 0 {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		if start_index >= array.length {
			start_index = array.length - 1;
		}
		if object_to_find == null {
			{
				let mut i: i32 = start_index;
				while i >= 0 {
					if array[i] == null {
						return i;
					}
					i -= 1;
				}
			}
		} else if array.getClass().getComponentType().isInstance(object_to_find) {
			{
				let mut i: i32 = start_index;
				while i >= 0 {
					if object_to_find.equals(array[i]) {
						return i;
					}
					i -= 1;
				}
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Finds the last index of the given value within the array.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// @param array  the array to traverse backwards looking for the object, may be {@code null}
	/// @param valueToFind  the object to find
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[i16], value_to_find: i16) -> i32 {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::last_index_of(array, value_to_find, Integer::MAX_VALUE);
	}

	/// Finds the last index of the given value in the array starting at the given index.
	/// <p>
	/// This method returns {@link #INDEX_NOT_FOUND} ({@code -1}) for a {@code null} input array.
	/// </p>
	/// <p>
	/// A negative startIndex will return {@link #INDEX_NOT_FOUND} ({@code -1}). A startIndex larger than the
	/// array length will search from the end of the array.
	/// </p>
	/// @param array  the array to traverse for looking for the object, may be {@code null}
	/// @param valueToFind  the value to find
	/// @param startIndex  the start index to traverse backwards from
	/// @return the last index of the value within the array,
	/// {@link #INDEX_NOT_FOUND} ({@code -1}) if not found or {@code null} array input
	pub fn last_index_of(array: &[i16], value_to_find: i16, mut start_index: i32) -> i32 {
		if array == null || start_index < 0 {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
		}
		if start_index >= array.length {
			start_index = array.length - 1;
		}
		{
			let mut i: i32 = start_index;
			while i >= 0 {
				if value_to_find == array[i] {
					return i;
				}
				i -= 1;
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND;
	}

	/// Maps elements from an array into elements of a new array of a given type, while mapping old elements to new elements.
	/// @param <T>           The input array type.
	/// @param <R>           The output array type.
	/// @param <E>           The type of exceptions thrown when the mapper function fails.
	/// @param array         The input array.
	/// @param componentType the component type of the result array.
	/// @param mapper        a non-interfering, stateless function to apply to each element
	/// @return a new array
	/// @throws E Thrown when the mapper function fails.
	fn map<T, R, E: java::lang::Throwable>(array: &[T], component_type: &java::lang::Class, mapper: &crate::org::apache::commons::lang3::function::failable_function::FailableFunction) -> &[R] {
		return ArrayFill::fill(&crate::org::apache::commons::lang3::array_utils::ArrayUtils::new_instance(component_type, array.length), |i| mapper.apply(array[i]));
	}

	fn max0(other: i32) -> i32 {
		return Math::max(0, other);
	}

	/// Delegates to {@link Array#newInstance(Class,int)} using generics.
	/// @param <T> The array type.
	/// @param componentType The array class.
	/// @param length the array length
	/// @return The new array.
	/// @throws NullPointerException if the specified {@code componentType} parameter is null.
	/// @since 3.13.0
	pub fn new_instance<T>(component_type: &java::lang::Class, length: i32) -> &[T] {
		return Array::newInstance(component_type, length) as [T; _];
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns a default array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param <T> The array type.
	/// @param array  the array to check for {@code null} or empty
	/// @param defaultArray A default array, usually empty.
	/// @return the same array, or defaultArray if {@code null} or empty input.
	/// @since 3.15.0
	pub fn null_to<T>(array: &[T], default_array: &[T]) -> &[T] {
		return if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) { default_array } else { array };
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[bool]) -> &[bool] {
		return if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) { crate::org::apache::commons::lang3::array_utils::EMPTY_BOOLEAN_ARRAY } else { array };
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[java::lang::Boolean]) -> &[java::lang::Boolean] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::null_to(array, crate::org::apache::commons::lang3::array_utils::EMPTY_BOOLEAN_OBJECT_ARRAY);
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[i8]) -> &[i8] {
		return if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) { crate::org::apache::commons::lang3::array_utils::EMPTY_BYTE_ARRAY } else { array };
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[java::lang::Byte]) -> &[java::lang::Byte] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::null_to(array, crate::org::apache::commons::lang3::array_utils::EMPTY_BYTE_OBJECT_ARRAY);
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[u16]) -> &[u16] {
		return if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) { crate::org::apache::commons::lang3::array_utils::EMPTY_CHAR_ARRAY } else { array };
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[java::lang::Character]) -> &[java::lang::Character] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::null_to(array, crate::org::apache::commons::lang3::array_utils::EMPTY_CHARACTER_OBJECT_ARRAY);
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 3.2
	pub fn null_to_empty(array: &[java::lang::Class]) -> &[java::lang::Class] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::null_to(array, crate::org::apache::commons::lang3::array_utils::EMPTY_CLASS_ARRAY);
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[f64]) -> &[f64] {
		return if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) { crate::org::apache::commons::lang3::array_utils::EMPTY_DOUBLE_ARRAY } else { array };
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[java::lang::Double]) -> &[java::lang::Double] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::null_to(array, crate::org::apache::commons::lang3::array_utils::EMPTY_DOUBLE_OBJECT_ARRAY);
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[f32]) -> &[f32] {
		return if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) { crate::org::apache::commons::lang3::array_utils::EMPTY_FLOAT_ARRAY } else { array };
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[java::lang::Float]) -> &[java::lang::Float] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::null_to(array, crate::org::apache::commons::lang3::array_utils::EMPTY_FLOAT_OBJECT_ARRAY);
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[i32]) -> &[i32] {
		return if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) { crate::org::apache::commons::lang3::array_utils::EMPTY_INT_ARRAY } else { array };
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[java::lang::Integer]) -> &[java::lang::Integer] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::null_to(array, crate::org::apache::commons::lang3::array_utils::EMPTY_INTEGER_OBJECT_ARRAY);
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[i64]) -> &[i64] {
		return if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) { crate::org::apache::commons::lang3::array_utils::EMPTY_LONG_ARRAY } else { array };
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[java::lang::Long]) -> &[java::lang::Long] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::null_to(array, crate::org::apache::commons::lang3::array_utils::EMPTY_LONG_OBJECT_ARRAY);
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[java::lang::Object]) -> &[java::lang::Object] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::null_to(array, crate::org::apache::commons::lang3::array_utils::EMPTY_OBJECT_ARRAY);
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[i16]) -> &[i16] {
		return if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) { crate::org::apache::commons::lang3::array_utils::EMPTY_SHORT_ARRAY } else { array };
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[java::lang::Short]) -> &[java::lang::Short] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::null_to(array, crate::org::apache::commons::lang3::array_utils::EMPTY_SHORT_OBJECT_ARRAY);
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// <p>
	/// As a memory optimizing technique an empty array passed in will be overridden with
	/// the empty {@code public static} references in this class.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @return the same array, {@code public static} empty array if {@code null} or empty input
	/// @since 2.5
	pub fn null_to_empty(array: &[java::lang::String]) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::null_to(array, crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY);
	}

	/// Defensive programming technique to change a {@code null}
	/// reference to an empty one.
	/// <p>
	/// This method returns an empty array for a {@code null} input array.
	/// </p>
	/// @param array  the array to check for {@code null} or empty
	/// @param type   the class representation of the desired array
	/// @param <T>  the class type
	/// @return the same array, {@code public static} empty array if {@code null}
	/// @throws IllegalArgumentException if the type argument is null
	/// @since 3.5
	pub fn null_to_empty<T>(array: &[T], r#type: &java::lang::Class) -> &[T] {
		if r#type == null {
			return Err(IllegalArgumentException::new("The type must not be null"));
		}
		if array == null {
			return r#type.cast(&Array::newInstance(&r#type.getComponentType(), 0));
		}
		return array;
	}

	/// Gets the {@link ThreadLocalRandom} for {@code shuffle} methods that don't take a {@link Random} argument.
	/// @return the current ThreadLocalRandom.
	fn random() -> java::util::concurrent::ThreadLocalRandom {
		return ThreadLocalRandom::current();
	}

	/// Removes the element at the specified position from the specified array.
	/// All subsequent elements are shifted to the left (subtracts one from
	/// their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.remove([true], 0)              = []
	/// ArrayUtils.remove([true, false], 0)       = [false]
	/// ArrayUtils.remove([true, false], 1)       = [true]
	/// ArrayUtils.remove([true, true, false], 1) = [true, false]
	/// </pre>
	/// @param array  the array to remove the element from, may not be {@code null}
	/// @param index  the position of the element to be removed
	/// @return A new array containing the existing elements except the element
	/// at the specified position.
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 2.1
	pub fn remove(array: &[bool], index: i32) -> &[bool] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array as Object, index) as [bool; _];
	}

	/// Removes the element at the specified position from the specified array.
	/// All subsequent elements are shifted to the left (subtracts one from
	/// their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.remove([1], 0)          = []
	/// ArrayUtils.remove([1, 0], 0)       = [0]
	/// ArrayUtils.remove([1, 0], 1)       = [1]
	/// ArrayUtils.remove([1, 0, 1], 1)    = [1, 1]
	/// </pre>
	/// @param array  the array to remove the element from, may not be {@code null}
	/// @param index  the position of the element to be removed
	/// @return A new array containing the existing elements except the element
	/// at the specified position.
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 2.1
	pub fn remove(array: &[i8], index: i32) -> &[i8] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array as Object, index) as [i8; _];
	}

	/// Removes the element at the specified position from the specified array.
	/// All subsequent elements are shifted to the left (subtracts one from
	/// their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.remove(['a'], 0)           = []
	/// ArrayUtils.remove(['a', 'b'], 0)      = ['b']
	/// ArrayUtils.remove(['a', 'b'], 1)      = ['a']
	/// ArrayUtils.remove(['a', 'b', 'c'], 1) = ['a', 'c']
	/// </pre>
	/// @param array  the array to remove the element from, may not be {@code null}
	/// @param index  the position of the element to be removed
	/// @return A new array containing the existing elements except the element
	/// at the specified position.
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 2.1
	pub fn remove(array: &[u16], index: i32) -> &[u16] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array as Object, index) as [char; _];
	}

	/// Removes the element at the specified position from the specified array.
	/// All subsequent elements are shifted to the left (subtracts one from
	/// their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.remove([1.1], 0)           = []
	/// ArrayUtils.remove([2.5, 6.0], 0)      = [6.0]
	/// ArrayUtils.remove([2.5, 6.0], 1)      = [2.5]
	/// ArrayUtils.remove([2.5, 6.0, 3.8], 1) = [2.5, 3.8]
	/// </pre>
	/// @param array  the array to remove the element from, may not be {@code null}
	/// @param index  the position of the element to be removed
	/// @return A new array containing the existing elements except the element
	/// at the specified position.
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 2.1
	pub fn remove(array: &[f64], index: i32) -> &[f64] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array as Object, index) as [f64; _];
	}

	/// Removes the element at the specified position from the specified array.
	/// All subsequent elements are shifted to the left (subtracts one from
	/// their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.remove([1.1], 0)           = []
	/// ArrayUtils.remove([2.5, 6.0], 0)      = [6.0]
	/// ArrayUtils.remove([2.5, 6.0], 1)      = [2.5]
	/// ArrayUtils.remove([2.5, 6.0, 3.8], 1) = [2.5, 3.8]
	/// </pre>
	/// @param array  the array to remove the element from, may not be {@code null}
	/// @param index  the position of the element to be removed
	/// @return A new array containing the existing elements except the element
	/// at the specified position.
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 2.1
	pub fn remove(array: &[f32], index: i32) -> &[f32] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array as Object, index) as [f32; _];
	}

	/// Removes the element at the specified position from the specified array.
	/// All subsequent elements are shifted to the left (subtracts one from
	/// their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.remove([1], 0)         = []
	/// ArrayUtils.remove([2, 6], 0)      = [6]
	/// ArrayUtils.remove([2, 6], 1)      = [2]
	/// ArrayUtils.remove([2, 6, 3], 1)   = [2, 3]
	/// </pre>
	/// @param array  the array to remove the element from, may not be {@code null}
	/// @param index  the position of the element to be removed
	/// @return A new array containing the existing elements except the element
	/// at the specified position.
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 2.1
	pub fn remove(array: &[i32], index: i32) -> &[i32] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array as Object, index) as [i32; _];
	}

	/// Removes the element at the specified position from the specified array.
	/// All subsequent elements are shifted to the left (subtracts one from
	/// their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.remove([1], 0)         = []
	/// ArrayUtils.remove([2, 6], 0)      = [6]
	/// ArrayUtils.remove([2, 6], 1)      = [2]
	/// ArrayUtils.remove([2, 6, 3], 1)   = [2, 3]
	/// </pre>
	/// @param array  the array to remove the element from, may not be {@code null}
	/// @param index  the position of the element to be removed
	/// @return A new array containing the existing elements except the element
	/// at the specified position.
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 2.1
	pub fn remove(array: &[i64], index: i32) -> &[i64] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array as Object, index) as [i64; _];
	}

	/// Removes the element at the specified position from the specified array.
	/// All subsequent elements are shifted to the left (subtracts one from
	/// their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// @param array  the array to remove the element from, may not be {@code null}
	/// @param index  the position of the element to be removed
	/// @return A new array containing the existing elements except the element
	/// at the specified position.
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 2.1
	fn remove(array: &java::lang::Object, index: i32) -> java::lang::Object {
		/* final */ let length: i32 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array);
		if index < 0 || index >= length {
			return Err(IndexOutOfBoundsException::new("Index: " + index + ", Length: " + length));
		}
		/* final */ let result: Object = Array::newInstance(&array.getClass().getComponentType(), length - 1);
		System::arraycopy(array, 0, result, 0, index);
		if index < length - 1 {
			System::arraycopy(array, index + 1, result, index, length - index - 1);
		}
		return result;
	}

	/// Removes the element at the specified position from the specified array.
	/// All subsequent elements are shifted to the left (subtracts one from
	/// their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.remove([1], 0)         = []
	/// ArrayUtils.remove([2, 6], 0)      = [6]
	/// ArrayUtils.remove([2, 6], 1)      = [2]
	/// ArrayUtils.remove([2, 6, 3], 1)   = [2, 3]
	/// </pre>
	/// @param array  the array to remove the element from, may not be {@code null}
	/// @param index  the position of the element to be removed
	/// @return A new array containing the existing elements except the element
	/// at the specified position.
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 2.1
	pub fn remove(array: &[i16], index: i32) -> &[i16] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array as Object, index) as [i16; _];
	}

	/// Removes the element at the specified position from the specified array.
	/// All subsequent elements are shifted to the left (subtracts one from
	/// their indices).
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the element on the specified position. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.remove(["a"], 0)           = []
	/// ArrayUtils.remove(["a", "b"], 0)      = ["b"]
	/// ArrayUtils.remove(["a", "b"], 1)      = ["a"]
	/// ArrayUtils.remove(["a", "b", "c"], 1) = ["a", "c"]
	/// </pre>
	/// @param <T> the component type of the array
	/// @param array  the array to remove the element from, may not be {@code null}
	/// @param index  the position of the element to be removed
	/// @return A new array containing the existing elements except the element
	/// at the specified position.
	/// @throws IndexOutOfBoundsException if the index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 2.1
	pub fn remove<T>(array: &[T], index: i32) -> &[T] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array as Object, index)? as [T; _];
	}

	/// Removes the elements at the specified positions from the specified array.
	/// All remaining elements are shifted to the left.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except those at the specified positions. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeAll([true, false, true], 0, 2) = [false]
	/// ArrayUtils.removeAll([true, false, true], 1, 2) = [true]
	/// </pre>
	/// @param array   the array to remove the element from, may not be {@code null}
	/// @param indices the positions of the elements to be removed
	/// @return A new array containing the existing elements except those
	/// at the specified positions.
	/// @throws IndexOutOfBoundsException if any index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 3.0.1
	pub fn remove_all(array: &[bool], indices: &[i32]) -> &[bool] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_all(array as Object, indices) as [bool; _];
	}

	/// Removes the elements at the specified positions from the specified array.
	/// All remaining elements are shifted to the left.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except those at the specified positions. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeAll([1], 0)             = []
	/// ArrayUtils.removeAll([2, 6], 0)          = [6]
	/// ArrayUtils.removeAll([2, 6], 0, 1)       = []
	/// ArrayUtils.removeAll([2, 6, 3], 1, 2)    = [2]
	/// ArrayUtils.removeAll([2, 6, 3], 0, 2)    = [6]
	/// ArrayUtils.removeAll([2, 6, 3], 0, 1, 2) = []
	/// </pre>
	/// @param array   the array to remove the element from, may not be {@code null}
	/// @param indices the positions of the elements to be removed
	/// @return A new array containing the existing elements except those
	/// at the specified positions.
	/// @throws IndexOutOfBoundsException if any index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 3.0.1
	pub fn remove_all(array: &[i8], indices: &[i32]) -> &[i8] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_all(array as Object, indices) as [i8; _];
	}

	/// Removes the elements at the specified positions from the specified array.
	/// All remaining elements are shifted to the left.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except those at the specified positions. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeAll([1], 0)             = []
	/// ArrayUtils.removeAll([2, 6], 0)          = [6]
	/// ArrayUtils.removeAll([2, 6], 0, 1)       = []
	/// ArrayUtils.removeAll([2, 6, 3], 1, 2)    = [2]
	/// ArrayUtils.removeAll([2, 6, 3], 0, 2)    = [6]
	/// ArrayUtils.removeAll([2, 6, 3], 0, 1, 2) = []
	/// </pre>
	/// @param array   the array to remove the element from, may not be {@code null}
	/// @param indices the positions of the elements to be removed
	/// @return A new array containing the existing elements except those
	/// at the specified positions.
	/// @throws IndexOutOfBoundsException if any index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 3.0.1
	pub fn remove_all(array: &[u16], indices: &[i32]) -> &[u16] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_all(array as Object, indices) as [char; _];
	}

	/// Removes the elements at the specified positions from the specified array.
	/// All remaining elements are shifted to the left.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except those at the specified positions. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeAll([1], 0)             = []
	/// ArrayUtils.removeAll([2, 6], 0)          = [6]
	/// ArrayUtils.removeAll([2, 6], 0, 1)       = []
	/// ArrayUtils.removeAll([2, 6, 3], 1, 2)    = [2]
	/// ArrayUtils.removeAll([2, 6, 3], 0, 2)    = [6]
	/// ArrayUtils.removeAll([2, 6, 3], 0, 1, 2) = []
	/// </pre>
	/// @param array   the array to remove the element from, may not be {@code null}
	/// @param indices the positions of the elements to be removed
	/// @return A new array containing the existing elements except those
	/// at the specified positions.
	/// @throws IndexOutOfBoundsException if any index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 3.0.1
	pub fn remove_all(array: &[f64], indices: &[i32]) -> &[f64] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_all(array as Object, indices) as [f64; _];
	}

	/// Removes the elements at the specified positions from the specified array.
	/// All remaining elements are shifted to the left.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except those at the specified positions. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeAll([1], 0)             = []
	/// ArrayUtils.removeAll([2, 6], 0)          = [6]
	/// ArrayUtils.removeAll([2, 6], 0, 1)       = []
	/// ArrayUtils.removeAll([2, 6, 3], 1, 2)    = [2]
	/// ArrayUtils.removeAll([2, 6, 3], 0, 2)    = [6]
	/// ArrayUtils.removeAll([2, 6, 3], 0, 1, 2) = []
	/// </pre>
	/// @param array   the array to remove the element from, may not be {@code null}
	/// @param indices the positions of the elements to be removed
	/// @return A new array containing the existing elements except those
	/// at the specified positions.
	/// @throws IndexOutOfBoundsException if any index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 3.0.1
	pub fn remove_all(array: &[f32], indices: &[i32]) -> &[f32] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_all(array as Object, indices) as [f32; _];
	}

	/// Removes the elements at the specified positions from the specified array.
	/// All remaining elements are shifted to the left.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except those at the specified positions. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeAll([1], 0)             = []
	/// ArrayUtils.removeAll([2, 6], 0)          = [6]
	/// ArrayUtils.removeAll([2, 6], 0, 1)       = []
	/// ArrayUtils.removeAll([2, 6, 3], 1, 2)    = [2]
	/// ArrayUtils.removeAll([2, 6, 3], 0, 2)    = [6]
	/// ArrayUtils.removeAll([2, 6, 3], 0, 1, 2) = []
	/// </pre>
	/// @param array   the array to remove the element from, may not be {@code null}
	/// @param indices the positions of the elements to be removed
	/// @return A new array containing the existing elements except those
	/// at the specified positions.
	/// @throws IndexOutOfBoundsException if any index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 3.0.1
	pub fn remove_all(array: &[i32], indices: &[i32]) -> &[i32] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_all(array as Object, indices) as [i32; _];
	}

	/// Removes the elements at the specified positions from the specified array.
	/// All remaining elements are shifted to the left.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except those at the specified positions. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeAll([1], 0)             = []
	/// ArrayUtils.removeAll([2, 6], 0)          = [6]
	/// ArrayUtils.removeAll([2, 6], 0, 1)       = []
	/// ArrayUtils.removeAll([2, 6, 3], 1, 2)    = [2]
	/// ArrayUtils.removeAll([2, 6, 3], 0, 2)    = [6]
	/// ArrayUtils.removeAll([2, 6, 3], 0, 1, 2) = []
	/// </pre>
	/// @param array   the array to remove the element from, may not be {@code null}
	/// @param indices the positions of the elements to be removed
	/// @return A new array containing the existing elements except those
	/// at the specified positions.
	/// @throws IndexOutOfBoundsException if any index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 3.0.1
	pub fn remove_all(array: &[i64], indices: &[i32]) -> &[i64] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_all(array as Object, indices) as [i64; _];
	}

	/// Removes multiple array elements specified by index.
	/// @param array source
	/// @param indices to remove
	/// @return new array of same type minus elements specified by unique values of {@code indices}
	// package protected for access by unit tests
	fn remove_all(array: &java::lang::Object, indices: &[i32]) -> java::lang::Object {
		if array == null {
			unimplemented!();
		}
		/* final */ let length: i32 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array);
		// number of distinct indexes, i.e. number of entries that will be removed
		let mut diff: i32 = 0;
		/* final */ let cloned_indices: [i32; _] = ArraySorter::sort(&crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(indices));
		// identify length of result array
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_not_empty(cloned_indices) {
			let mut i: i32 = cloned_indices.length;
			let mut prev_index: i32 = length;
			while { i -= 1; i } >= 0 {
				/* final */ let index: i32 = cloned_indices[i];
				if index < 0 || index >= length {
					return Err(IndexOutOfBoundsException::new("Index: " + index + ", Length: " + length));
				}
				if index >= prev_index {
					continue;
				}
				diff += 1;
				prev_index = index;
			}
		}
		// create result array
		/* final */ let result: Object = Array::newInstance(&array.getClass().getComponentType(), length - diff);
		if diff < length && cloned_indices != null {
			// index just after last copy
			let mut end: i32 = length;
			// number of entries so far not copied
			let mut dest: i32 = length - diff;
			{
				let mut i: i32 = cloned_indices.length - 1;
				while i >= 0 {
					/* final */ let index: i32 = cloned_indices[i];
					if end - index > 1 {
						// same as (cp > 0)
						/* final */ let cp: i32 = end - index - 1;
						dest -= cp;
						System::arraycopy(array, index + 1, result, dest, cp);
					// After this copy, we still have room for dest items.
					}
					end = index;
					i -= 1;
				}
			}
			if end > 0 {
				System::arraycopy(array, 0, result, 0, end);
			}
		}
		return result;
	}

	/// Removes the elements at the specified positions from the specified array.
	/// All remaining elements are shifted to the left.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except those at the specified positions. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeAll([1], 0)             = []
	/// ArrayUtils.removeAll([2, 6], 0)          = [6]
	/// ArrayUtils.removeAll([2, 6], 0, 1)       = []
	/// ArrayUtils.removeAll([2, 6, 3], 1, 2)    = [2]
	/// ArrayUtils.removeAll([2, 6, 3], 0, 2)    = [6]
	/// ArrayUtils.removeAll([2, 6, 3], 0, 1, 2) = []
	/// </pre>
	/// @param array   the array to remove the element from, may not be {@code null}
	/// @param indices the positions of the elements to be removed
	/// @return A new array containing the existing elements except those
	/// at the specified positions.
	/// @throws IndexOutOfBoundsException if any index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 3.0.1
	pub fn remove_all(array: &[i16], indices: &[i32]) -> &[i16] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_all(array as Object, indices) as [i16; _];
	}

	/// Removes the elements at the specified positions from the specified array.
	/// All remaining elements are shifted to the left.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except those at the specified positions. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <p>
	/// If the input array is {@code null}, an IndexOutOfBoundsException
	/// will be thrown, because in that case no valid index can be specified.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeAll(["a", "b", "c"], 0, 2) = ["b"]
	/// ArrayUtils.removeAll(["a", "b", "c"], 1, 2) = ["a"]
	/// </pre>
	/// @param <T> the component type of the array
	/// @param array   the array to remove the element from, may not be {@code null}
	/// @param indices the positions of the elements to be removed
	/// @return A new array containing the existing elements except those
	/// at the specified positions.
	/// @throws IndexOutOfBoundsException if any index is out of range
	/// (index &lt; 0 || index &gt;= array.length), or if the array is {@code null}.
	/// @since 3.0.1
	pub fn remove_all<T>(array: &[T], indices: &[i32]) -> &[T] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_all(array as Object, indices)? as [T; _];
	}

	/// Removes the occurrences of the specified element from the specified boolean array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.5
	/// @deprecated Use {@link #removeAllOccurrences(boolean[], boolean)}.
	pub fn remove_all_occurences(array: &[bool], element: bool) -> &[bool] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [bool; _];
	}

	/// Removes the occurrences of the specified element from the specified byte array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.5
	/// @deprecated Use {@link #removeAllOccurrences(byte[], byte)}.
	pub fn remove_all_occurences(array: &[i8], element: i8) -> &[i8] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [i8; _];
	}

	/// Removes the occurrences of the specified element from the specified char array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.5
	/// @deprecated Use {@link #removeAllOccurrences(char[], char)}.
	pub fn remove_all_occurences(array: &[u16], element: u16) -> &[u16] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [char; _];
	}

	/// Removes the occurrences of the specified element from the specified double array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.5
	/// @deprecated Use {@link #removeAllOccurrences(double[], double)}.
	pub fn remove_all_occurences(array: &[f64], element: f64) -> &[f64] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [f64; _];
	}

	/// Removes the occurrences of the specified element from the specified float array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.5
	/// @deprecated Use {@link #removeAllOccurrences(float[], float)}.
	pub fn remove_all_occurences(array: &[f32], element: f32) -> &[f32] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [f32; _];
	}

	/// Removes the occurrences of the specified element from the specified int array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.5
	/// @deprecated Use {@link #removeAllOccurrences(int[], int)}.
	pub fn remove_all_occurences(array: &[i32], element: i32) -> &[i32] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [i32; _];
	}

	/// Removes the occurrences of the specified element from the specified long array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.5
	/// @deprecated Use {@link #removeAllOccurrences(long[], long)}.
	pub fn remove_all_occurences(array: &[i64], element: i64) -> &[i64] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [i64; _];
	}

	/// Removes the occurrences of the specified element from the specified short array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.5
	/// @deprecated Use {@link #removeAllOccurrences(short[], short)}.
	pub fn remove_all_occurences(array: &[i16], element: i16) -> &[i16] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [i16; _];
	}

	/// Removes the occurrences of the specified element from the specified array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param <T> the type of object in the array, may be {@code null}.
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove, may be {@code null}.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.5
	/// @deprecated Use {@link #removeAllOccurrences(Object[], Object)}.
	pub fn remove_all_occurences<T>(array: &[T], element: T) -> &[T] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [T; _];
	}

	/// Removes the occurrences of the specified element from the specified boolean array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.10
	pub fn remove_all_occurrences(array: &[bool], element: bool) -> &[bool] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [bool; _];
	}

	/// Removes the occurrences of the specified element from the specified byte array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.10
	pub fn remove_all_occurrences(array: &[i8], element: i8) -> &[i8] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [i8; _];
	}

	/// Removes the occurrences of the specified element from the specified char array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.10
	pub fn remove_all_occurrences(array: &[u16], element: u16) -> &[u16] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [char; _];
	}

	/// Removes the occurrences of the specified element from the specified double array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.10
	pub fn remove_all_occurrences(array: &[f64], element: f64) -> &[f64] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [f64; _];
	}

	/// Removes the occurrences of the specified element from the specified float array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.10
	pub fn remove_all_occurrences(array: &[f32], element: f32) -> &[f32] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [f32; _];
	}

	/// Removes the occurrences of the specified element from the specified int array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.10
	pub fn remove_all_occurrences(array: &[i32], element: i32) -> &[i32] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [i32; _];
	}

	/// Removes the occurrences of the specified element from the specified long array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.10
	pub fn remove_all_occurrences(array: &[i64], element: i64) -> &[i64] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [i64; _];
	}

	/// Removes the occurrences of the specified element from the specified short array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.10
	pub fn remove_all_occurrences(array: &[i16], element: i16) -> &[i16] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [i16; _];
	}

	/// Removes the occurrences of the specified element from the specified array.
	/// <p>
	/// All subsequent elements are shifted to the left (subtracts one from their indices).
	/// If the array doesn't contain such an element, no elements are removed from the array.
	/// {@code null} will be returned if the input array is {@code null}.
	/// </p>
	/// @param <T> the type of object in the array, may be {@code null}.
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param element the element to remove, may be {@code null}.
	/// @return A new array containing the existing elements except the occurrences of the specified element.
	/// @since 3.10
	pub fn remove_all_occurrences<T>(array: &[T], element: T) -> &[T] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::indexes_of(array, element)) as [T; _];
	}

	/// Removes multiple array elements specified by indices.
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param indices to remove.
	/// @return new array of same type minus elements specified by the set bits in {@code indices}.
	// package protected for access by unit tests
	fn remove_at(array: &java::lang::Object, indices: &java::util::BitSet) -> java::lang::Object {
		if array == null {
			unimplemented!();
		}
		/* final */ let src_length: i32 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_length(array);
		// No need to check maxIndex here, because method only currently called from removeElements()
		// which guarantee to generate only valid bit entries.
		//        final int maxIndex = indices.length();
		//        if (maxIndex > srcLength) {
		//            throw new IndexOutOfBoundsException("Index: " + (maxIndex-1) + ", Length: " + srcLength);
		//        }
		// true bits are items to remove
		/* final */ let removals: i32 = indices.cardinality();
		/* final */ let result: Object = Array::newInstance(&array.getClass().getComponentType(), src_length - removals);
		let mut src_index: i32 = 0;
		let mut dest_index: i32 = 0;
		let mut count: i32;
		let mut set: i32;
		while (set = indices.nextSetBit(src_index)) != -1 {
			count = set - src_index;
			if count > 0 {
				System::arraycopy(array, src_index, result, dest_index, count);
				dest_index += count;
			}
			src_index = indices.nextClearBit(set);
		}
		count = src_length - src_index;
		if count > 0 {
			System::arraycopy(array, src_index, result, dest_index, count);
		}
		return result;
	}

	/// Removes the first occurrence of the specified element from the
	/// specified array. All subsequent elements are shifted to the left
	/// (subtracts one from their indices). If the array doesn't contain
	/// such an element, no elements are removed from the array.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the first occurrence of the specified element. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElement(null, true)                = null
	/// ArrayUtils.removeElement([], true)                  = []
	/// ArrayUtils.removeElement([true], false)             = [true]
	/// ArrayUtils.removeElement([true, false], false)      = [true]
	/// ArrayUtils.removeElement([true, false, true], true) = [false, true]
	/// </pre>
	/// @param array the input array, may be {@code null}.
	/// @param element  the element to be removed.
	/// @return A new array containing the existing elements except the first
	/// occurrence of the specified element.
	/// @since 2.1
	pub fn remove_element(array: &[bool], element: bool) -> &[bool] {
		/* final */ let index: i32 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, element);
		return if index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND { crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array, index)? };
	}

	/// Removes the first occurrence of the specified element from the
	/// specified array. All subsequent elements are shifted to the left
	/// (subtracts one from their indices). If the array doesn't contain
	/// such an element, no elements are removed from the array.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the first occurrence of the specified element. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElement(null, 1)        = null
	/// ArrayUtils.removeElement([], 1)          = []
	/// ArrayUtils.removeElement([1], 0)         = [1]
	/// ArrayUtils.removeElement([1, 0], 0)      = [1]
	/// ArrayUtils.removeElement([1, 0, 1], 1)   = [0, 1]
	/// </pre>
	/// @param array the input array, may be {@code null}.
	/// @param element  the element to be removed.
	/// @return A new array containing the existing elements except the first
	/// occurrence of the specified element.
	/// @since 2.1
	pub fn remove_element(array: &[i8], element: i8) -> &[i8] {
		/* final */ let index: i32 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, element);
		return if index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND { crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array, index)? };
	}

	/// Removes the first occurrence of the specified element from the
	/// specified array. All subsequent elements are shifted to the left
	/// (subtracts one from their indices). If the array doesn't contain
	/// such an element, no elements are removed from the array.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the first occurrence of the specified element. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElement(null, 'a')            = null
	/// ArrayUtils.removeElement([], 'a')              = []
	/// ArrayUtils.removeElement(['a'], 'b')           = ['a']
	/// ArrayUtils.removeElement(['a', 'b'], 'a')      = ['b']
	/// ArrayUtils.removeElement(['a', 'b', 'a'], 'a') = ['b', 'a']
	/// </pre>
	/// @param array the input array, may be {@code null}.
	/// @param element  the element to be removed.
	/// @return A new array containing the existing elements except the first
	/// occurrence of the specified element.
	/// @since 2.1
	pub fn remove_element(array: &[u16], element: u16) -> &[u16] {
		/* final */ let index: i32 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, element);
		return if index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND { crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array, index)? };
	}

	/// Removes the first occurrence of the specified element from the
	/// specified array. All subsequent elements are shifted to the left
	/// (subtracts one from their indices). If the array doesn't contain
	/// such an element, no elements are removed from the array.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the first occurrence of the specified element. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElement(null, 1.1)            = null
	/// ArrayUtils.removeElement([], 1.1)              = []
	/// ArrayUtils.removeElement([1.1], 1.2)           = [1.1]
	/// ArrayUtils.removeElement([1.1, 2.3], 1.1)      = [2.3]
	/// ArrayUtils.removeElement([1.1, 2.3, 1.1], 1.1) = [2.3, 1.1]
	/// </pre>
	/// @param array the input array, may be {@code null}.
	/// @param element  the element to be removed.
	/// @return A new array containing the existing elements except the first
	/// occurrence of the specified element.
	/// @since 2.1
	pub fn remove_element(array: &[f64], element: f64) -> &[f64] {
		/* final */ let index: i32 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, element);
		return if index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND { crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array, index)? };
	}

	/// Removes the first occurrence of the specified element from the
	/// specified array. All subsequent elements are shifted to the left
	/// (subtracts one from their indices). If the array doesn't contain
	/// such an element, no elements are removed from the array.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the first occurrence of the specified element. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElement(null, 1.1)            = null
	/// ArrayUtils.removeElement([], 1.1)              = []
	/// ArrayUtils.removeElement([1.1], 1.2)           = [1.1]
	/// ArrayUtils.removeElement([1.1, 2.3], 1.1)      = [2.3]
	/// ArrayUtils.removeElement([1.1, 2.3, 1.1], 1.1) = [2.3, 1.1]
	/// </pre>
	/// @param array the input array, may be {@code null}.
	/// @param element  the element to be removed.
	/// @return A new array containing the existing elements except the first
	/// occurrence of the specified element.
	/// @since 2.1
	pub fn remove_element(array: &[f32], element: f32) -> &[f32] {
		/* final */ let index: i32 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, element);
		return if index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND { crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array, index)? };
	}

	/// Removes the first occurrence of the specified element from the
	/// specified array. All subsequent elements are shifted to the left
	/// (subtracts one from their indices). If the array doesn't contain
	/// such an element, no elements are removed from the array.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the first occurrence of the specified element. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElement(null, 1)      = null
	/// ArrayUtils.removeElement([], 1)        = []
	/// ArrayUtils.removeElement([1], 2)       = [1]
	/// ArrayUtils.removeElement([1, 3], 1)    = [3]
	/// ArrayUtils.removeElement([1, 3, 1], 1) = [3, 1]
	/// </pre>
	/// @param array the input array, may be {@code null}.
	/// @param element  the element to be removed.
	/// @return A new array containing the existing elements except the first
	/// occurrence of the specified element.
	/// @since 2.1
	pub fn remove_element(array: &[i32], element: i32) -> &[i32] {
		/* final */ let index: i32 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, element);
		return if index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND { crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array, index)? };
	}

	/// Removes the first occurrence of the specified element from the
	/// specified array. All subsequent elements are shifted to the left
	/// (subtracts one from their indices). If the array doesn't contain
	/// such an element, no elements are removed from the array.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the first occurrence of the specified element. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElement(null, 1)      = null
	/// ArrayUtils.removeElement([], 1)        = []
	/// ArrayUtils.removeElement([1], 2)       = [1]
	/// ArrayUtils.removeElement([1, 3], 1)    = [3]
	/// ArrayUtils.removeElement([1, 3, 1], 1) = [3, 1]
	/// </pre>
	/// @param array the input array, may be {@code null}.
	/// @param element  the element to be removed.
	/// @return A new array containing the existing elements except the first
	/// occurrence of the specified element.
	/// @since 2.1
	pub fn remove_element(array: &[i64], element: i64) -> &[i64] {
		/* final */ let index: i32 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, element);
		return if index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND { crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array, index)? };
	}

	/// Removes the first occurrence of the specified element from the
	/// specified array. All subsequent elements are shifted to the left
	/// (subtracts one from their indices). If the array doesn't contain
	/// such an element, no elements are removed from the array.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the first occurrence of the specified element. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElement(null, 1)      = null
	/// ArrayUtils.removeElement([], 1)        = []
	/// ArrayUtils.removeElement([1], 2)       = [1]
	/// ArrayUtils.removeElement([1, 3], 1)    = [3]
	/// ArrayUtils.removeElement([1, 3, 1], 1) = [3, 1]
	/// </pre>
	/// @param array the input array, may be {@code null}.
	/// @param element  the element to be removed.
	/// @return A new array containing the existing elements except the first
	/// occurrence of the specified element.
	/// @since 2.1
	pub fn remove_element(array: &[i16], element: i16) -> &[i16] {
		/* final */ let index: i32 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, element);
		return if index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND { crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array, index)? };
	}

	/// Removes the first occurrence of the specified element from the
	/// specified array. All subsequent elements are shifted to the left
	/// (subtracts one from their indices). If the array doesn't contain
	/// such an element, no elements are removed from the array.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except the first occurrence of the specified element. The component
	/// type of the returned array is always the same as that of the input
	/// array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElement(null, "a")            = null
	/// ArrayUtils.removeElement([], "a")              = []
	/// ArrayUtils.removeElement(["a"], "b")           = ["a"]
	/// ArrayUtils.removeElement(["a", "b"], "a")      = ["b"]
	/// ArrayUtils.removeElement(["a", "b", "a"], "a") = ["b", "a"]
	/// </pre>
	/// @param <T> the component type of the array
	/// @param array the input array, may be {@code null}.
	/// @param element  the element to be removed, may be {@code null}.
	/// @return A new array containing the existing elements except the first
	/// occurrence of the specified element.
	/// @since 2.1
	pub fn remove_element<T>(array: &[T], element: &java::lang::Object) -> &[T] {
		/* final */ let index: i32 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::index_of(array, element);
		return if index == crate::org::apache::commons::lang3::array_utils::ArrayUtils::INDEX_NOT_FOUND { crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array) } else { crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove(array, index)? };
	}

	/// Removes occurrences of specified elements, in specified quantities,
	/// from the specified array. All subsequent elements are shifted left.
	/// For any element-to-be-removed specified in greater quantities than
	/// contained in the original array, no change occurs beyond the
	/// removal of the existing matching items.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except for the earliest-encountered occurrences of the specified
	/// elements. The component type of the returned array is always the same
	/// as that of the input array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElements(null, true, false)               = null
	/// ArrayUtils.removeElements([], true, false)                 = []
	/// ArrayUtils.removeElements([true], false, false)            = [true]
	/// ArrayUtils.removeElements([true, false], true, true)       = [false]
	/// ArrayUtils.removeElements([true, false, true], true)       = [false, true]
	/// ArrayUtils.removeElements([true, false, true], true, true) = [false]
	/// </pre>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param values  the values to be removed.
	/// @return A new array containing the existing elements except the
	/// earliest-encountered occurrences of the specified elements.
	/// @since 3.0.1
	pub fn remove_elements(array: &[bool], values: &[bool]) -> &[bool] {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		// only two possible values here
		/* final */ let occurrences: HashMap = HashMap::new(2);
		for /* final */ v in values {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::increment(occurrences, &Boolean::valueOf(v));
		}
		/* final */ let to_remove: BitSet = BitSet::new();
		for i in 0..array.length {
			/* final */ let key: bool = array[i];
			/* final */ let count: MutableInt = occurrences.get(key);
			if count != null {
				if count.decrement_and_get() == 0 {
					occurrences.remove(key);
				}
				to_remove.set(i);
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, to_remove) as [bool; _];
	}

	/// Removes occurrences of specified elements, in specified quantities,
	/// from the specified array. All subsequent elements are shifted left.
	/// For any element-to-be-removed specified in greater quantities than
	/// contained in the original array, no change occurs beyond the
	/// removal of the existing matching items.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except for the earliest-encountered occurrences of the specified
	/// elements. The component type of the returned array is always the same
	/// as that of the input array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElements(null, 1, 2)      = null
	/// ArrayUtils.removeElements([], 1, 2)        = []
	/// ArrayUtils.removeElements([1], 2, 3)       = [1]
	/// ArrayUtils.removeElements([1, 3], 1, 2)    = [3]
	/// ArrayUtils.removeElements([1, 3, 1], 1)    = [3, 1]
	/// ArrayUtils.removeElements([1, 3, 1], 1, 1) = [3]
	/// </pre>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param values  the values to be removed.
	/// @return A new array containing the existing elements except the
	/// earliest-encountered occurrences of the specified elements.
	/// @since 3.0.1
	pub fn remove_elements(array: &[i8], values: &[i8]) -> &[i8] {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		/* final */ let occurrences: HashMap = HashMap::new(values.length);
		for /* final */ v in values {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::increment(occurrences, &Byte::valueOf(v));
		}
		/* final */ let to_remove: BitSet = BitSet::new();
		for i in 0..array.length {
			/* final */ let key: i8 = array[i];
			/* final */ let count: MutableInt = occurrences.get(key);
			if count != null {
				if count.decrement_and_get() == 0 {
					occurrences.remove(key);
				}
				to_remove.set(i);
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, to_remove) as [i8; _];
	}

	/// Removes occurrences of specified elements, in specified quantities,
	/// from the specified array. All subsequent elements are shifted left.
	/// For any element-to-be-removed specified in greater quantities than
	/// contained in the original array, no change occurs beyond the
	/// removal of the existing matching items.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except for the earliest-encountered occurrences of the specified
	/// elements. The component type of the returned array is always the same
	/// as that of the input array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElements(null, 1, 2)      = null
	/// ArrayUtils.removeElements([], 1, 2)        = []
	/// ArrayUtils.removeElements([1], 2, 3)       = [1]
	/// ArrayUtils.removeElements([1, 3], 1, 2)    = [3]
	/// ArrayUtils.removeElements([1, 3, 1], 1)    = [3, 1]
	/// ArrayUtils.removeElements([1, 3, 1], 1, 1) = [3]
	/// </pre>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param values  the values to be removed.
	/// @return A new array containing the existing elements except the
	/// earliest-encountered occurrences of the specified elements.
	/// @since 3.0.1
	pub fn remove_elements(array: &[u16], values: &[u16]) -> &[u16] {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		/* final */ let occurrences: HashMap = HashMap::new(values.length);
		for /* final */ v in values {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::increment(occurrences, &Character::valueOf(v));
		}
		/* final */ let to_remove: BitSet = BitSet::new();
		for i in 0..array.length {
			/* final */ let key: char = array[i];
			/* final */ let count: MutableInt = occurrences.get(key);
			if count != null {
				if count.decrement_and_get() == 0 {
					occurrences.remove(key);
				}
				to_remove.set(i);
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, to_remove) as [char; _];
	}

	/// Removes occurrences of specified elements, in specified quantities,
	/// from the specified array. All subsequent elements are shifted left.
	/// For any element-to-be-removed specified in greater quantities than
	/// contained in the original array, no change occurs beyond the
	/// removal of the existing matching items.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except for the earliest-encountered occurrences of the specified
	/// elements. The component type of the returned array is always the same
	/// as that of the input array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElements(null, 1, 2)      = null
	/// ArrayUtils.removeElements([], 1, 2)        = []
	/// ArrayUtils.removeElements([1], 2, 3)       = [1]
	/// ArrayUtils.removeElements([1, 3], 1, 2)    = [3]
	/// ArrayUtils.removeElements([1, 3, 1], 1)    = [3, 1]
	/// ArrayUtils.removeElements([1, 3, 1], 1, 1) = [3]
	/// </pre>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param values  the values to be removed.
	/// @return A new array containing the existing elements except the
	/// earliest-encountered occurrences of the specified elements.
	/// @since 3.0.1
	pub fn remove_elements(array: &[f64], values: &[f64]) -> &[f64] {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		/* final */ let occurrences: HashMap = HashMap::new(values.length);
		for /* final */ v in values {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::increment(occurrences, &Double::valueOf(v));
		}
		/* final */ let to_remove: BitSet = BitSet::new();
		for i in 0..array.length {
			/* final */ let key: f64 = array[i];
			/* final */ let count: MutableInt = occurrences.get(key);
			if count != null {
				if count.decrement_and_get() == 0 {
					occurrences.remove(key);
				}
				to_remove.set(i);
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, to_remove) as [f64; _];
	}

	/// Removes occurrences of specified elements, in specified quantities,
	/// from the specified array. All subsequent elements are shifted left.
	/// For any element-to-be-removed specified in greater quantities than
	/// contained in the original array, no change occurs beyond the
	/// removal of the existing matching items.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except for the earliest-encountered occurrences of the specified
	/// elements. The component type of the returned array is always the same
	/// as that of the input array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElements(null, 1, 2)      = null
	/// ArrayUtils.removeElements([], 1, 2)        = []
	/// ArrayUtils.removeElements([1], 2, 3)       = [1]
	/// ArrayUtils.removeElements([1, 3], 1, 2)    = [3]
	/// ArrayUtils.removeElements([1, 3, 1], 1)    = [3, 1]
	/// ArrayUtils.removeElements([1, 3, 1], 1, 1) = [3]
	/// </pre>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param values  the values to be removed.
	/// @return A new array containing the existing elements except the
	/// earliest-encountered occurrences of the specified elements.
	/// @since 3.0.1
	pub fn remove_elements(array: &[f32], values: &[f32]) -> &[f32] {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		/* final */ let occurrences: HashMap = HashMap::new(values.length);
		for /* final */ v in values {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::increment(occurrences, &Float::valueOf(v));
		}
		/* final */ let to_remove: BitSet = BitSet::new();
		for i in 0..array.length {
			/* final */ let key: f32 = array[i];
			/* final */ let count: MutableInt = occurrences.get(key);
			if count != null {
				if count.decrement_and_get() == 0 {
					occurrences.remove(key);
				}
				to_remove.set(i);
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, to_remove) as [f32; _];
	}

	/// Removes occurrences of specified elements, in specified quantities,
	/// from the specified array. All subsequent elements are shifted left.
	/// For any element-to-be-removed specified in greater quantities than
	/// contained in the original array, no change occurs beyond the
	/// removal of the existing matching items.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except for the earliest-encountered occurrences of the specified
	/// elements. The component type of the returned array is always the same
	/// as that of the input array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElements(null, 1, 2)      = null
	/// ArrayUtils.removeElements([], 1, 2)        = []
	/// ArrayUtils.removeElements([1], 2, 3)       = [1]
	/// ArrayUtils.removeElements([1, 3], 1, 2)    = [3]
	/// ArrayUtils.removeElements([1, 3, 1], 1)    = [3, 1]
	/// ArrayUtils.removeElements([1, 3, 1], 1, 1) = [3]
	/// </pre>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param values  the values to be removed.
	/// @return A new array containing the existing elements except the
	/// earliest-encountered occurrences of the specified elements.
	/// @since 3.0.1
	pub fn remove_elements(array: &[i32], values: &[i32]) -> &[i32] {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		/* final */ let occurrences: HashMap = HashMap::new(values.length);
		for /* final */ v in values {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::increment(occurrences, &Integer::valueOf(v));
		}
		/* final */ let to_remove: BitSet = BitSet::new();
		for i in 0..array.length {
			/* final */ let key: i32 = array[i];
			/* final */ let count: MutableInt = occurrences.get(key);
			if count != null {
				if count.decrement_and_get() == 0 {
					occurrences.remove(key);
				}
				to_remove.set(i);
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, to_remove) as [i32; _];
	}

	/// Removes occurrences of specified elements, in specified quantities,
	/// from the specified array. All subsequent elements are shifted left.
	/// For any element-to-be-removed specified in greater quantities than
	/// contained in the original array, no change occurs beyond the
	/// removal of the existing matching items.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except for the earliest-encountered occurrences of the specified
	/// elements. The component type of the returned array is always the same
	/// as that of the input array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElements(null, 1, 2)      = null
	/// ArrayUtils.removeElements([], 1, 2)        = []
	/// ArrayUtils.removeElements([1], 2, 3)       = [1]
	/// ArrayUtils.removeElements([1, 3], 1, 2)    = [3]
	/// ArrayUtils.removeElements([1, 3, 1], 1)    = [3, 1]
	/// ArrayUtils.removeElements([1, 3, 1], 1, 1) = [3]
	/// </pre>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param values  the values to be removed.
	/// @return A new array containing the existing elements except the
	/// earliest-encountered occurrences of the specified elements.
	/// @since 3.0.1
	pub fn remove_elements(array: &[i64], values: &[i64]) -> &[i64] {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		/* final */ let occurrences: HashMap = HashMap::new(values.length);
		for /* final */ v in values {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::increment(occurrences, &Long::valueOf(v));
		}
		/* final */ let to_remove: BitSet = BitSet::new();
		for i in 0..array.length {
			/* final */ let key: i64 = array[i];
			/* final */ let count: MutableInt = occurrences.get(key);
			if count != null {
				if count.decrement_and_get() == 0 {
					occurrences.remove(key);
				}
				to_remove.set(i);
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, to_remove) as [i64; _];
	}

	/// Removes occurrences of specified elements, in specified quantities,
	/// from the specified array. All subsequent elements are shifted left.
	/// For any element-to-be-removed specified in greater quantities than
	/// contained in the original array, no change occurs beyond the
	/// removal of the existing matching items.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except for the earliest-encountered occurrences of the specified
	/// elements. The component type of the returned array is always the same
	/// as that of the input array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElements(null, 1, 2)      = null
	/// ArrayUtils.removeElements([], 1, 2)        = []
	/// ArrayUtils.removeElements([1], 2, 3)       = [1]
	/// ArrayUtils.removeElements([1, 3], 1, 2)    = [3]
	/// ArrayUtils.removeElements([1, 3, 1], 1)    = [3, 1]
	/// ArrayUtils.removeElements([1, 3, 1], 1, 1) = [3]
	/// </pre>
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param values  the values to be removed.
	/// @return A new array containing the existing elements except the
	/// earliest-encountered occurrences of the specified elements.
	/// @since 3.0.1
	pub fn remove_elements(array: &[i16], values: &[i16]) -> &[i16] {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		/* final */ let occurrences: HashMap = HashMap::new(values.length);
		for /* final */ v in values {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::increment(occurrences, &Short::valueOf(v));
		}
		/* final */ let to_remove: BitSet = BitSet::new();
		for i in 0..array.length {
			/* final */ let key: i16 = array[i];
			/* final */ let count: MutableInt = occurrences.get(key);
			if count != null {
				if count.decrement_and_get() == 0 {
					occurrences.remove(key);
				}
				to_remove.set(i);
			}
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, to_remove) as [i16; _];
	}

	/// Removes occurrences of specified elements, in specified quantities,
	/// from the specified array. All subsequent elements are shifted left.
	/// For any element-to-be-removed specified in greater quantities than
	/// contained in the original array, no change occurs beyond the
	/// removal of the existing matching items.
	/// <p>
	/// This method returns a new array with the same elements of the input
	/// array except for the earliest-encountered occurrences of the specified
	/// elements. The component type of the returned array is always the same
	/// as that of the input array.
	/// </p>
	/// <pre>
	/// ArrayUtils.removeElements(null, "a", "b")            = null
	/// ArrayUtils.removeElements([], "a", "b")              = []
	/// ArrayUtils.removeElements(["a"], "b", "c")           = ["a"]
	/// ArrayUtils.removeElements(["a", "b"], "a", "c")      = ["b"]
	/// ArrayUtils.removeElements(["a", "b", "a"], "a")      = ["b", "a"]
	/// ArrayUtils.removeElements(["a", "b", "a"], "a", "a") = ["b"]
	/// </pre>
	/// @param <T> the component type of the array
	/// @param array the input array, will not be modified, and may be {@code null}.
	/// @param values  the values to be removed.
	/// @return A new array containing the existing elements except the
	/// earliest-encountered occurrences of the specified elements.
	/// @since 3.0.1
	pub fn remove_elements<T>(array: &[T], values: &[T]) -> &[T] {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(values) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::clone(array);
		}
		/* final */ let occurrences: HashMap = HashMap::new(values.length);
		for /* final */ v in values {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::increment(occurrences, v);
		}
		/* final */ let to_remove: BitSet = BitSet::new();
		for i in 0..array.length {
			/* final */ let key: T = array[i];
			/* final */ let count: MutableInt = occurrences.get(key);
			if count != null {
				if count.decrement_and_get() == 0 {
					occurrences.remove(key);
				}
				to_remove.set(i);
			}
		}
		/* final */ let result: [T; _] = crate::org::apache::commons::lang3::array_utils::ArrayUtils::remove_at(array, to_remove) as [T; _];
		return result;
	}

	/// Reverses the order of the given array.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array  the array to reverse, may be {@code null}.
	pub fn reverse(array: &[bool]) {
		if array == null {
			return;
		}
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::reverse(array, 0, array.length);
	}

	/// Reverses the order of the given array in the given range.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array
	/// the array to reverse, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are reversed in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @since 3.2
	pub fn reverse(array: &mut [bool], start_index_inclusive: i32, end_index_exclusive: i32) {
		if array == null {
			return;
		}
		let mut i: i32 = Math::max(start_index_inclusive, 0);
		let mut j: i32 = Math::min(array.length, end_index_exclusive) - 1;
		let mut tmp: bool;
		while j > i {
			tmp = array[j];
			array[j] = array[i];
			array[i] = tmp;
			j -= 1;
			i += 1;
		}
	}

	/// Reverses the order of the given array.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array  the array to reverse, may be {@code null}
	pub fn reverse(array: &[i8]) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::reverse(array, 0, array.length);
		}
	}

	/// Reverses the order of the given array in the given range.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array
	/// the array to reverse, may be {@code null}
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are reversed in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @since 3.2
	pub fn reverse(array: &mut [i8], start_index_inclusive: i32, end_index_exclusive: i32) {
		if array == null {
			return;
		}
		let mut i: i32 = Math::max(start_index_inclusive, 0);
		let mut j: i32 = Math::min(array.length, end_index_exclusive) - 1;
		let mut tmp: i8;
		while j > i {
			tmp = array[j];
			array[j] = array[i];
			array[i] = tmp;
			j -= 1;
			i += 1;
		}
	}

	/// Reverses the order of the given array.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array  the array to reverse, may be {@code null}
	pub fn reverse(array: &[u16]) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::reverse(array, 0, array.length);
		}
	}

	/// Reverses the order of the given array in the given range.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array
	/// the array to reverse, may be {@code null}
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are reversed in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @since 3.2
	pub fn reverse(array: &mut [u16], start_index_inclusive: i32, end_index_exclusive: i32) {
		if array == null {
			return;
		}
		let mut i: i32 = Math::max(start_index_inclusive, 0);
		let mut j: i32 = Math::min(array.length, end_index_exclusive) - 1;
		let mut tmp: char;
		while j > i {
			tmp = array[j];
			array[j] = array[i];
			array[i] = tmp;
			j -= 1;
			i += 1;
		}
	}

	/// Reverses the order of the given array.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array  the array to reverse, may be {@code null}
	pub fn reverse(array: &[f64]) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::reverse(array, 0, array.length);
		}
	}

	/// Reverses the order of the given array in the given range.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array
	/// the array to reverse, may be {@code null}
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are reversed in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @since 3.2
	pub fn reverse(array: &mut [f64], start_index_inclusive: i32, end_index_exclusive: i32) {
		if array == null {
			return;
		}
		let mut i: i32 = Math::max(start_index_inclusive, 0);
		let mut j: i32 = Math::min(array.length, end_index_exclusive) - 1;
		let mut tmp: f64;
		while j > i {
			tmp = array[j];
			array[j] = array[i];
			array[i] = tmp;
			j -= 1;
			i += 1;
		}
	}

	/// Reverses the order of the given array.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array  the array to reverse, may be {@code null}.
	pub fn reverse(array: &[f32]) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::reverse(array, 0, array.length);
		}
	}

	/// Reverses the order of the given array in the given range.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array
	/// the array to reverse, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are reversed in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @since 3.2
	pub fn reverse(array: &mut [f32], start_index_inclusive: i32, end_index_exclusive: i32) {
		if array == null {
			return;
		}
		let mut i: i32 = Math::max(start_index_inclusive, 0);
		let mut j: i32 = Math::min(array.length, end_index_exclusive) - 1;
		let mut tmp: f32;
		while j > i {
			tmp = array[j];
			array[j] = array[i];
			array[i] = tmp;
			j -= 1;
			i += 1;
		}
	}

	/// Reverses the order of the given array.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array  the array to reverse, may be {@code null}.
	pub fn reverse(array: &[i32]) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::reverse(array, 0, array.length);
		}
	}

	/// Reverses the order of the given array in the given range.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array
	/// the array to reverse, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are reversed in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @since 3.2
	pub fn reverse(array: &mut [i32], start_index_inclusive: i32, end_index_exclusive: i32) {
		if array == null {
			return;
		}
		let mut i: i32 = Math::max(start_index_inclusive, 0);
		let mut j: i32 = Math::min(array.length, end_index_exclusive) - 1;
		let mut tmp: i32;
		while j > i {
			tmp = array[j];
			array[j] = array[i];
			array[i] = tmp;
			j -= 1;
			i += 1;
		}
	}

	/// Reverses the order of the given array.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array  the array to reverse, may be {@code null}.
	pub fn reverse(array: &[i64]) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::reverse(array, 0, array.length);
		}
	}

	/// Reverses the order of the given array in the given range.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array
	/// the array to reverse, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are reversed in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @since 3.2
	pub fn reverse(array: &mut [i64], start_index_inclusive: i32, end_index_exclusive: i32) {
		if array == null {
			return;
		}
		let mut i: i32 = Math::max(start_index_inclusive, 0);
		let mut j: i32 = Math::min(array.length, end_index_exclusive) - 1;
		let mut tmp: i64;
		while j > i {
			tmp = array[j];
			array[j] = array[i];
			array[i] = tmp;
			j -= 1;
			i += 1;
		}
	}

	/// Reverses the order of the given array.
	/// <p>
	/// There is no special handling for multi-dimensional arrays.
	/// </p>
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array  the array to reverse, may be {@code null}.
	pub fn reverse(array: &[java::lang::Object]) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::reverse(array, 0, array.length);
		}
	}

	/// Reverses the order of the given array in the given range.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array
	/// the array to reverse, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Under value (&lt;0) is promoted to 0, over value (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are reversed in the array. Under value (&lt; start index) results in no
	/// change. Over value (&gt;array.length) is demoted to array length.
	/// @since 3.2
	pub fn reverse(array: &mut [java::lang::Object], start_index_inclusive: i32, end_index_exclusive: i32) {
		if array == null {
			return;
		}
		let mut i: i32 = Math::max(start_index_inclusive, 0);
		let mut j: i32 = Math::min(array.length, end_index_exclusive) - 1;
		let mut tmp: Object;
		while j > i {
			tmp = array[j];
			array[j] = array[i];
			array[i] = tmp;
			j -= 1;
			i += 1;
		}
	}

	/// Reverses the order of the given array.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array  the array to reverse, may be {@code null}.
	pub fn reverse(array: &[i16]) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::reverse(array, 0, array.length);
		}
	}

	/// Reverses the order of the given array in the given range.
	/// <p>
	/// This method does nothing for a {@code null} input array.
	/// </p>
	/// @param array
	/// the array to reverse, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are reversed in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @since 3.2
	pub fn reverse(array: &mut [i16], start_index_inclusive: i32, end_index_exclusive: i32) {
		if array == null {
			return;
		}
		let mut i: i32 = Math::max(start_index_inclusive, 0);
		let mut j: i32 = Math::min(array.length, end_index_exclusive) - 1;
		let mut tmp: i16;
		while j > i {
			tmp = array[j];
			array[j] = array[i];
			array[i] = tmp;
			j -= 1;
			i += 1;
		}
	}

	/// Sets all elements of the specified array, using the provided generator supplier to compute each element.
	/// <p>
	/// If the generator supplier throws an exception, it is relayed to the caller and the array is left in an indeterminate
	/// state.
	/// </p>
	/// @param <T> type of elements of the array, may be {@code null}.
	/// @param array array to be initialized, may be {@code null}.
	/// @param generator a function accepting an index and producing the desired value for that position.
	/// @return the input array
	/// @since 3.13.0
	pub fn set_all<T>(array: &[T], generator: &java::util::function::IntFunction) -> &[T] {
		if array != null && generator != null {
			Arrays::setAll(array, generator);
		}
		return array;
	}

	/// Sets all elements of the specified array, using the provided generator supplier to compute each element.
	/// <p>
	/// If the generator supplier throws an exception, it is relayed to the caller and the array is left in an indeterminate
	/// state.
	/// </p>
	/// @param <T> type of elements of the array, may be {@code null}.
	/// @param array array to be initialized, may be {@code null}.
	/// @param generator a function accepting an index and producing the desired value for that position.
	/// @return the input array
	/// @since 3.13.0
	pub fn set_all<T>(array: &mut [T], generator: &java::util::function::Supplier) -> &[T] {
		if array != null && generator != null {
			for i in 0..array.length {
				array[i] = generator.get();
			}
		}
		return array;
	}

	/// Shifts the order of the given boolean array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array  the array to shift, may be {@code null}.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[bool], offset: i32) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::shift(array, 0, array.length, offset);
		}
	}

	/// Shifts the order of a series of elements in the given boolean array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array
	/// the array to shift, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are shifted in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[bool], mut start_index_inclusive: i32, mut end_index_exclusive: i32, mut offset: i32) {
		if array == null || start_index_inclusive >= array.length - 1 || end_index_exclusive <= 0 {
			return;
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		let mut n: i32 = end_index_exclusive - start_index_inclusive;
		if n <= 1 {
			return;
		}
		offset %= n;
		if offset < 0 {
			offset += n;
		}
		// see https://beradrian.wordpress.com/2015/04/07/shift-an-array-in-on-in-place/
		while n > 1 && offset > 0 {
			/* final */ let n_offset: i32 = n - offset;
			if offset > n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n - n_offset, n_offset);
				n = offset;
				offset -= n_offset;
			} else if offset < n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				start_index_inclusive += offset;
				n = n_offset;
			} else {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				break;
			}
		}
	}

	/// Shifts the order of the given byte array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array  the array to shift, may be {@code null}.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[i8], offset: i32) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::shift(array, 0, array.length, offset);
		}
	}

	/// Shifts the order of a series of elements in the given byte array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array
	/// the array to shift, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are shifted in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[i8], mut start_index_inclusive: i32, mut end_index_exclusive: i32, mut offset: i32) {
		if array == null || start_index_inclusive >= array.length - 1 || end_index_exclusive <= 0 {
			return;
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		let mut n: i32 = end_index_exclusive - start_index_inclusive;
		if n <= 1 {
			return;
		}
		offset %= n;
		if offset < 0 {
			offset += n;
		}
		// see https://beradrian.wordpress.com/2015/04/07/shift-an-array-in-on-in-place/
		while n > 1 && offset > 0 {
			/* final */ let n_offset: i32 = n - offset;
			if offset > n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n - n_offset, n_offset);
				n = offset;
				offset -= n_offset;
			} else if offset < n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				start_index_inclusive += offset;
				n = n_offset;
			} else {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				break;
			}
		}
	}

	/// Shifts the order of the given char array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array  the array to shift, may be {@code null}.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[u16], offset: i32) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::shift(array, 0, array.length, offset);
		}
	}

	/// Shifts the order of a series of elements in the given char array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array
	/// the array to shift, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are shifted in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[u16], mut start_index_inclusive: i32, mut end_index_exclusive: i32, mut offset: i32) {
		if array == null || start_index_inclusive >= array.length - 1 || end_index_exclusive <= 0 {
			return;
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		let mut n: i32 = end_index_exclusive - start_index_inclusive;
		if n <= 1 {
			return;
		}
		offset %= n;
		if offset < 0 {
			offset += n;
		}
		// see https://beradrian.wordpress.com/2015/04/07/shift-an-array-in-on-in-place/
		while n > 1 && offset > 0 {
			/* final */ let n_offset: i32 = n - offset;
			if offset > n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n - n_offset, n_offset);
				n = offset;
				offset -= n_offset;
			} else if offset < n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				start_index_inclusive += offset;
				n = n_offset;
			} else {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				break;
			}
		}
	}

	/// Shifts the order of the given double array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array  the array to shift, may be {@code null}.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[f64], offset: i32) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::shift(array, 0, array.length, offset);
		}
	}

	/// Shifts the order of a series of elements in the given double array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array
	/// the array to shift, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are shifted in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[f64], mut start_index_inclusive: i32, mut end_index_exclusive: i32, mut offset: i32) {
		if array == null || start_index_inclusive >= array.length - 1 || end_index_exclusive <= 0 {
			return;
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		let mut n: i32 = end_index_exclusive - start_index_inclusive;
		if n <= 1 {
			return;
		}
		offset %= n;
		if offset < 0 {
			offset += n;
		}
		// see https://beradrian.wordpress.com/2015/04/07/shift-an-array-in-on-in-place/
		while n > 1 && offset > 0 {
			/* final */ let n_offset: i32 = n - offset;
			if offset > n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n - n_offset, n_offset);
				n = offset;
				offset -= n_offset;
			} else if offset < n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				start_index_inclusive += offset;
				n = n_offset;
			} else {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				break;
			}
		}
	}

	/// Shifts the order of the given float array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array  the array to shift, may be {@code null}.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[f32], offset: i32) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::shift(array, 0, array.length, offset);
		}
	}

	/// Shifts the order of a series of elements in the given float array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array
	/// the array to shift, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are shifted in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[f32], mut start_index_inclusive: i32, mut end_index_exclusive: i32, mut offset: i32) {
		if array == null || start_index_inclusive >= array.length - 1 || end_index_exclusive <= 0 {
			return;
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		let mut n: i32 = end_index_exclusive - start_index_inclusive;
		if n <= 1 {
			return;
		}
		offset %= n;
		if offset < 0 {
			offset += n;
		}
		// see https://beradrian.wordpress.com/2015/04/07/shift-an-array-in-on-in-place/
		while n > 1 && offset > 0 {
			/* final */ let n_offset: i32 = n - offset;
			if offset > n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n - n_offset, n_offset);
				n = offset;
				offset -= n_offset;
			} else if offset < n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				start_index_inclusive += offset;
				n = n_offset;
			} else {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				break;
			}
		}
	}

	/// Shifts the order of the given int array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array  the array to shift, may be {@code null}.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[i32], offset: i32) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::shift(array, 0, array.length, offset);
		}
	}

	/// Shifts the order of a series of elements in the given int array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array
	/// the array to shift, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are shifted in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[i32], mut start_index_inclusive: i32, mut end_index_exclusive: i32, mut offset: i32) {
		if array == null || start_index_inclusive >= array.length - 1 || end_index_exclusive <= 0 {
			return;
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		let mut n: i32 = end_index_exclusive - start_index_inclusive;
		if n <= 1 {
			return;
		}
		offset %= n;
		if offset < 0 {
			offset += n;
		}
		// see https://beradrian.wordpress.com/2015/04/07/shift-an-array-in-on-in-place/
		while n > 1 && offset > 0 {
			/* final */ let n_offset: i32 = n - offset;
			if offset > n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n - n_offset, n_offset);
				n = offset;
				offset -= n_offset;
			} else if offset < n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				start_index_inclusive += offset;
				n = n_offset;
			} else {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				break;
			}
		}
	}

	/// Shifts the order of the given long array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array  the array to shift, may be {@code null}.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[i64], offset: i32) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::shift(array, 0, array.length, offset);
		}
	}

	/// Shifts the order of a series of elements in the given long array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array
	/// the array to shift, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are shifted in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[i64], mut start_index_inclusive: i32, mut end_index_exclusive: i32, mut offset: i32) {
		if array == null || start_index_inclusive >= array.length - 1 || end_index_exclusive <= 0 {
			return;
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		let mut n: i32 = end_index_exclusive - start_index_inclusive;
		if n <= 1 {
			return;
		}
		offset %= n;
		if offset < 0 {
			offset += n;
		}
		// see https://beradrian.wordpress.com/2015/04/07/shift-an-array-in-on-in-place/
		while n > 1 && offset > 0 {
			/* final */ let n_offset: i32 = n - offset;
			if offset > n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n - n_offset, n_offset);
				n = offset;
				offset -= n_offset;
			} else if offset < n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				start_index_inclusive += offset;
				n = n_offset;
			} else {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				break;
			}
		}
	}

	/// Shifts the order of the given array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array  the array to shift, may be {@code null}.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[java::lang::Object], offset: i32) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::shift(array, 0, array.length, offset);
		}
	}

	/// Shifts the order of a series of elements in the given array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array
	/// the array to shift, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are shifted in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[java::lang::Object], mut start_index_inclusive: i32, mut end_index_exclusive: i32, mut offset: i32) {
		if array == null || start_index_inclusive >= array.length - 1 || end_index_exclusive <= 0 {
			return;
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		let mut n: i32 = end_index_exclusive - start_index_inclusive;
		if n <= 1 {
			return;
		}
		offset %= n;
		if offset < 0 {
			offset += n;
		}
		// see https://beradrian.wordpress.com/2015/04/07/shift-an-array-in-on-in-place/
		while n > 1 && offset > 0 {
			/* final */ let n_offset: i32 = n - offset;
			if offset > n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n - n_offset, n_offset);
				n = offset;
				offset -= n_offset;
			} else if offset < n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				start_index_inclusive += offset;
				n = n_offset;
			} else {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				break;
			}
		}
	}

	/// Shifts the order of the given short array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array  the array to shift, may be {@code null}.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[i16], offset: i32) {
		if array != null {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::shift(array, 0, array.length, offset);
		}
	}

	/// Shifts the order of a series of elements in the given short array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for {@code null} or empty input arrays.</p>
	/// @param array
	/// the array to shift, may be {@code null}.
	/// @param startIndexInclusive
	/// the starting index. Undervalue (&lt;0) is promoted to 0, overvalue (&gt;array.length) results in no
	/// change.
	/// @param endIndexExclusive
	/// elements up to endIndex-1 are shifted in the array. Undervalue (&lt; start index) results in no
	/// change. Overvalue (&gt;array.length) is demoted to array length.
	/// @param offset
	/// The number of positions to rotate the elements.  If the offset is larger than the number of elements to
	/// rotate, than the effective offset is modulo the number of elements to rotate.
	/// @since 3.5
	pub fn shift(array: &[i16], mut start_index_inclusive: i32, mut end_index_exclusive: i32, mut offset: i32) {
		if array == null || start_index_inclusive >= array.length - 1 || end_index_exclusive <= 0 {
			return;
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		let mut n: i32 = end_index_exclusive - start_index_inclusive;
		if n <= 1 {
			return;
		}
		offset %= n;
		if offset < 0 {
			offset += n;
		}
		// see https://beradrian.wordpress.com/2015/04/07/shift-an-array-in-on-in-place/
		while n > 1 && offset > 0 {
			/* final */ let n_offset: i32 = n - offset;
			if offset > n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n - n_offset, n_offset);
				n = offset;
				offset -= n_offset;
			} else if offset < n_offset {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				start_index_inclusive += offset;
				n = n_offset;
			} else {
				crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, start_index_inclusive, start_index_inclusive + n_offset, offset);
				break;
			}
		}
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// <p>
	/// This method uses the current {@link ThreadLocalRandom} as its random number generator.
	/// </p>
	/// <p>
	/// Instances of {@link ThreadLocalRandom} are not cryptographically secure. For security-sensitive applications, consider using a {@code shuffle} method
	/// with a {@link SecureRandom} argument.
	/// </p>
	/// @param array the array to shuffle.
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[bool]) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::shuffle(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::random());
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// @param array  the array to shuffle
	/// @param random the source of randomness used to permute the elements
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[bool], random: &java::util::Random) {
		for i in ((1 + 1)..(array.length + 1)).rev() {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, i - 1, &random.nextInt(i), 1);
		}
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// <p>
	/// This method uses the current {@link ThreadLocalRandom} as its random number generator.
	/// </p>
	/// <p>
	/// Instances of {@link ThreadLocalRandom} are not cryptographically secure. For security-sensitive applications, consider using a {@code shuffle} method
	/// with a {@link SecureRandom} argument.
	/// </p>
	/// @param array the array to shuffle.
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[i8]) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::shuffle(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::random());
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// @param array  the array to shuffle
	/// @param random the source of randomness used to permute the elements
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[i8], random: &java::util::Random) {
		for i in ((1 + 1)..(array.length + 1)).rev() {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, i - 1, &random.nextInt(i), 1);
		}
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// <p>
	/// This method uses the current {@link ThreadLocalRandom} as its random number generator.
	/// </p>
	/// <p>
	/// Instances of {@link ThreadLocalRandom} are not cryptographically secure. For security-sensitive applications, consider using a {@code shuffle} method
	/// with a {@link SecureRandom} argument.
	/// </p>
	/// @param array the array to shuffle.
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[u16]) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::shuffle(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::random());
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// @param array  the array to shuffle
	/// @param random the source of randomness used to permute the elements
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[u16], random: &java::util::Random) {
		for i in ((1 + 1)..(array.length + 1)).rev() {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, i - 1, &random.nextInt(i), 1);
		}
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// <p>
	/// This method uses the current {@link ThreadLocalRandom} as its random number generator.
	/// </p>
	/// <p>
	/// Instances of {@link ThreadLocalRandom} are not cryptographically secure. For security-sensitive applications, consider using a {@code shuffle} method
	/// with a {@link SecureRandom} argument.
	/// </p>
	/// @param array the array to shuffle.
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[f64]) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::shuffle(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::random());
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// @param array  the array to shuffle
	/// @param random the source of randomness used to permute the elements
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[f64], random: &java::util::Random) {
		for i in ((1 + 1)..(array.length + 1)).rev() {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, i - 1, &random.nextInt(i), 1);
		}
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// <p>
	/// This method uses the current {@link ThreadLocalRandom} as its random number generator.
	/// </p>
	/// <p>
	/// Instances of {@link ThreadLocalRandom} are not cryptographically secure. For security-sensitive applications, consider using a {@code shuffle} method
	/// with a {@link SecureRandom} argument.
	/// </p>
	/// @param array the array to shuffle.
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[f32]) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::shuffle(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::random());
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// @param array  the array to shuffle
	/// @param random the source of randomness used to permute the elements
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[f32], random: &java::util::Random) {
		for i in ((1 + 1)..(array.length + 1)).rev() {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, i - 1, &random.nextInt(i), 1);
		}
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// <p>
	/// This method uses the current {@link ThreadLocalRandom} as its random number generator.
	/// </p>
	/// <p>
	/// Instances of {@link ThreadLocalRandom} are not cryptographically secure. For security-sensitive applications, consider using a {@code shuffle} method
	/// with a {@link SecureRandom} argument.
	/// </p>
	/// @param array the array to shuffle.
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[i32]) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::shuffle(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::random());
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// @param array  the array to shuffle
	/// @param random the source of randomness used to permute the elements
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[i32], random: &java::util::Random) {
		for i in ((1 + 1)..(array.length + 1)).rev() {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, i - 1, &random.nextInt(i), 1);
		}
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// <p>
	/// This method uses the current {@link ThreadLocalRandom} as its random number generator.
	/// </p>
	/// <p>
	/// Instances of {@link ThreadLocalRandom} are not cryptographically secure. For security-sensitive applications, consider using a {@code shuffle} method
	/// with a {@link SecureRandom} argument.
	/// </p>
	/// @param array the array to shuffle.
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[i64]) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::shuffle(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::random());
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// @param array  the array to shuffle
	/// @param random the source of randomness used to permute the elements
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[i64], random: &java::util::Random) {
		for i in ((1 + 1)..(array.length + 1)).rev() {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, i - 1, &random.nextInt(i), 1);
		}
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// <p>
	/// This method uses the current {@link ThreadLocalRandom} as its random number generator.
	/// </p>
	/// <p>
	/// Instances of {@link ThreadLocalRandom} are not cryptographically secure. For security-sensitive applications, consider using a {@code shuffle} method
	/// with a {@link SecureRandom} argument.
	/// </p>
	/// @param array the array to shuffle.
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[java::lang::Object]) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::shuffle(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::random());
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// @param array  the array to shuffle
	/// @param random the source of randomness used to permute the elements
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[java::lang::Object], random: &java::util::Random) {
		for i in ((1 + 1)..(array.length + 1)).rev() {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, i - 1, &random.nextInt(i), 1);
		}
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// <p>
	/// This method uses the current {@link ThreadLocalRandom} as its random number generator.
	/// </p>
	/// <p>
	/// Instances of {@link ThreadLocalRandom} are not cryptographically secure. For security-sensitive applications, consider using a {@code shuffle} method
	/// with a {@link SecureRandom} argument.
	/// </p>
	/// @param array the array to shuffle.
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[i16]) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::shuffle(array, &crate::org::apache::commons::lang3::array_utils::ArrayUtils::random());
	}

	/// Shuffles randomly the elements of the specified array using the <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle
	/// algorithm</a>.
	/// @param array  the array to shuffle
	/// @param random the source of randomness used to permute the elements
	/// @see <a href="https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle">Fisher-Yates shuffle algorithm</a>
	/// @since 3.6
	pub fn shuffle(array: &[i16], random: &java::util::Random) {
		for i in ((1 + 1)..(array.length + 1)).rev() {
			crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, i - 1, &random.nextInt(i), 1);
		}
	}

	/// Tests whether the given data array starts with an expected array, for example, signature bytes.
	/// <p>
	/// If both arrays are null, the method returns true. The method return false when one array is null and the other not.
	/// </p>
	/// @param data     The data to search, maybe larger than the expected data.
	/// @param expected The expected data to find.
	/// @return whether a match was found.
	/// @since 3.18.0
	pub fn starts_with(data: &[i8], expected: &[i8]) -> bool {
		if data == expected {
			return true;
		}
		if data == null || expected == null {
			return false;
		}
		/* final */ let data_len: i32 = data.length;
		if expected.length > data_len {
			return false;
		}
		if expected.length == data_len {
			// delegate to Arrays.equals() which has optimizations on Java > 8
			return Arrays::equals(data, expected);
		}
		// Once we are on Java 9+ we can delegate to Arrays here as well (or not).
		for i in 0..expected.length {
			if data[i] != expected[i] {
				return false;
			}
		}
		return true;
	}

	/// Produces a new {@code boolean} array containing the elements
	/// between the start and end indices.
	/// <p>
	/// The start index is inclusive, the end index exclusive.
	/// Null array input produces null output.
	/// </p>
	/// @param array  the array
	/// @param startIndexInclusive  the starting index. Undervalue (&lt;0)
	/// is promoted to 0, overvalue (&gt;array.length) results
	/// in an empty array.
	/// @param endIndexExclusive  elements up to endIndex-1 are present in the
	/// returned subarray. Undervalue (&lt; startIndex) produces
	/// empty array, overvalue (&gt;array.length) is demoted to
	/// array length.
	/// @return a new array containing the elements between
	/// the start and end indices.
	/// @since 2.1
	/// @see Arrays#copyOfRange(boolean[], int, int)
	pub fn subarray(array: &[bool], mut start_index_inclusive: i32, mut end_index_exclusive: i32) -> &[bool] {
		if array == null {
			unimplemented!();
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		/* final */ let new_size: i32 = end_index_exclusive - start_index_inclusive;
		if new_size <= 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_BOOLEAN_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::arraycopy(array, start_index_inclusive, 0, new_size, [bool; _]::new);
	}

	/// Produces a new {@code byte} array containing the elements
	/// between the start and end indices.
	/// <p>
	/// The start index is inclusive, the end index exclusive.
	/// Null array input produces null output.
	/// </p>
	/// @param array  the array
	/// @param startIndexInclusive  the starting index. Undervalue (&lt;0)
	/// is promoted to 0, overvalue (&gt;array.length) results
	/// in an empty array.
	/// @param endIndexExclusive  elements up to endIndex-1 are present in the
	/// returned subarray. Undervalue (&lt; startIndex) produces
	/// empty array, overvalue (&gt;array.length) is demoted to
	/// array length.
	/// @return a new array containing the elements between
	/// the start and end indices.
	/// @since 2.1
	/// @see Arrays#copyOfRange(byte[], int, int)
	pub fn subarray(array: &[i8], mut start_index_inclusive: i32, mut end_index_exclusive: i32) -> &[i8] {
		if array == null {
			unimplemented!();
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		/* final */ let new_size: i32 = end_index_exclusive - start_index_inclusive;
		if new_size <= 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_BYTE_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::arraycopy(array, start_index_inclusive, 0, new_size, [i8; _]::new);
	}

	/// Produces a new {@code char} array containing the elements
	/// between the start and end indices.
	/// <p>
	/// The start index is inclusive, the end index exclusive.
	/// Null array input produces null output.
	/// </p>
	/// @param array  the array
	/// @param startIndexInclusive  the starting index. Undervalue (&lt;0)
	/// is promoted to 0, overvalue (&gt;array.length) results
	/// in an empty array.
	/// @param endIndexExclusive  elements up to endIndex-1 are present in the
	/// returned subarray. Undervalue (&lt; startIndex) produces
	/// empty array, overvalue (&gt;array.length) is demoted to
	/// array length.
	/// @return a new array containing the elements between
	/// the start and end indices.
	/// @since 2.1
	/// @see Arrays#copyOfRange(char[], int, int)
	pub fn subarray(array: &[u16], mut start_index_inclusive: i32, mut end_index_exclusive: i32) -> &[u16] {
		if array == null {
			unimplemented!();
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		/* final */ let new_size: i32 = end_index_exclusive - start_index_inclusive;
		if new_size <= 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_CHAR_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::arraycopy(array, start_index_inclusive, 0, new_size, [char; _]::new);
	}

	/// Produces a new {@code double} array containing the elements
	/// between the start and end indices.
	/// <p>
	/// The start index is inclusive, the end index exclusive.
	/// Null array input produces null output.
	/// </p>
	/// @param array  the array
	/// @param startIndexInclusive  the starting index. Undervalue (&lt;0)
	/// is promoted to 0, overvalue (&gt;array.length) results
	/// in an empty array.
	/// @param endIndexExclusive  elements up to endIndex-1 are present in the
	/// returned subarray. Undervalue (&lt; startIndex) produces
	/// empty array, overvalue (&gt;array.length) is demoted to
	/// array length.
	/// @return a new array containing the elements between
	/// the start and end indices.
	/// @since 2.1
	/// @see Arrays#copyOfRange(double[], int, int)
	pub fn subarray(array: &[f64], mut start_index_inclusive: i32, mut end_index_exclusive: i32) -> &[f64] {
		if array == null {
			unimplemented!();
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		/* final */ let new_size: i32 = end_index_exclusive - start_index_inclusive;
		if new_size <= 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_DOUBLE_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::arraycopy(array, start_index_inclusive, 0, new_size, [f64; _]::new);
	}

	/// Produces a new {@code float} array containing the elements
	/// between the start and end indices.
	/// <p>
	/// The start index is inclusive, the end index exclusive.
	/// Null array input produces null output.
	/// </p>
	/// @param array  the array
	/// @param startIndexInclusive  the starting index. Undervalue (&lt;0)
	/// is promoted to 0, overvalue (&gt;array.length) results
	/// in an empty array.
	/// @param endIndexExclusive  elements up to endIndex-1 are present in the
	/// returned subarray. Undervalue (&lt; startIndex) produces
	/// empty array, overvalue (&gt;array.length) is demoted to
	/// array length.
	/// @return a new array containing the elements between
	/// the start and end indices.
	/// @since 2.1
	/// @see Arrays#copyOfRange(float[], int, int)
	pub fn subarray(array: &[f32], mut start_index_inclusive: i32, mut end_index_exclusive: i32) -> &[f32] {
		if array == null {
			unimplemented!();
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		/* final */ let new_size: i32 = end_index_exclusive - start_index_inclusive;
		if new_size <= 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_FLOAT_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::arraycopy(array, start_index_inclusive, 0, new_size, [f32; _]::new);
	}

	/// Produces a new {@code int} array containing the elements
	/// between the start and end indices.
	/// <p>
	/// The start index is inclusive, the end index exclusive.
	/// Null array input produces null output.
	/// </p>
	/// @param array  the array
	/// @param startIndexInclusive  the starting index. Undervalue (&lt;0)
	/// is promoted to 0, overvalue (&gt;array.length) results
	/// in an empty array.
	/// @param endIndexExclusive  elements up to endIndex-1 are present in the
	/// returned subarray. Undervalue (&lt; startIndex) produces
	/// empty array, overvalue (&gt;array.length) is demoted to
	/// array length.
	/// @return a new array containing the elements between
	/// the start and end indices.
	/// @since 2.1
	/// @see Arrays#copyOfRange(int[], int, int)
	pub fn subarray(array: &[i32], mut start_index_inclusive: i32, mut end_index_exclusive: i32) -> &[i32] {
		if array == null {
			unimplemented!();
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		/* final */ let new_size: i32 = end_index_exclusive - start_index_inclusive;
		if new_size <= 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_INT_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::arraycopy(array, start_index_inclusive, 0, new_size, [i32; _]::new);
	}

	/// Produces a new {@code long} array containing the elements
	/// between the start and end indices.
	/// <p>
	/// The start index is inclusive, the end index exclusive.
	/// Null array input produces null output.
	/// </p>
	/// @param array  the array
	/// @param startIndexInclusive  the starting index. Undervalue (&lt;0)
	/// is promoted to 0, overvalue (&gt;array.length) results
	/// in an empty array.
	/// @param endIndexExclusive  elements up to endIndex-1 are present in the
	/// returned subarray. Undervalue (&lt; startIndex) produces
	/// empty array, overvalue (&gt;array.length) is demoted to
	/// array length.
	/// @return a new array containing the elements between
	/// the start and end indices.
	/// @since 2.1
	/// @see Arrays#copyOfRange(long[], int, int)
	pub fn subarray(array: &[i64], mut start_index_inclusive: i32, mut end_index_exclusive: i32) -> &[i64] {
		if array == null {
			unimplemented!();
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		/* final */ let new_size: i32 = end_index_exclusive - start_index_inclusive;
		if new_size <= 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_LONG_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::arraycopy(array, start_index_inclusive, 0, new_size, [i64; _]::new);
	}

	/// Produces a new {@code short} array containing the elements
	/// between the start and end indices.
	/// <p>
	/// The start index is inclusive, the end index exclusive.
	/// Null array input produces null output.
	/// </p>
	/// @param array  the array
	/// @param startIndexInclusive  the starting index. Undervalue (&lt;0)
	/// is promoted to 0, overvalue (&gt;array.length) results
	/// in an empty array.
	/// @param endIndexExclusive  elements up to endIndex-1 are present in the
	/// returned subarray. Undervalue (&lt; startIndex) produces
	/// empty array, overvalue (&gt;array.length) is demoted to
	/// array length.
	/// @return a new array containing the elements between
	/// the start and end indices.
	/// @since 2.1
	/// @see Arrays#copyOfRange(short[], int, int)
	pub fn subarray(array: &[i16], mut start_index_inclusive: i32, mut end_index_exclusive: i32) -> &[i16] {
		if array == null {
			unimplemented!();
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		/* final */ let new_size: i32 = end_index_exclusive - start_index_inclusive;
		if new_size <= 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_SHORT_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::arraycopy(array, start_index_inclusive, 0, new_size, [i16; _]::new);
	}

	/// Produces a new array containing the elements between
	/// the start and end indices.
	/// <p>
	/// The start index is inclusive, the end index exclusive.
	/// Null array input produces null output.
	/// </p>
	/// <p>
	/// The component type of the subarray is always the same as
	/// that of the input array. Thus, if the input is an array of type
	/// {@link Date}, the following usage is envisaged:
	/// </p>
	/// <pre>
	/// Date[] someDates = (Date[]) ArrayUtils.subarray(allDates, 2, 5);
	/// </pre>
	/// @param <T> the component type of the array
	/// @param array  the array
	/// @param startIndexInclusive  the starting index. Undervalue (&lt;0)
	/// is promoted to 0, overvalue (&gt;array.length) results
	/// in an empty array.
	/// @param endIndexExclusive  elements up to endIndex-1 are present in the
	/// returned subarray. Undervalue (&lt; startIndex) produces
	/// empty array, overvalue (&gt;array.length) is demoted to
	/// array length.
	/// @return a new array containing the elements between
	/// the start and end indices.
	/// @since 2.1
	/// @see Arrays#copyOfRange(Object[], int, int)
	pub fn subarray<T>(array: &[T], mut start_index_inclusive: i32, mut end_index_exclusive: i32) -> &[T] {
		if array == null {
			unimplemented!();
		}
		start_index_inclusive = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(start_index_inclusive);
		end_index_exclusive = Math::min(end_index_exclusive, array.length);
		/* final */ let new_size: i32 = end_index_exclusive - start_index_inclusive;
		/* final */ let r#type: Class = crate::org::apache::commons::lang3::array_utils::ArrayUtils::get_component_type(array);
		if new_size <= 0 {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::new_instance(r#type, 0);
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::arraycopy(array, start_index_inclusive, 0, new_size, || crate::org::apache::commons::lang3::array_utils::ArrayUtils::new_instance(r#type, new_size));
	}

	/// Swaps two elements in the given boolean array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for a {@code null} or empty input array or for overflow indices.
	/// Negative indices are promoted to 0(zero).</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 2) -&gt; [3, 2, 1]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 0) -&gt; [1, 2, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 1, 0) -&gt; [2, 1, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 5) -&gt; [1, 2, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], -1, 1) -&gt; [2, 1, 3]</li>
	/// </ul>
	/// @param array  the array to swap, may be {@code null}.
	/// @param offset1 the index of the first element to swap
	/// @param offset2 the index of the second element to swap
	/// @since 3.5
	pub fn swap(array: &[bool], offset1: i32, offset2: i32) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, offset1, offset2, 1);
	}

	/// Swaps a series of elements in the given boolean array.
	/// <p>This method does nothing for a {@code null} or empty input array or
	/// for overflow indices. Negative indices are promoted to 0(zero). If any
	/// of the sub-arrays to swap falls outside of the given array, then the
	/// swap is stopped at the end of the array and as many as possible elements
	/// are swapped.</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([true, false, true, false], 0, 2, 1) -&gt; [true, false, true, false]</li>
	/// <li>ArrayUtils.swap([true, false, true, false], 0, 0, 1) -&gt; [true, false, true, false]</li>
	/// <li>ArrayUtils.swap([true, false, true, false], 0, 2, 2) -&gt; [true, false, true, false]</li>
	/// <li>ArrayUtils.swap([true, false, true, false], -3, 2, 2) -&gt; [true, false, true, false]</li>
	/// <li>ArrayUtils.swap([true, false, true, false], 0, 3, 3) -&gt; [false, false, true, true]</li>
	/// </ul>
	/// @param array the array to swap, may be {@code null}.
	/// @param offset1 the index of the first element in the series to swap
	/// @param offset2 the index of the second element in the series to swap
	/// @param len the number of elements to swap starting with the given indices
	/// @since 3.5
	pub fn swap(array: &mut [bool], mut offset1: i32, mut offset2: i32, mut len: i32) {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || offset1 >= array.length || offset2 >= array.length {
			return;
		}
		offset1 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset1);
		offset2 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset2);
		len = Math::min(&Math::min(len, array.length - offset1), array.length - offset2);
		{
			let mut i: i32 = 0;
			while i < len {
				/* final */ let aux: bool = array[offset1];
				array[offset1] = array[offset2];
				array[offset2] = aux;
				i += 1;
				offset1 += 1;
				offset2 += 1;
			}
		}
	}

	/// Swaps two elements in the given byte array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for a {@code null} or empty input array or for overflow indices.
	/// Negative indices are promoted to 0(zero).</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 2) -&gt; [3, 2, 1]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 0) -&gt; [1, 2, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 1, 0) -&gt; [2, 1, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 5) -&gt; [1, 2, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], -1, 1) -&gt; [2, 1, 3]</li>
	/// </ul>
	/// @param array  the array to swap, may be {@code null}.
	/// @param offset1 the index of the first element to swap
	/// @param offset2 the index of the second element to swap
	/// @since 3.5
	pub fn swap(array: &[i8], offset1: i32, offset2: i32) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, offset1, offset2, 1);
	}

	/// Swaps a series of elements in the given byte array.
	/// <p>This method does nothing for a {@code null} or empty input array or
	/// for overflow indices. Negative indices are promoted to 0(zero). If any
	/// of the sub-arrays to swap falls outside of the given array, then the
	/// swap is stopped at the end of the array and as many as possible elements
	/// are swapped.</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 2, 1) -&gt; [3, 2, 1, 4]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 0, 1) -&gt; [1, 2, 3, 4]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 2, 0, 2) -&gt; [3, 4, 1, 2]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], -3, 2, 2) -&gt; [3, 4, 1, 2]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 3, 3) -&gt; [4, 2, 3, 1]</li>
	/// </ul>
	/// @param array the array to swap, may be {@code null}.
	/// @param offset1 the index of the first element in the series to swap
	/// @param offset2 the index of the second element in the series to swap
	/// @param len the number of elements to swap starting with the given indices
	/// @since 3.5
	pub fn swap(array: &mut [i8], mut offset1: i32, mut offset2: i32, mut len: i32) {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || offset1 >= array.length || offset2 >= array.length {
			return;
		}
		offset1 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset1);
		offset2 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset2);
		len = Math::min(&Math::min(len, array.length - offset1), array.length - offset2);
		{
			let mut i: i32 = 0;
			while i < len {
				/* final */ let aux: i8 = array[offset1];
				array[offset1] = array[offset2];
				array[offset2] = aux;
				i += 1;
				offset1 += 1;
				offset2 += 1;
			}
		}
	}

	/// Swaps two elements in the given char array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for a {@code null} or empty input array or for overflow indices.
	/// Negative indices are promoted to 0(zero).</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 2) -&gt; [3, 2, 1]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 0) -&gt; [1, 2, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 1, 0) -&gt; [2, 1, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 5) -&gt; [1, 2, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], -1, 1) -&gt; [2, 1, 3]</li>
	/// </ul>
	/// @param array  the array to swap, may be {@code null}.
	/// @param offset1 the index of the first element to swap
	/// @param offset2 the index of the second element to swap
	/// @since 3.5
	pub fn swap(array: &[u16], offset1: i32, offset2: i32) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, offset1, offset2, 1);
	}

	/// Swaps a series of elements in the given char array.
	/// <p>This method does nothing for a {@code null} or empty input array or
	/// for overflow indices. Negative indices are promoted to 0(zero). If any
	/// of the sub-arrays to swap falls outside of the given array, then the
	/// swap is stopped at the end of the array and as many as possible elements
	/// are swapped.</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 2, 1) -&gt; [3, 2, 1, 4]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 0, 1) -&gt; [1, 2, 3, 4]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 2, 0, 2) -&gt; [3, 4, 1, 2]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], -3, 2, 2) -&gt; [3, 4, 1, 2]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 3, 3) -&gt; [4, 2, 3, 1]</li>
	/// </ul>
	/// @param array the array to swap, may be {@code null}.
	/// @param offset1 the index of the first element in the series to swap
	/// @param offset2 the index of the second element in the series to swap
	/// @param len the number of elements to swap starting with the given indices
	/// @since 3.5
	pub fn swap(array: &mut [u16], mut offset1: i32, mut offset2: i32, mut len: i32) {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || offset1 >= array.length || offset2 >= array.length {
			return;
		}
		offset1 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset1);
		offset2 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset2);
		len = Math::min(&Math::min(len, array.length - offset1), array.length - offset2);
		{
			let mut i: i32 = 0;
			while i < len {
				/* final */ let aux: char = array[offset1];
				array[offset1] = array[offset2];
				array[offset2] = aux;
				i += 1;
				offset1 += 1;
				offset2 += 1;
			}
		}
	}

	/// Swaps two elements in the given double array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for a {@code null} or empty input array or for overflow indices.
	/// Negative indices are promoted to 0(zero).</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 2) -&gt; [3, 2, 1]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 0) -&gt; [1, 2, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 1, 0) -&gt; [2, 1, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 5) -&gt; [1, 2, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], -1, 1) -&gt; [2, 1, 3]</li>
	/// </ul>
	/// @param array  the array to swap, may be {@code null}.
	/// @param offset1 the index of the first element to swap
	/// @param offset2 the index of the second element to swap
	/// @since 3.5
	pub fn swap(array: &[f64], offset1: i32, offset2: i32) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, offset1, offset2, 1);
	}

	/// Swaps a series of elements in the given double array.
	/// <p>This method does nothing for a {@code null} or empty input array or
	/// for overflow indices. Negative indices are promoted to 0(zero). If any
	/// of the sub-arrays to swap falls outside of the given array, then the
	/// swap is stopped at the end of the array and as many as possible elements
	/// are swapped.</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 2, 1) -&gt; [3, 2, 1, 4]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 0, 1) -&gt; [1, 2, 3, 4]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 2, 0, 2) -&gt; [3, 4, 1, 2]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], -3, 2, 2) -&gt; [3, 4, 1, 2]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 3, 3) -&gt; [4, 2, 3, 1]</li>
	/// </ul>
	/// @param array the array to swap, may be {@code null}.
	/// @param offset1 the index of the first element in the series to swap
	/// @param offset2 the index of the second element in the series to swap
	/// @param len the number of elements to swap starting with the given indices
	/// @since 3.5
	pub fn swap(array: &mut [f64], mut offset1: i32, mut offset2: i32, mut len: i32) {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || offset1 >= array.length || offset2 >= array.length {
			return;
		}
		offset1 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset1);
		offset2 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset2);
		len = Math::min(&Math::min(len, array.length - offset1), array.length - offset2);
		{
			let mut i: i32 = 0;
			while i < len {
				/* final */ let aux: f64 = array[offset1];
				array[offset1] = array[offset2];
				array[offset2] = aux;
				i += 1;
				offset1 += 1;
				offset2 += 1;
			}
		}
	}

	/// Swaps two elements in the given float array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for a {@code null} or empty input array or for overflow indices.
	/// Negative indices are promoted to 0(zero).</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 2) -&gt; [3, 2, 1]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 0) -&gt; [1, 2, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 1, 0) -&gt; [2, 1, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 5) -&gt; [1, 2, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], -1, 1) -&gt; [2, 1, 3]</li>
	/// </ul>
	/// @param array  the array to swap, may be {@code null}.
	/// @param offset1 the index of the first element to swap
	/// @param offset2 the index of the second element to swap
	/// @since 3.5
	pub fn swap(array: &[f32], offset1: i32, offset2: i32) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, offset1, offset2, 1);
	}

	/// Swaps a series of elements in the given float array.
	/// <p>This method does nothing for a {@code null} or empty input array or
	/// for overflow indices. Negative indices are promoted to 0(zero). If any
	/// of the sub-arrays to swap falls outside of the given array, then the
	/// swap is stopped at the end of the array and as many as possible elements
	/// are swapped.</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 2, 1) -&gt; [3, 2, 1, 4]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 0, 1) -&gt; [1, 2, 3, 4]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 2, 0, 2) -&gt; [3, 4, 1, 2]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], -3, 2, 2) -&gt; [3, 4, 1, 2]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 3, 3) -&gt; [4, 2, 3, 1]</li>
	/// </ul>
	/// @param array the array to swap, may be {@code null}.
	/// @param offset1 the index of the first element in the series to swap
	/// @param offset2 the index of the second element in the series to swap
	/// @param len the number of elements to swap starting with the given indices
	/// @since 3.5
	pub fn swap(array: &mut [f32], mut offset1: i32, mut offset2: i32, mut len: i32) {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || offset1 >= array.length || offset2 >= array.length {
			return;
		}
		offset1 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset1);
		offset2 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset2);
		len = Math::min(&Math::min(len, array.length - offset1), array.length - offset2);
		{
			let mut i: i32 = 0;
			while i < len {
				/* final */ let aux: f32 = array[offset1];
				array[offset1] = array[offset2];
				array[offset2] = aux;
				i += 1;
				offset1 += 1;
				offset2 += 1;
			}
		}
	}

	/// Swaps two elements in the given int array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for a {@code null} or empty input array or for overflow indices.
	/// Negative indices are promoted to 0(zero).</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 2) -&gt; [3, 2, 1]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 0) -&gt; [1, 2, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 1, 0) -&gt; [2, 1, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 5) -&gt; [1, 2, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], -1, 1) -&gt; [2, 1, 3]</li>
	/// </ul>
	/// @param array  the array to swap, may be {@code null}
	/// @param offset1 the index of the first element to swap
	/// @param offset2 the index of the second element to swap
	/// @since 3.5
	pub fn swap(array: &[i32], offset1: i32, offset2: i32) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, offset1, offset2, 1);
	}

	/// Swaps a series of elements in the given int array.
	/// <p>This method does nothing for a {@code null} or empty input array or
	/// for overflow indices. Negative indices are promoted to 0(zero). If any
	/// of the sub-arrays to swap falls outside of the given array, then the
	/// swap is stopped at the end of the array and as many as possible elements
	/// are swapped.</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 2, 1) -&gt; [3, 2, 1, 4]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 0, 1) -&gt; [1, 2, 3, 4]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 2, 0, 2) -&gt; [3, 4, 1, 2]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], -3, 2, 2) -&gt; [3, 4, 1, 2]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 3, 3) -&gt; [4, 2, 3, 1]</li>
	/// </ul>
	/// @param array the array to swap, may be {@code null}
	/// @param offset1 the index of the first element in the series to swap
	/// @param offset2 the index of the second element in the series to swap
	/// @param len the number of elements to swap starting with the given indices
	/// @since 3.5
	pub fn swap(array: &mut [i32], mut offset1: i32, mut offset2: i32, mut len: i32) {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || offset1 >= array.length || offset2 >= array.length {
			return;
		}
		offset1 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset1);
		offset2 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset2);
		len = Math::min(&Math::min(len, array.length - offset1), array.length - offset2);
		{
			let mut i: i32 = 0;
			while i < len {
				/* final */ let aux: i32 = array[offset1];
				array[offset1] = array[offset2];
				array[offset2] = aux;
				i += 1;
				offset1 += 1;
				offset2 += 1;
			}
		}
	}

	/// Swaps two elements in the given long array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for a {@code null} or empty input array or for overflow indices.
	/// Negative indices are promoted to 0(zero).</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([true, false, true], 0, 2) -&gt; [true, false, true]</li>
	/// <li>ArrayUtils.swap([true, false, true], 0, 0) -&gt; [true, false, true]</li>
	/// <li>ArrayUtils.swap([true, false, true], 1, 0) -&gt; [false, true, true]</li>
	/// <li>ArrayUtils.swap([true, false, true], 0, 5) -&gt; [true, false, true]</li>
	/// <li>ArrayUtils.swap([true, false, true], -1, 1) -&gt; [false, true, true]</li>
	/// </ul>
	/// @param array  the array to swap, may be {@code null}
	/// @param offset1 the index of the first element to swap
	/// @param offset2 the index of the second element to swap
	/// @since 3.5
	pub fn swap(array: &[i64], offset1: i32, offset2: i32) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, offset1, offset2, 1);
	}

	/// Swaps a series of elements in the given long array.
	/// <p>This method does nothing for a {@code null} or empty input array or
	/// for overflow indices. Negative indices are promoted to 0(zero). If any
	/// of the sub-arrays to swap falls outside of the given array, then the
	/// swap is stopped at the end of the array and as many as possible elements
	/// are swapped.</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 2, 1) -&gt; [3, 2, 1, 4]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 0, 1) -&gt; [1, 2, 3, 4]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 2, 0, 2) -&gt; [3, 4, 1, 2]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], -3, 2, 2) -&gt; [3, 4, 1, 2]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 3, 3) -&gt; [4, 2, 3, 1]</li>
	/// </ul>
	/// @param array the array to swap, may be {@code null}
	/// @param offset1 the index of the first element in the series to swap
	/// @param offset2 the index of the second element in the series to swap
	/// @param len the number of elements to swap starting with the given indices
	/// @since 3.5
	pub fn swap(array: &mut [i64], mut offset1: i32, mut offset2: i32, mut len: i32) {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || offset1 >= array.length || offset2 >= array.length {
			return;
		}
		offset1 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset1);
		offset2 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset2);
		len = Math::min(&Math::min(len, array.length - offset1), array.length - offset2);
		{
			let mut i: i32 = 0;
			while i < len {
				/* final */ let aux: i64 = array[offset1];
				array[offset1] = array[offset2];
				array[offset2] = aux;
				i += 1;
				offset1 += 1;
				offset2 += 1;
			}
		}
	}

	/// Swaps two elements in the given array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for a {@code null} or empty input array or for overflow indices.
	/// Negative indices are promoted to 0(zero).</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap(["1", "2", "3"], 0, 2) -&gt; ["3", "2", "1"]</li>
	/// <li>ArrayUtils.swap(["1", "2", "3"], 0, 0) -&gt; ["1", "2", "3"]</li>
	/// <li>ArrayUtils.swap(["1", "2", "3"], 1, 0) -&gt; ["2", "1", "3"]</li>
	/// <li>ArrayUtils.swap(["1", "2", "3"], 0, 5) -&gt; ["1", "2", "3"]</li>
	/// <li>ArrayUtils.swap(["1", "2", "3"], -1, 1) -&gt; ["2", "1", "3"]</li>
	/// </ul>
	/// @param array the array to swap, may be {@code null}
	/// @param offset1 the index of the first element to swap
	/// @param offset2 the index of the second element to swap
	/// @since 3.5
	pub fn swap(array: &[java::lang::Object], offset1: i32, offset2: i32) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, offset1, offset2, 1);
	}

	/// Swaps a series of elements in the given array.
	/// <p>This method does nothing for a {@code null} or empty input array or
	/// for overflow indices. Negative indices are promoted to 0(zero). If any
	/// of the sub-arrays to swap falls outside of the given array, then the
	/// swap is stopped at the end of the array and as many as possible elements
	/// are swapped.</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap(["1", "2", "3", "4"], 0, 2, 1) -&gt; ["3", "2", "1", "4"]</li>
	/// <li>ArrayUtils.swap(["1", "2", "3", "4"], 0, 0, 1) -&gt; ["1", "2", "3", "4"]</li>
	/// <li>ArrayUtils.swap(["1", "2", "3", "4"], 2, 0, 2) -&gt; ["3", "4", "1", "2"]</li>
	/// <li>ArrayUtils.swap(["1", "2", "3", "4"], -3, 2, 2) -&gt; ["3", "4", "1", "2"]</li>
	/// <li>ArrayUtils.swap(["1", "2", "3", "4"], 0, 3, 3) -&gt; ["4", "2", "3", "1"]</li>
	/// </ul>
	/// @param array the array to swap, may be {@code null}
	/// @param offset1 the index of the first element in the series to swap
	/// @param offset2 the index of the second element in the series to swap
	/// @param len the number of elements to swap starting with the given indices
	/// @since 3.5
	pub fn swap(array: &mut [java::lang::Object], mut offset1: i32, mut offset2: i32, mut len: i32) {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || offset1 >= array.length || offset2 >= array.length {
			return;
		}
		offset1 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset1);
		offset2 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset2);
		len = Math::min(&Math::min(len, array.length - offset1), array.length - offset2);
		{
			let mut i: i32 = 0;
			while i < len {
				/* final */ let aux: Object = array[offset1];
				array[offset1] = array[offset2];
				array[offset2] = aux;
				i += 1;
				offset1 += 1;
				offset2 += 1;
			}
		}
	}

	/// Swaps two elements in the given short array.
	/// <p>There is no special handling for multi-dimensional arrays. This method
	/// does nothing for a {@code null} or empty input array or for overflow indices.
	/// Negative indices are promoted to 0(zero).</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 2) -&gt; [3, 2, 1]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 0) -&gt; [1, 2, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 1, 0) -&gt; [2, 1, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], 0, 5) -&gt; [1, 2, 3]</li>
	/// <li>ArrayUtils.swap([1, 2, 3], -1, 1) -&gt; [2, 1, 3]</li>
	/// </ul>
	/// @param array  the array to swap, may be {@code null}
	/// @param offset1 the index of the first element to swap
	/// @param offset2 the index of the second element to swap
	/// @since 3.5
	pub fn swap(array: &[i16], offset1: i32, offset2: i32) {
		crate::org::apache::commons::lang3::array_utils::ArrayUtils::swap(array, offset1, offset2, 1);
	}

	/// Swaps a series of elements in the given short array.
	/// <p>This method does nothing for a {@code null} or empty input array or
	/// for overflow indices. Negative indices are promoted to 0(zero). If any
	/// of the sub-arrays to swap falls outside of the given array, then the
	/// swap is stopped at the end of the array and as many as possible elements
	/// are swapped.</p>
	/// Examples:
	/// <ul>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 2, 1) -&gt; [3, 2, 1, 4]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 0, 1) -&gt; [1, 2, 3, 4]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 2, 0, 2) -&gt; [3, 4, 1, 2]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], -3, 2, 2) -&gt; [3, 4, 1, 2]</li>
	/// <li>ArrayUtils.swap([1, 2, 3, 4], 0, 3, 3) -&gt; [4, 2, 3, 1]</li>
	/// </ul>
	/// @param array the array to swap, may be {@code null}
	/// @param offset1 the index of the first element in the series to swap
	/// @param offset2 the index of the second element in the series to swap
	/// @param len the number of elements to swap starting with the given indices
	/// @since 3.5
	pub fn swap(array: &mut [i16], mut offset1: i32, mut offset2: i32, mut len: i32) {
		if crate::org::apache::commons::lang3::array_utils::ArrayUtils::is_empty(array) || offset1 >= array.length || offset2 >= array.length {
			return;
		}
		offset1 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset1);
		offset2 = crate::org::apache::commons::lang3::array_utils::ArrayUtils::max0(offset2);
		if offset1 == offset2 {
			return;
		}
		len = Math::min(&Math::min(len, array.length - offset1), array.length - offset2);
		{
			let mut i: i32 = 0;
			while i < len {
				/* final */ let aux: i16 = array[offset1];
				array[offset1] = array[offset2];
				array[offset2] = aux;
				i += 1;
				offset1 += 1;
				offset2 += 1;
			}
		}
	}

	/// Create a type-safe generic array.
	/// <p>
	/// The Java language does not allow an array to be created from a generic type:
	/// </p>
	/// <pre>
	/// public static &lt;T&gt; T[] createAnArray(int size) {
	/// return new T[size]; // compiler error here
	/// }
	/// public static &lt;T&gt; T[] createAnArray(int size) {
	/// return (T[]) new Object[size]; // ClassCastException at runtime
	/// }
	/// </pre>
	/// <p>
	/// Therefore new arrays of generic types can be created with this method.
	/// For example, an array of Strings can be created:
	/// </p>
	/// <pre>{@code
	/// String[] array = ArrayUtils.toArray("1", "2");
	/// String[] emptyArray = ArrayUtils.<String>toArray();
	/// }</pre>
	/// <p>
	/// The method is typically used in scenarios, where the caller itself uses generic types
	/// that have to be combined into an array.
	/// </p>
	/// <p>
	/// Note, this method makes only sense to provide arguments of the same type so that the
	/// compiler can deduce the type of the array itself. While it is possible to select the
	/// type explicitly like in
	/// {@code Number[] array = ArrayUtils.<Number>toArray(Integer.valueOf(42), Double.valueOf(Math.PI))},
	/// there is no real advantage when compared to
	/// {@code new Number[] {Integer.valueOf(42), Double.valueOf(Math.PI)}}.
	/// </p>
	/// @param  <T>   the array's element type
	/// @param  items  the varargs array items, null allowed
	/// @return the array, not null unless a null array is passed in
	/// @since 3.0
	pub fn to_array<T>(items: &[T]) -> &[T] {
		return items;
	}

	/// Converts the given array into a {@link java.util.Map}. Each element of the array
	/// must be either a {@link java.util.Map.Entry} or an Array, containing at least two
	/// elements, where the first element is used as key and the second as
	/// value.
	/// <p>
	/// This method can be used to initialize:
	/// </p>
	/// <pre>
	/// // Create a Map mapping colors.
	/// Map colorMap = ArrayUtils.toMap(new String[][] {
	/// {"RED", "#FF0000"},
	/// {"GREEN", "#00FF00"},
	/// {"BLUE", "#0000FF"}});
	/// </pre>
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  an array whose elements are either a {@link java.util.Map.Entry} or
	/// an Array containing at least two elements, may be {@code null}
	/// @return a {@link Map} that was created from the array
	/// @throws IllegalArgumentException  if one element of this Array is
	/// itself an Array containing less than two elements
	/// @throws IllegalArgumentException  if the array contains elements other
	/// than {@link java.util.Map.Entry} and an Array
	pub fn to_map(array: &[java::lang::Object]) -> java::util::Map {
		if array == null {
			unimplemented!();
		}
		/* final */ let map: Map = HashMap::new((array.length * 1.5) as i32);
		for i in 0..array.length {
			/* final */ let object: Object = array[i];
			if java::lang::instance_of::<Entry>(object) {
				/* final */ let entry: Entry = object as Entry;
				map.put(&entry.getKey(), &entry.getValue());
			} else if java::lang::instance_of::<[Object; _]>(object) {
				/* final */ let entry: [Object; _] = object as [Object; _];
				if entry.length < 2 {
					return Err(IllegalArgumentException::new("Array element " + i + ", '" + object + "', has a length less than 2"));
				}
				map.put(entry[0], entry[1]);
			} else {
				return Err(IllegalArgumentException::new("Array element " + i + ", '" + object + "', is neither of type Map.Entry nor an Array"));
			}
		}
		return map;
	}

	/// Converts an array of primitive booleans to objects.
	/// <p>This method returns {@code null} for a {@code null} input array.</p>
	/// @param array  a {@code boolean} array
	/// @return a {@link Boolean} array, {@code null} if null array input
	pub fn to_object(array: &[bool]) -> &[java::lang::Boolean] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_BOOLEAN_OBJECT_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::set_all(&[None; array.length], |i| if array[i] { Boolean::TRUE } else { Boolean::FALSE });
	}

	/// Converts an array of primitive bytes to objects.
	/// <p>This method returns {@code null} for a {@code null} input array.</p>
	/// @param array  a {@code byte} array
	/// @return a {@link Byte} array, {@code null} if null array input
	pub fn to_object(array: &[i8]) -> &[java::lang::Byte] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_BYTE_OBJECT_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::set_all(&[None; array.length], |i| Byte::valueOf(array[i]));
	}

	/// Converts an array of primitive chars to objects.
	/// <p>This method returns {@code null} for a {@code null} input array.</p>
	/// @param array a {@code char} array
	/// @return a {@link Character} array, {@code null} if null array input
	pub fn to_object(array: &[u16]) -> &[java::lang::Character] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_CHARACTER_OBJECT_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::set_all(&[None; array.length], |i| Character::valueOf(array[i]));
	}

	/// Converts an array of primitive doubles to objects.
	/// <p>This method returns {@code null} for a {@code null} input array.</p>
	/// @param array  a {@code double} array
	/// @return a {@link Double} array, {@code null} if null array input
	pub fn to_object(array: &[f64]) -> &[java::lang::Double] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_DOUBLE_OBJECT_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::set_all(&[None; array.length], |i| Double::valueOf(array[i]));
	}

	/// Converts an array of primitive floats to objects.
	/// <p>This method returns {@code null} for a {@code null} input array.</p>
	/// @param array  a {@code float} array
	/// @return a {@link Float} array, {@code null} if null array input
	pub fn to_object(array: &[f32]) -> &[java::lang::Float] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_FLOAT_OBJECT_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::set_all(&[None; array.length], |i| Float::valueOf(array[i]));
	}

	/// Converts an array of primitive ints to objects.
	/// <p>This method returns {@code null} for a {@code null} input array.</p>
	/// @param array  an {@code int} array
	/// @return an {@link Integer} array, {@code null} if null array input
	pub fn to_object(array: &[i32]) -> &[java::lang::Integer] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_INTEGER_OBJECT_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::set_all(&[None; array.length], |i| Integer::valueOf(array[i]));
	}

	/// Converts an array of primitive longs to objects.
	/// <p>This method returns {@code null} for a {@code null} input array.</p>
	/// @param array  a {@code long} array
	/// @return a {@link Long} array, {@code null} if null array input
	pub fn to_object(array: &[i64]) -> &[java::lang::Long] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_LONG_OBJECT_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::set_all(&[None; array.length], |i| Long::valueOf(array[i]));
	}

	/// Converts an array of primitive shorts to objects.
	/// <p>This method returns {@code null} for a {@code null} input array.</p>
	/// @param array  a {@code short} array
	/// @return a {@link Short} array, {@code null} if null array input
	pub fn to_object(array: &[i16]) -> &[java::lang::Short] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_SHORT_OBJECT_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::set_all(&[None; array.length], |i| Short::valueOf(array[i]));
	}

	/// Converts an array of object Booleans to primitives.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// <p>
	/// Null array elements map to false, like {@code Boolean.parseBoolean(null)} and its callers return false.
	/// </p>
	/// @param array a {@link Boolean} array, may be {@code null}
	/// @return a {@code boolean} array, {@code null} if null array input
	pub fn to_primitive(array: &[java::lang::Boolean]) -> &[bool] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::to_primitive(array, false);
	}

	/// Converts an array of object Booleans to primitives handling {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Boolean} array, may be {@code null}
	/// @param valueForNull  the value to insert if {@code null} found
	/// @return a {@code boolean} array, {@code null} if null array input
	pub fn to_primitive(array: &[java::lang::Boolean], value_for_null: bool) -> &[bool] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_BOOLEAN_ARRAY;
		}
		/* final */ let result: [bool; array.length] = [false; array.length];
		for i in 0..array.length {
			/* final */ let b: Boolean = array[i];
			result[i] = if b == null { value_for_null } else { b.booleanValue() };
		}
		return result;
	}

	/// Converts an array of object Bytes to primitives.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Byte} array, may be {@code null}
	/// @return a {@code byte} array, {@code null} if null array input
	/// @throws NullPointerException if an array element is {@code null}
	pub fn to_primitive(array: &[java::lang::Byte]) -> &[i8] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_BYTE_ARRAY;
		}
		/* final */ let result: [i8; array.length] = [0; array.length];
		for i in 0..array.length {
			result[i] = array[i].byteValue();
		}
		return result;
	}

	/// Converts an array of object Bytes to primitives handling {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Byte} array, may be {@code null}
	/// @param valueForNull  the value to insert if {@code null} found
	/// @return a {@code byte} array, {@code null} if null array input
	pub fn to_primitive(array: &[java::lang::Byte], value_for_null: i8) -> &[i8] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_BYTE_ARRAY;
		}
		/* final */ let result: [i8; array.length] = [0; array.length];
		for i in 0..array.length {
			/* final */ let b: Byte = array[i];
			result[i] = if b == null { value_for_null } else { b.byteValue() };
		}
		return result;
	}

	/// Converts an array of object Characters to primitives.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Character} array, may be {@code null}
	/// @return a {@code char} array, {@code null} if null array input
	/// @throws NullPointerException if an array element is {@code null}
	pub fn to_primitive(array: &[java::lang::Character]) -> &[u16] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_CHAR_ARRAY;
		}
		/* final */ let result: [Option<char>; array.length] = [None; array.length];
		for i in 0..array.length {
			result[i] = array[i].charValue();
		}
		return result;
	}

	/// Converts an array of object Character to primitives handling {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Character} array, may be {@code null}
	/// @param valueForNull  the value to insert if {@code null} found
	/// @return a {@code char} array, {@code null} if null array input
	pub fn to_primitive(array: &[java::lang::Character], value_for_null: u16) -> &[u16] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_CHAR_ARRAY;
		}
		/* final */ let result: [Option<char>; array.length] = [None; array.length];
		for i in 0..array.length {
			/* final */ let b: Character = array[i];
			result[i] = if b == null { value_for_null } else { b.charValue() };
		}
		return result;
	}

	/// Converts an array of object Doubles to primitives.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Double} array, may be {@code null}
	/// @return a {@code double} array, {@code null} if null array input
	/// @throws NullPointerException if an array element is {@code null}
	pub fn to_primitive(array: &[java::lang::Double]) -> &[f64] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_DOUBLE_ARRAY;
		}
		/* final */ let result: [f64; array.length] = [0.0; array.length];
		for i in 0..array.length {
			result[i] = array[i].doubleValue();
		}
		return result;
	}

	/// Converts an array of object Doubles to primitives handling {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Double} array, may be {@code null}
	/// @param valueForNull  the value to insert if {@code null} found
	/// @return a {@code double} array, {@code null} if null array input
	pub fn to_primitive(array: &[java::lang::Double], value_for_null: f64) -> &[f64] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_DOUBLE_ARRAY;
		}
		/* final */ let result: [f64; array.length] = [0.0; array.length];
		for i in 0..array.length {
			/* final */ let b: Double = array[i];
			result[i] = if b == null { value_for_null } else { b.doubleValue() };
		}
		return result;
	}

	/// Converts an array of object Floats to primitives.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Float} array, may be {@code null}
	/// @return a {@code float} array, {@code null} if null array input
	/// @throws NullPointerException if an array element is {@code null}
	pub fn to_primitive(array: &[java::lang::Float]) -> &[f32] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_FLOAT_ARRAY;
		}
		/* final */ let result: [f32; array.length] = [0.0; array.length];
		for i in 0..array.length {
			result[i] = array[i].floatValue();
		}
		return result;
	}

	/// Converts an array of object Floats to primitives handling {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Float} array, may be {@code null}
	/// @param valueForNull  the value to insert if {@code null} found
	/// @return a {@code float} array, {@code null} if null array input
	pub fn to_primitive(array: &[java::lang::Float], value_for_null: f32) -> &[f32] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_FLOAT_ARRAY;
		}
		/* final */ let result: [f32; array.length] = [0.0; array.length];
		for i in 0..array.length {
			/* final */ let b: Float = array[i];
			result[i] = if b == null { value_for_null } else { b.floatValue() };
		}
		return result;
	}

	/// Converts an array of object Integers to primitives.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Integer} array, may be {@code null}
	/// @return an {@code int} array, {@code null} if null array input
	/// @throws NullPointerException if an array element is {@code null}
	pub fn to_primitive(array: &[java::lang::Integer]) -> &[i32] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_INT_ARRAY;
		}
		/* final */ let result: [i32; array.length] = [0; array.length];
		for i in 0..array.length {
			result[i] = array[i].intValue();
		}
		return result;
	}

	/// Converts an array of object Integer to primitives handling {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Integer} array, may be {@code null}
	/// @param valueForNull  the value to insert if {@code null} found
	/// @return an {@code int} array, {@code null} if null array input
	pub fn to_primitive(array: &[java::lang::Integer], value_for_null: i32) -> &[i32] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_INT_ARRAY;
		}
		/* final */ let result: [i32; array.length] = [0; array.length];
		for i in 0..array.length {
			/* final */ let b: Integer = array[i];
			result[i] = if b == null { value_for_null } else { b.intValue() };
		}
		return result;
	}

	/// Converts an array of object Longs to primitives.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Long} array, may be {@code null}
	/// @return a {@code long} array, {@code null} if null array input
	/// @throws NullPointerException if an array element is {@code null}
	pub fn to_primitive(array: &[java::lang::Long]) -> &[i64] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_LONG_ARRAY;
		}
		/* final */ let result: [i64; array.length] = [0; array.length];
		for i in 0..array.length {
			result[i] = array[i].longValue();
		}
		return result;
	}

	/// Converts an array of object Long to primitives handling {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Long} array, may be {@code null}
	/// @param valueForNull  the value to insert if {@code null} found
	/// @return a {@code long} array, {@code null} if null array input
	pub fn to_primitive(array: &[java::lang::Long], value_for_null: i64) -> &[i64] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_LONG_ARRAY;
		}
		/* final */ let result: [i64; array.length] = [0; array.length];
		for i in 0..array.length {
			/* final */ let b: Long = array[i];
			result[i] = if b == null { value_for_null } else { b.longValue() };
		}
		return result;
	}

	/// Create an array of primitive type from an array of wrapper types.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  an array of wrapper object
	/// @return an array of the corresponding primitive type, or the original array
	/// @since 3.5
	pub fn to_primitive(array: &java::lang::Object) -> java::lang::Object {
		if array == null {
			unimplemented!();
		}
		/* final */ let ct: Class = array.getClass().getComponentType();
		/* final */ let pt: Class = ClassUtils::wrapper_to_primitive(ct);
		if Boolean::TYPE.equals(pt) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::to_primitive(array as [Boolean; _]);
		}
		if Character::TYPE.equals(pt) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::to_primitive(array as [Character; _]);
		}
		if Byte::TYPE.equals(pt) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::to_primitive(array as [Byte; _]);
		}
		if Integer::TYPE.equals(pt) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::to_primitive(array as [Integer; _]);
		}
		if Long::TYPE.equals(pt) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::to_primitive(array as [Long; _]);
		}
		if Short::TYPE.equals(pt) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::to_primitive(array as [Short; _]);
		}
		if Double::TYPE.equals(pt) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::to_primitive(array as [Double; _]);
		}
		if Float::TYPE.equals(pt) {
			return crate::org::apache::commons::lang3::array_utils::ArrayUtils::to_primitive(array as [Float; _]);
		}
		return array;
	}

	/// Converts an array of object Shorts to primitives.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Short} array, may be {@code null}
	/// @return a {@code byte} array, {@code null} if null array input
	/// @throws NullPointerException if an array element is {@code null}
	pub fn to_primitive(array: &[java::lang::Short]) -> &[i16] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_SHORT_ARRAY;
		}
		/* final */ let result: [i16; array.length] = [0; array.length];
		for i in 0..array.length {
			result[i] = array[i].shortValue();
		}
		return result;
	}

	/// Converts an array of object Short to primitives handling {@code null}.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array  a {@link Short} array, may be {@code null}
	/// @param valueForNull  the value to insert if {@code null} found
	/// @return a {@code byte} array, {@code null} if null array input
	pub fn to_primitive(array: &[java::lang::Short], value_for_null: i16) -> &[i16] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_SHORT_ARRAY;
		}
		/* final */ let result: [i16; array.length] = [0; array.length];
		for i in 0..array.length {
			/* final */ let b: Short = array[i];
			result[i] = if b == null { value_for_null } else { b.shortValue() };
		}
		return result;
	}

	/// Outputs an array as a String, treating {@code null} as an empty array.
	/// <p>
	/// Multi-dimensional arrays are handled correctly, including
	/// multi-dimensional primitive arrays.
	/// </p>
	/// <p>
	/// The format is that of Java source code, for example {@code {a,b}}.
	/// </p>
	/// @param array  the array to get a toString for, may be {@code null}
	/// @return a String representation of the array, '{}' if null array input
	pub fn to_string(array: &java::lang::Object) -> java::lang::String {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::to_string(array, "{}");
	}

	/// Outputs an array as a String handling {@code null}s.
	/// <p>
	/// Multi-dimensional arrays are handled correctly, including
	/// multi-dimensional primitive arrays.
	/// </p>
	/// <p>
	/// The format is that of Java source code, for example {@code {a,b}}.
	/// </p>
	/// @param array  the array to get a toString for, may be {@code null}
	/// @param stringIfNull  the String to return if the array is {@code null}
	/// @return a String representation of the array
	pub fn to_string(array: &java::lang::Object, string_if_null: &java::lang::String) -> java::lang::String {
		if array == null {
			return string_if_null;
		}
		return ToStringBuilder::new(array, crate::org::apache::commons::lang3::builder::to_string_style::SIMPLE_STYLE).append(array).to_string();
	}

	/// Returns an array containing the string representation of each element in the argument array.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array the {@code Object[]} to be processed, may be {@code null}.
	/// @return {@code String[]} of the same size as the source with its element's string representation,
	/// {@code null} if null array input
	/// @since 3.6
	pub fn to_string_array(array: &[java::lang::Object]) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::to_string_array(array, "null");
	}

	/// Returns an array containing the string representation of each element in the argument
	/// array handling {@code null} elements.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array the Object[] to be processed, may be {@code null}.
	/// @param valueForNullElements the value to insert if {@code null} is found
	/// @return a {@link String} array, {@code null} if null array input
	/// @since 3.6
	pub fn to_string_array(array: &[java::lang::Object], value_for_null_elements: &java::lang::String) -> &[java::lang::String] {
		if null == array {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY;
		}
		return crate::org::apache::commons::lang3::array_utils::ArrayUtils::map(array, java::lang::class_of::<String>(), |e| Objects::toString(e, value_for_null_elements))?;
	}

	pub fn new() -> crate::org::apache::commons::lang3::array_utils::ArrayUtils {
		let mut self_ = ArrayUtils;
	// empty
		self_
	}
}

pub static EMPTY_BOOLEAN_ARRAY: &[bool] = ;

pub static EMPTY_BOOLEAN_OBJECT_ARRAY: &[java::lang::Boolean] = ;

pub static EMPTY_BYTE_ARRAY: &[i8] = ;

pub static EMPTY_BYTE_OBJECT_ARRAY: &[java::lang::Byte] = ;

pub static EMPTY_CHAR_ARRAY: &[u16] = ;

pub static EMPTY_CHARACTER_OBJECT_ARRAY: &[java::lang::Character] = ;

pub static EMPTY_CLASS_ARRAY: &[java::lang::Class] = ;

pub static EMPTY_DOUBLE_ARRAY: &[f64] = ;

pub static EMPTY_DOUBLE_OBJECT_ARRAY: &[java::lang::Double] = ;

pub static EMPTY_FIELD_ARRAY: &[java::lang::reflect::Field] = ;

pub static EMPTY_FLOAT_ARRAY: &[f32] = ;

pub static EMPTY_FLOAT_OBJECT_ARRAY: &[java::lang::Float] = ;

pub static EMPTY_INT_ARRAY: &[i32] = ;

pub static EMPTY_INTEGER_OBJECT_ARRAY: &[java::lang::Integer] = ;

pub static EMPTY_LONG_ARRAY: &[i64] = ;

pub static EMPTY_LONG_OBJECT_ARRAY: &[java::lang::Long] = ;

pub static EMPTY_METHOD_ARRAY: &[java::lang::reflect::Method] = ;

pub static EMPTY_OBJECT_ARRAY: &[java::lang::Object] = ;

pub static EMPTY_SHORT_ARRAY: &[i16] = ;

pub static EMPTY_SHORT_OBJECT_ARRAY: &[java::lang::Short] = ;

pub static EMPTY_STRING_ARRAY: &[java::lang::String] = ;

pub static EMPTY_THROWABLE_ARRAY: &[java::lang::Throwable] = ;

pub static EMPTY_TYPE_ARRAY: &[java::lang::reflect::Type] = ;

pub static SOFT_MAX_ARRAY_LENGTH: i32 = Integer::MAX_VALUE - 8;