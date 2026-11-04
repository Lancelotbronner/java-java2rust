use java::util::stream::IntStream;

/// Specializes {@link NumberRange} for {@link Integer}s.
/// <p>
/// This class is not designed to interoperate with other NumberRanges
/// </p>
/// @since 3.13.0
pub trait IntegerRange {
	/// Returns a sequential ordered {@code IntStream} from {@link #getMinimum()} (inclusive) to {@link #getMaximum()} (inclusive) by an incremental step of
	/// {@code 1}.
	/// @return a sequential {@code IntStream} for the range of {@code int} elements
	/// @since 3.18.0
	fn to_int_stream(&self) -> java::util::stream::IntStream;
}

pub struct IntegerRange;

impl crate::org::apache::commons::lang3::range::Range for IntegerRange {
	/// Checks whether the specified element occurs within this range.
	/// @param element  the element to check for, null returns false.
	/// @return true if the specified element occurs within this range.
	fn contains(&self, element: null)nullnull
	/// Checks whether this range contains all the elements of the specified range.
	/// <p>This method may fail if the ranges have two different comparators or element types.</p>
	/// @param otherRange  the range to check, null returns false.
	/// @return true if this range contains the specified range.
	/// @throws RuntimeException if ranges cannot be compared.
	fn contains_range(&self, other_range: null)nullnull
	/// Checks where the specified element occurs relative to this range.
	/// <p>The API is reminiscent of the Comparable interface returning {@code -1} if
	/// the element is before the range, {@code 0} if contained within the range and
	/// {@code 1} if the element is after the range.</p>
	/// @param element  the element to check for, not null.
	/// @return -1, 0 or +1 depending on the element's location relative to the range.
	/// @throws NullPointerException if {@code element} is {@code null}.
	fn element_compare_to(&self, element: null)nullnull
	/// Compares this range to another object to test if they are equal.
	/// <p>To be equal, the minimum and maximum values must be equal, which
	/// ignores any differences in the comparator.</p>
	/// @param obj the reference object with which to compare.
	/// @return true if this object is equal.
	fn equals(&self, obj: null)nullnull
	/// Fits the given value into this range by returning the given value or, if out of bounds, the range minimum if
	/// below, or the range maximum if above.
	/// <pre>{@code
	/// IntegerRange range = IntegerRange.of(16, 64);
	/// range.fit(-9) -->  16
	/// range.fit(0)  -->  16
	/// range.fit(15) -->  16
	/// range.fit(16) -->  16
	/// range.fit(17) -->  17
	/// ...
	/// range.fit(63) -->  63
	/// range.fit(64) -->  64
	/// range.fit(99) -->  64
	/// }</pre>
	/// @param element the element to test.
	/// @return the minimum, the element, or the maximum depending on the element's location relative to the range.
	/// @since 3.19.0
	fn fit(&self, element: i32) -> i32 { super.fit(element).intValue() }
	/// Gets the comparator being used to determine if objects are within the range.
	/// <p>Natural ordering uses an internal comparator implementation, thus this
	/// method never returns null. See {@link #isNaturalOrdering()}.</p>
	/// @return the comparator being used, not null.
	fn get_comparator(&self)nullnull
	/// Gets the maximum value in this range.
	/// @return the maximum value in this range, not null.
	fn get_maximum(&self)nullnull
	/// Gets the minimum value in this range.
	/// @return the minimum value in this range, not null.
	fn get_minimum(&self)nullnull
	/// Gets a suitable hash code for the range.
	/// @return a hash code value for this object.
	fn hash_code(&mut self)nullnull
	/// Calculate the intersection of {@code this} and an overlapping Range.
	/// @param other overlapping Range.
	/// @return range representing the intersection of {@code this} and {@code other} ({@code this} if equal).
	/// @throws IllegalArgumentException if {@code other} does not overlap {@code this}.
	/// @since 3.0.1
	fn intersection_with(&self, other: null)nullnull
	/// Checks whether this range is after the specified element.
	/// @param element  the element to check for, null returns false.
	/// @return true if this range is entirely after the specified element.
	fn is_after(&self, element: null)nullnull
	/// Checks whether this range is completely after the specified range.
	/// <p>This method may fail if the ranges have two different comparators or element types.</p>
	/// @param otherRange  the range to check, null returns false.
	/// @return true if this range is completely after the specified range.
	/// @throws RuntimeException if ranges cannot be compared.
	fn is_after_range(&self, other_range: null)nullnull
	/// Checks whether this range is before the specified element.
	/// @param element  the element to check for, null returns false.
	/// @return true if this range is entirely before the specified element.
	fn is_before(&self, element: null)nullnull
	/// Checks whether this range is completely before the specified range.
	/// <p>This method may fail if the ranges have two different comparators or element types.</p>
	/// @param otherRange  the range to check, null returns false.
	/// @return true if this range is completely before the specified range.
	/// @throws RuntimeException if ranges cannot be compared.
	fn is_before_range(&self, other_range: null)nullnull
	/// Checks whether this range ends with the specified element.
	/// @param element  the element to check for, null returns false.
	/// @return true if the specified element occurs within this range.
	fn is_ended_by(&self, element: null)nullnull
	/// Tests whether or not the Range is using the natural ordering of the elements.
	/// <p>Natural ordering uses an internal comparator implementation, thus this
	/// method is the only way to check if a null comparator was specified.</p>
	/// @return true if using natural ordering.
	fn is_natural_ordering(&self)nullnull
	/// Tests whether this range is overlapped by the specified range.
	/// <p>Two ranges overlap if there is at least one element in common.</p>
	/// <p>This method may fail if the ranges have two different comparators or element types.</p>
	/// @param otherRange  the range to test, null returns false.
	/// @return true if the specified range overlaps with this
	/// range; otherwise, {@code false}.
	/// @throws RuntimeException if ranges cannot be compared.
	fn is_overlapped_by(&self, other_range: null)nullnull
	/// Tests whether this range starts with the specified element.
	/// @param element  the element to check for, null returns false.
	/// @return true if the specified element occurs within this range.
	fn is_started_by(&self, element: null)nullnull
	/// Gets the range as a {@link String}.
	/// <p>The format of the String is '[<em>min</em>..<em>max</em>]'.</p>
	/// @return the {@link String} representation of this range.
	fn to_string(&mut self)nullnull
	/// Gets the range as a {@link String}.
	/// <p>The format of the String is '[<em>min</em>..<em>max</em>]'.</p>
	/// @return the {@link String} representation of this range.
	fn to_string(&mut self)nullnull
}

impl crate::org::apache::commons::lang3::integer_range::IntegerRange for IntegerRange {
	/// Returns a sequential ordered {@code IntStream} from {@link #getMinimum()} (inclusive) to {@link #getMaximum()} (inclusive) by an incremental step of
	/// {@code 1}.
	/// @return a sequential {@code IntStream} for the range of {@code int} elements
	/// @since 3.18.0
	fn to_int_stream(&self) -> java::util::stream::IntStream { IntStream::rangeClosed(&self.get_minimum(), &self.get_maximum()) }
}

impl IntegerRange {
	const serialVersionUID: i64 = 1;

	/// Creates a closed range with the specified minimum and maximum values (both inclusive).
	/// <p>
	/// The range uses the natural ordering of the elements to determine where values lie in the range.
	/// </p>
	/// <p>
	/// The arguments may be passed in the order (min,max) or (max,min). The getMinimum and getMaximum methods will return the correct values.
	/// </p>
	/// @param fromInclusive the first value that defines the edge of the range, inclusive.
	/// @param toInclusive the second value that defines the edge of the range, inclusive.
	/// @return the range object, not null.
	pub fn of(from_inclusive: i32, to_inclusive: i32) -> crate::org::apache::commons::lang3::integer_range::IntegerRange {
		return crate::org::apache::commons::lang3::integer_range::IntegerRange::of(&Integer::valueOf(from_inclusive), &Integer::valueOf(to_inclusive));
	}

	/// Creates a closed range with the specified minimum and maximum values (both inclusive).
	/// <p>
	/// The range uses the natural ordering of the elements to determine where values lie in the range.
	/// </p>
	/// <p>
	/// The arguments may be passed in the order (min,max) or (max,min). The getMinimum and getMaximum methods will return the correct values.
	/// </p>
	/// @param fromInclusive the first value that defines the edge of the range, inclusive.
	/// @param toInclusive the second value that defines the edge of the range, inclusive.
	/// @return the range object, not null.
	/// @throws IllegalArgumentException if either element is null.
	pub fn of(from_inclusive: &java::lang::Integer, to_inclusive: &java::lang::Integer) -> crate::org::apache::commons::lang3::integer_range::IntegerRange {
		return IntegerRange::new(from_inclusive, to_inclusive);
	}

	fn new(number1: &java::lang::Integer, number2: &java::lang::Integer) -> crate::org::apache::commons::lang3::integer_range::IntegerRange {
		super(number1, number2, null);
	}
}

impl java::io::Serializable for IntegerRange {}