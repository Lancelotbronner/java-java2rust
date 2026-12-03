use java::io::Serializable;
use java::util::Comparator;
use java::util::Objects;

/// An immutable range of objects from a minimum to maximum point inclusive.
/// <p>The objects need to either be implementations of {@link Comparable}
/// or you need to supply a {@link Comparator}.</p>
/// <p>#ThreadSafe# if the objects and comparator are thread-safe.</p>
/// @param <T> The type of range values.
/// @since 3.0
pub struct Range<T> {
	comparator: java::util::Comparator,
	hash_code: i32,
	maximum: T,
	minimum: T,
	to_string: java::lang::String,
}

impl<T> Range {
	const serialVersionUID: i64 = 1;

	/// Creates a range with the specified minimum and maximum values (both inclusive).
	/// <p>The range uses the natural ordering of the elements to determine where
	/// values lie in the range.</p>
	/// <p>The arguments may be passed in the order (min,max) or (max,min).
	/// The getMinimum and getMaximum methods will return the correct values.</p>
	/// @param <T> the type of the elements in this range.
	/// @param fromInclusive  the first value that defines the edge of the range, inclusive.
	/// @param toInclusive  the second value that defines the edge of the range, inclusive.
	/// @return the range object, not null.
	/// @throws NullPointerException when fromInclusive is null.
	/// @throws NullPointerException when toInclusive is null.
	/// @throws ClassCastException if the elements are not {@link Comparable}.
	/// @deprecated Use {@link #of(Comparable, Comparable)}.
	pub fn between<T: java::lang::Comparable>(from_inclusive: T, to_inclusive: T) -> crate::org::apache::commons::lang3::range::Range {
		return crate::org::apache::commons::lang3::range::Range::of(from_inclusive, to_inclusive, null);
	}

	/// Creates a range with the specified minimum and maximum values (both inclusive).
	/// <p>The range uses the specified {@link Comparator} to determine where
	/// values lie in the range.</p>
	/// <p>The arguments may be passed in the order (min,max) or (max,min).
	/// The getMinimum and getMaximum methods will return the correct values.</p>
	/// @param <T> the type of the elements in this range.
	/// @param fromInclusive  the first value that defines the edge of the range, inclusive.
	/// @param toInclusive  the second value that defines the edge of the range, inclusive.
	/// @param comparator  the comparator to be used, null for natural ordering.
	/// @return the range object, not null.
	/// @throws NullPointerException when fromInclusive is null.
	/// @throws NullPointerException when toInclusive is null.
	/// @throws ClassCastException if using natural ordering and the elements are not {@link Comparable}.
	/// @deprecated Use {@link #of(Object, Object, Comparator)}.
	pub fn between<T>(from_inclusive: T, to_inclusive: T, comparator: &java::util::Comparator) -> crate::org::apache::commons::lang3::range::Range {
		return Range::new(from_inclusive, to_inclusive, comparator);
	}

	/// Creates a range using the specified element as both the minimum
	/// and maximum in this range.
	/// <p>The range uses the natural ordering of the elements to determine where
	/// values lie in the range.</p>
	/// @param <T> the type of the elements in this range.
	/// @param element  the value to use for this range, not null.
	/// @return the range object, not null.
	/// @throws NullPointerException if the element is null.
	/// @throws ClassCastException if the element is not {@link Comparable}.
	pub fn is<T: java::lang::Comparable>(element: T) -> crate::org::apache::commons::lang3::range::Range {
		return crate::org::apache::commons::lang3::range::Range::of(element, element, null);
	}

	/// Creates a range using the specified element as both the minimum
	/// and maximum in this range.
	/// <p>The range uses the specified {@link Comparator} to determine where
	/// values lie in the range.</p>
	/// @param <T> the type of the elements in this range.
	/// @param element  the value to use for this range, must not be {@code null}.
	/// @param comparator  the comparator to be used, null for natural ordering.
	/// @return the range object, not null.
	/// @throws NullPointerException if the element is null.
	/// @throws ClassCastException if using natural ordering and the elements are not {@link Comparable}.
	pub fn is<T>(element: T, comparator: &java::util::Comparator) -> crate::org::apache::commons::lang3::range::Range {
		return crate::org::apache::commons::lang3::range::Range::of(element, element, comparator);
	}

	/// Creates a range with the specified minimum and maximum values (both inclusive).
	/// <p>The range uses the natural ordering of the elements to determine where
	/// values lie in the range.</p>
	/// <p>The arguments may be passed in the order (min,max) or (max,min).
	/// The getMinimum and getMaximum methods will return the correct values.</p>
	/// @param <T> the type of the elements in this range.
	/// @param fromInclusive  the first value that defines the edge of the range, inclusive.
	/// @param toInclusive  the second value that defines the edge of the range, inclusive.
	/// @return the range object, not null.
	/// @throws NullPointerException if either element is null.
	/// @throws ClassCastException if the elements are not {@link Comparable}.
	/// @since 3.13.0
	pub fn of<T: java::lang::Comparable>(from_inclusive: T, to_inclusive: T) -> crate::org::apache::commons::lang3::range::Range {
		return crate::org::apache::commons::lang3::range::Range::of(from_inclusive, to_inclusive, null);
	}

	/// Creates a range with the specified minimum and maximum values (both inclusive).
	/// <p>The range uses the specified {@link Comparator} to determine where
	/// values lie in the range.</p>
	/// <p>The arguments may be passed in the order (min,max) or (max,min).
	/// The getMinimum and getMaximum methods will return the correct values.</p>
	/// @param <T> the type of the elements in this range.
	/// @param fromInclusive  the first value that defines the edge of the range, inclusive.
	/// @param toInclusive  the second value that defines the edge of the range, inclusive.
	/// @param comparator  the comparator to be used, null for natural ordering.
	/// @return the range object, not null.
	/// @throws NullPointerException when fromInclusive is null.
	/// @throws NullPointerException when toInclusive is null.
	/// @throws ClassCastException if using natural ordering and the elements are not {@link Comparable}.
	/// @since 3.13.0
	pub fn of<T>(from_inclusive: T, to_inclusive: T, comparator: &java::util::Comparator) -> crate::org::apache::commons::lang3::range::Range {
		return Range::new(from_inclusive, to_inclusive, comparator);
	}

	fn new(element1: T, element2: T, comp: &java::util::Comparator) -> crate::org::apache::commons::lang3::range::Range {
		let mut self_ = Range {
			comparator: null,
			hash_code: 0,
			maximum: null,
			minimum: null,
			to_string: null,
		};

		Objects::requireNonNull(element1, "element1");
		Objects::requireNonNull(element2, "element2");
		if comp == null {
			self_.comparator = crate::org::apache::commons::lang3::range::ComparableComparator::Instance;
		} else {
			self_.comparator = comp;
		}
		if self_.comparator.compare(element1, element2) < 1 {
			self_.minimum = element1;
			self_.maximum = element2;
		} else {
			self_.minimum = element2;
			self_.maximum = element1;
		}
		self_
	}

	/// Checks whether the specified element occurs within this range.
	/// @param element  the element to check for, null returns false.
	/// @return true if the specified element occurs within this range.
	pub fn contains(&self, element: T) -> bool {
		if element == null {
			return false;
		}
		return self.comparator.compare(element, self.minimum) > -1 && self.comparator.compare(element, self.maximum) < 1;
	}

	/// Checks whether this range contains all the elements of the specified range.
	/// <p>This method may fail if the ranges have two different comparators or element types.</p>
	/// @param otherRange  the range to check, null returns false.
	/// @return true if this range contains the specified range.
	/// @throws RuntimeException if ranges cannot be compared.
	pub fn contains_range(&self, other_range: &crate::org::apache::commons::lang3::range::Range) -> bool {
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
	pub fn element_compare_to(&self, element: T) -> i32 {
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
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if obj == self {
			return true;
		}
		if obj == null || obj.getClass() != self.getClass() {
			return false;
		}
		/* final */ let range: Range<T> = obj as Range<T>;
		return self.minimum.equals(range.minimum) && self.maximum.equals(range.maximum);
	}

	/// Fits the given element into this range by returning the given element or, if out of bounds, the range minimum if
	/// below, or the range maximum if above.
	/// <pre>{@code
	/// Range<Integer> range = Range.between(16, 64);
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
	/// @param element the element to check for, not null.
	/// @return the minimum, the element, or the maximum depending on the element's location relative to the range.
	/// @throws NullPointerException if {@code element} is {@code null}.
	/// @since 3.10
	pub fn fit(&self, element: T) -> T {
		// Comparable API says throw NPE on null
		Objects::requireNonNull(element, "element");
		if self.is_after(element) {
			return self.minimum;
		}
		if self.is_before(element) {
			return self.maximum;
		}
		return element;
	}

	/// Gets the comparator being used to determine if objects are within the range.
	/// <p>Natural ordering uses an internal comparator implementation, thus this
	/// method never returns null. See {@link #isNaturalOrdering()}.</p>
	/// @return the comparator being used, not null.
	pub fn get_comparator(&self) -> java::util::Comparator {
		return self.comparator;
	}

	/// Gets the maximum value in this range.
	/// @return the maximum value in this range, not null.
	pub fn get_maximum(&self) -> T {
		return self.maximum;
	}

	/// Gets the minimum value in this range.
	/// @return the minimum value in this range, not null.
	pub fn get_minimum(&self) -> T {
		return self.minimum;
	}

	/// Gets a suitable hash code for the range.
	/// @return a hash code value for this object.
	pub fn hash_code(&mut self) -> i32 {
		let mut result: i32 = self.hash_code;
		if self.hash_code == 0 {
			result = 17;
			result = 37 * result + self.getClass().hashCode();
			result = 37 * result + self.minimum.hashCode();
			result = 37 * result + self.maximum.hashCode();
			self.hash_code = result;
		}
		return result;
	}

	/// Calculate the intersection of {@code this} and an overlapping Range.
	/// @param other overlapping Range.
	/// @return range representing the intersection of {@code this} and {@code other} ({@code this} if equal).
	/// @throws IllegalArgumentException if {@code other} does not overlap {@code this}.
	/// @since 3.0.1
	pub fn intersection_with(&self, other: &crate::org::apache::commons::lang3::range::Range) -> crate::org::apache::commons::lang3::range::Range {
		if !self.is_overlapped_by(other) {
			return Err(IllegalArgumentException::new(&String::format("Cannot calculate intersection with non-overlapping range %s", other)));
		}
		if self.equals(other) {
			return self;
		}
		/* final */ let min: T = if self.get_comparator().compare(self.minimum, other.minimum) < 0 { other.minimum } else { self.minimum };
		/* final */ let max: T = if self.get_comparator().compare(self.maximum, other.maximum) < 0 { self.maximum } else { other.maximum };
		return crate::org::apache::commons::lang3::range::Range::of(min, max, &self.get_comparator());
	}

	/// Checks whether this range is after the specified element.
	/// @param element  the element to check for, null returns false.
	/// @return true if this range is entirely after the specified element.
	pub fn is_after(&self, element: T) -> bool {
		if element == null {
			return false;
		}
		return self.comparator.compare(element, self.minimum) < 0;
	}

	/// Checks whether this range is completely after the specified range.
	/// <p>This method may fail if the ranges have two different comparators or element types.</p>
	/// @param otherRange  the range to check, null returns false.
	/// @return true if this range is completely after the specified range.
	/// @throws RuntimeException if ranges cannot be compared.
	pub fn is_after_range(&self, other_range: &crate::org::apache::commons::lang3::range::Range) -> bool {
		if other_range == null {
			return false;
		}
		return self.is_after(other_range.maximum);
	}

	/// Checks whether this range is before the specified element.
	/// @param element  the element to check for, null returns false.
	/// @return true if this range is entirely before the specified element.
	pub fn is_before(&self, element: T) -> bool {
		if element == null {
			return false;
		}
		return self.comparator.compare(element, self.maximum) > 0;
	}

	/// Checks whether this range is completely before the specified range.
	/// <p>This method may fail if the ranges have two different comparators or element types.</p>
	/// @param otherRange  the range to check, null returns false.
	/// @return true if this range is completely before the specified range.
	/// @throws RuntimeException if ranges cannot be compared.
	pub fn is_before_range(&self, other_range: &crate::org::apache::commons::lang3::range::Range) -> bool {
		if other_range == null {
			return false;
		}
		return self.is_before(other_range.minimum);
	}

	/// Checks whether this range ends with the specified element.
	/// @param element  the element to check for, null returns false.
	/// @return true if the specified element occurs within this range.
	pub fn is_ended_by(&self, element: T) -> bool {
		if element == null {
			return false;
		}
		return self.comparator.compare(element, self.maximum) == 0;
	}

	/// Tests whether or not the Range is using the natural ordering of the elements.
	/// <p>Natural ordering uses an internal comparator implementation, thus this
	/// method is the only way to check if a null comparator was specified.</p>
	/// @return true if using natural ordering.
	pub fn is_natural_ordering(&self) -> bool {
		return self.comparator == crate::org::apache::commons::lang3::range::ComparableComparator::Instance;
	}

	/// Tests whether this range is overlapped by the specified range.
	/// <p>Two ranges overlap if there is at least one element in common.</p>
	/// <p>This method may fail if the ranges have two different comparators or element types.</p>
	/// @param otherRange  the range to test, null returns false.
	/// @return true if the specified range overlaps with this
	/// range; otherwise, {@code false}.
	/// @throws RuntimeException if ranges cannot be compared.
	pub fn is_overlapped_by(&self, other_range: &crate::org::apache::commons::lang3::range::Range) -> bool {
		if other_range == null {
			return false;
		}
		return other_range.contains(self.minimum) || other_range.contains(self.maximum) || self.contains(other_range.minimum);
	}

	/// Tests whether this range starts with the specified element.
	/// @param element  the element to check for, null returns false.
	/// @return true if the specified element occurs within this range.
	pub fn is_started_by(&self, element: T) -> bool {
		if element == null {
			return false;
		}
		return self.comparator.compare(element, self.minimum) == 0;
	}

	/// Gets the range as a {@link String}.
	/// <p>The format of the String is '[<em>min</em>..<em>max</em>]'.</p>
	/// @return the {@link String} representation of this range.
	pub fn to_string(&mut self) -> java::lang::String {
		if self.to_string == null {
			self.to_string = "[" + self.minimum + ".." + self.maximum + "]";
		}
		return self.to_string;
	}

	/// Formats the receiver using the given format.
	/// <p>This uses {@link java.util.Formattable} to perform the formatting. Three variables may
	/// be used to embed the minimum, maximum and comparator.
	/// Use {@code %1$s} for the minimum element, {@code %2$s} for the maximum element
	/// and {@code %3$s} for the comparator.
	/// The default format used by {@code toString()} is {@code [%1$s..%2$s]}.</p>
	/// @param format  the format string, optionally containing {@code %1$s}, {@code %2$s} and  {@code %3$s}, not null.
	/// @return the formatted string, not null.
	pub fn to_string(&self, format: &java::lang::String) -> java::lang::String {
		return String::format(format, self.minimum, self.maximum, self.comparator);
	}
}

impl<T> java::io::Serializable for Range<T> {}

enum ComparableComparator {
	Instance
}

impl ComparableComparator {
	/// Comparable based compare implementation.
	/// @param obj1 left-hand side side of comparison.
	/// @param obj2 right-hand side side of comparison.
	/// @return negative, 0, positive comparison value.
	pub fn compare(&self, obj1: &java::lang::Object, obj2: &java::lang::Object) -> i32 {
		return (obj1 as Comparable).compareTo(obj2);
	}
}