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

pub struct IntegerRange {
	base: crate::org::apache::commons::lang3::number_range::NumberRange,
}

impl crate::org::apache::commons::lang3::range::Range for IntegerRange {
	/// Checks whether the specified element occurs within this range.
	/// @param element  the element to check for, null returns false.
	/// @return true if the specified element occurs within this range.
	fn contains(&self, element: T) -> bool {
		if element == null {
			return false;
		}
		return self.base.base.comparator.compare(element, self.base.base.minimum) > -1 && self.base.base.comparator.compare(element, self.base.base.maximum) < 1;
	}
	/// Checks whether this range contains all the elements of the specified range.
	/// <p>This method may fail if the ranges have two different comparators or element types.</p>
	/// @param otherRange  the range to check, null returns false.
	/// @return true if this range contains the specified range.
	/// @throws RuntimeException if ranges cannot be compared.
	fn contains_range(&self, other_range: &crate::org::apache::commons::lang3::range::Range) -> bool {
		if other_range == null {
			return false;
		}
		return self.contains(other_range.minimum) && self.contains(other_range.maximum);
	}
	/// Checks where the specified element occurs relative to this range.
	/// <p>The API is reminiscent of the Comparable interface returning {@code -1} if
	/// the element is before the range, {@code 0} if contained within the range and
	/// {@code 1} if the element is after the range.</p>
	/// @param element  the element to check for, not null.
	/// @return -1, 0 or +1 depending on the element's location relative to the range.
	/// @throws NullPointerException if {@code element} is {@code null}.
	fn element_compare_to(&self, element: T) -> i32 {
		// Comparable API says throw NPE on null
		Objects::requireNonNull(element, "element");
		if self.is_after(element) {
			return -1;
		}
		if self.is_before(element) {
			return 1;
		}
		return 0;
	}
	/// Compares this range to another object to test if they are equal.
	/// <p>To be equal, the minimum and maximum values must be equal, which
	/// ignores any differences in the comparator.</p>
	/// @param obj the reference object with which to compare.
	/// @return true if this object is equal.
	fn equals(&self, obj: &java::lang::Object) -> bool {
		if obj == self {
			return true;
		}
		if obj == null || obj.getClass() != self.getClass() {
			return false;
		}
		/* final */ let range: Range<T> = obj as Range<T>;
		return self.base.base.minimum.equals(range.minimum) && self.base.base.maximum.equals(range.maximum);
	}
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
	fn fit(&self, element: i32) -> i32 { self.base.fit(element).intValue() }
	/// Gets the comparator being used to determine if objects are within the range.
	/// <p>Natural ordering uses an internal comparator implementation, thus this
	/// method never returns null. See {@link #isNaturalOrdering()}.</p>
	/// @return the comparator being used, not null.
	fn get_comparator(&self) -> java::util::Comparator { self.base.base.comparator }
	/// Gets the maximum value in this range.
	/// @return the maximum value in this range, not null.
	fn get_maximum(&self) -> T { self.base.base.maximum }
	/// Gets the minimum value in this range.
	/// @return the minimum value in this range, not null.
	fn get_minimum(&self) -> T { self.base.base.minimum }
	/// Gets a suitable hash code for the range.
	/// @return a hash code value for this object.
	fn hash_code(&mut self) -> i32 {
		let mut result: i32 = self.base.base.hash_code;
		if self.base.base.hash_code == 0 {
			result = 17;
			result = 37 * result + self.getClass().hashCode();
			result = 37 * result + self.base.base.minimum.hashCode();
			result = 37 * result + self.base.base.maximum.hashCode();
			self.base.base.hash_code = result;
		}
		return result;
	}
	/// Calculate the intersection of {@code this} and an overlapping Range.
	/// @param other overlapping Range.
	/// @return range representing the intersection of {@code this} and {@code other} ({@code this} if equal).
	/// @throws IllegalArgumentException if {@code other} does not overlap {@code this}.
	/// @since 3.0.1
	fn intersection_with(&self, other: &crate::org::apache::commons::lang3::range::Range) -> crate::org::apache::commons::lang3::range::Range {
		if !self.is_overlapped_by(other) {
			return Err(IllegalArgumentException::new(&String::format("Cannot calculate intersection with non-overlapping range %s", other)));
		}
		if self.equals(other) {
			return self;
		}
		/* final */ let min: T = if self.get_comparator().compare(self.base.base.minimum, other.minimum) < 0 { other.minimum } else { self.base.base.minimum };
		/* final */ let max: T = if self.get_comparator().compare(self.base.base.maximum, other.maximum) < 0 { self.base.base.maximum } else { other.maximum };
		return crate::org::apache::commons::lang3::range::Range::of(min, max, &self.get_comparator());
	}
	/// Checks whether this range is after the specified element.
	/// @param element  the element to check for, null returns false.
	/// @return true if this range is entirely after the specified element.
	fn is_after(&self, element: T) -> bool {
		if element == null {
			return false;
		}
		return self.base.base.comparator.compare(element, self.base.base.minimum) < 0;
	}
	/// Checks whether this range is completely after the specified range.
	/// <p>This method may fail if the ranges have two different comparators or element types.</p>
	/// @param otherRange  the range to check, null returns false.
	/// @return true if this range is completely after the specified range.
	/// @throws RuntimeException if ranges cannot be compared.
	fn is_after_range(&self, other_range: &crate::org::apache::commons::lang3::range::Range) -> bool {
		if other_range == null {
			return false;
		}
		return self.is_after(other_range.maximum);
	}
	/// Checks whether this range is before the specified element.
	/// @param element  the element to check for, null returns false.
	/// @return true if this range is entirely before the specified element.
	fn is_before(&self, element: T) -> bool {
		if element == null {
			return false;
		}
		return self.base.base.comparator.compare(element, self.base.base.maximum) > 0;
	}
	/// Checks whether this range is completely before the specified range.
	/// <p>This method may fail if the ranges have two different comparators or element types.</p>
	/// @param otherRange  the range to check, null returns false.
	/// @return true if this range is completely before the specified range.
	/// @throws RuntimeException if ranges cannot be compared.
	fn is_before_range(&self, other_range: &crate::org::apache::commons::lang3::range::Range) -> bool {
		if other_range == null {
			return false;
		}
		return self.is_before(other_range.minimum);
	}
	/// Checks whether this range ends with the specified element.
	/// @param element  the element to check for, null returns false.
	/// @return true if the specified element occurs within this range.
	fn is_ended_by(&self, element: T) -> bool {
		if element == null {
			return false;
		}
		return self.base.base.comparator.compare(element, self.base.base.maximum) == 0;
	}
	/// Tests whether or not the Range is using the natural ordering of the elements.
	/// <p>Natural ordering uses an internal comparator implementation, thus this
	/// method is the only way to check if a null comparator was specified.</p>
	/// @return true if using natural ordering.
	fn is_natural_ordering(&self) -> bool { self.base.base.comparator == crate::org::apache::commons::lang3::range::ComparableComparator::Instance }
	/// Tests whether this range is overlapped by the specified range.
	/// <p>Two ranges overlap if there is at least one element in common.</p>
	/// <p>This method may fail if the ranges have two different comparators or element types.</p>
	/// @param otherRange  the range to test, null returns false.
	/// @return true if the specified range overlaps with this
	/// range; otherwise, {@code false}.
	/// @throws RuntimeException if ranges cannot be compared.
	fn is_overlapped_by(&self, other_range: &crate::org::apache::commons::lang3::range::Range) -> bool {
		if other_range == null {
			return false;
		}
		return other_range.contains(self.base.base.minimum) || other_range.contains(self.base.base.maximum) || self.contains(other_range.minimum);
	}
	/// Tests whether this range starts with the specified element.
	/// @param element  the element to check for, null returns false.
	/// @return true if the specified element occurs within this range.
	fn is_started_by(&self, element: T) -> bool {
		if element == null {
			return false;
		}
		return self.base.base.comparator.compare(element, self.base.base.minimum) == 0;
	}
	/// Gets the range as a {@link String}.
	/// <p>The format of the String is '[<em>min</em>..<em>max</em>]'.</p>
	/// @return the {@link String} representation of this range.
	fn to_string(&mut self) -> java::lang::String {
		if self.base.base.to_string == null {
			self.base.base.to_string = "[" + self.base.base.minimum + ".." + self.base.base.maximum + "]";
		}
		return self.base.base.to_string;
	}
	/// Gets the range as a {@link String}.
	/// <p>The format of the String is '[<em>min</em>..<em>max</em>]'.</p>
	/// @return the {@link String} representation of this range.
	fn to_string(&mut self) -> java::lang::String {
		if self.base.base.to_string == null {
			self.base.base.to_string = "[" + self.base.base.minimum + ".." + self.base.base.maximum + "]";
		}
		return self.base.base.to_string;
	}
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
		let mut self_ = IntegerRange {
			base: NumberRange::new(number1, number2, null),
		};
		self_
	}
}

impl java::io::Serializable for IntegerRange {}