use java::util::function::Predicate;
use crate::org::apache::commons::lang3::ObjectUtils;

/// Helper translating {@link Comparable#compareTo} results to booleans.
/// <p>Example: {@code boolean x = ComparableUtils.is(myComparable).lessThanOrEqualTo(otherComparable)}</p>
/// <p>#ThreadSafe#</p>
/// @since 3.10
pub struct ComparableUtils;

impl ComparableUtils {
	/// Creates a predicate to test if {@code [b <= a <= c]} or {@code [b >= a >= c]} where the {@code a} is the tested object.
	/// @param b the object to compare to the tested object
	/// @param c the object to compare to the tested object
	/// @param <A> type of the test object
	/// @return a predicate for true if the tested object is between b and c
	pub fn between<A: /* Java */ java::lang::Comparable /**/>(b: A, c: A) -> /* Java */ java::util::function::Predicate /**/ {
		return |a| org::apache::commons::lang3::compare::comparable_utils::ComparableUtils::is(a).between(b, c);
	}

	/// Creates a predicate to test if {@code (b < a < c)} or {@code (b > a > c)} where the {@code a} is the tested object.
	/// @param b the object to compare to the tested object
	/// @param c the object to compare to the tested object
	/// @param <A> type of the test object
	/// @return a predicate for true if the tested object is between b and c and not equal to those
	pub fn between_exclusive<A: /* Java */ java::lang::Comparable /**/>(b: A, c: A) -> /* Java */ java::util::function::Predicate /**/ {
		return |a| org::apache::commons::lang3::compare::comparable_utils::ComparableUtils::is(a).between_exclusive(b, c);
	}

	/// Creates a predicate to test if the tested object is greater than or equal to {@code b}
	/// @param b the object to compare to the tested object
	/// @param <A> type of the test object
	/// @return a predicate for true if the value returned by {@link Comparable#compareTo}
	/// is greater than or equal to {@code 0}
	pub fn ge<A: /* Java */ java::lang::Comparable /**/>(b: A) -> /* Java */ java::util::function::Predicate /**/ {
		return |a| org::apache::commons::lang3::compare::comparable_utils::ComparableUtils::is(a).greater_than_or_equal_to(b);
	}

	/// Creates a predicate to test if the tested object is greater than {@code b}
	/// @param b the object to compare to the tested object
	/// @param <A> type of the test object
	/// @return a predicate for true if the value returned by {@link Comparable#compareTo} is greater than {@code 0}
	pub fn gt<A: /* Java */ java::lang::Comparable /**/>(b: A) -> /* Java */ java::util::function::Predicate /**/ {
		return |a| org::apache::commons::lang3::compare::comparable_utils::ComparableUtils::is(a).greater_than(b);
	}

	/// Creates a new {@link ComparableCheckBuilder}.
	/// @param a base object in the further comparison
	/// @param <A> type of the base object
	/// @return a builder object with further methods
	pub fn is<A: /* Java */ java::lang::Comparable /**/>(a: A) -> org::apache::commons::lang3::compare::comparable_utils::ComparableCheckBuilder {
		return ComparableCheckBuilder::new(a);
	}

	/// Creates a predicate to test if the tested object is less than or equal to {@code b}
	/// @param b the object to compare to the tested object
	/// @param <A> type of the test object
	/// @return a predicate for true if the value returned by {@link Comparable#compareTo}
	/// is less than or equal to {@code 0}
	pub fn le<A: /* Java */ java::lang::Comparable /**/>(b: A) -> /* Java */ java::util::function::Predicate /**/ {
		return |a| org::apache::commons::lang3::compare::comparable_utils::ComparableUtils::is(a).less_than_or_equal_to(b);
	}

	/// Creates a predicate to test if the tested object is less than {@code b}
	/// @param b the object to compare to the tested object
	/// @param <A> type of the test object
	/// @return a predicate for true if the value returned by {@link Comparable#compareTo} is less than {@code 0}
	pub fn lt<A: /* Java */ java::lang::Comparable /**/>(b: A) -> /* Java */ java::util::function::Predicate /**/ {
		return |a| org::apache::commons::lang3::compare::comparable_utils::ComparableUtils::is(a).less_than(b);
	}

	/// Returns the greater of two {@link Comparable} values, ignoring null.
	/// <p>
	/// For three or more values, use {@link ObjectUtils#max(Comparable...)}.
	/// </p>
	/// @param <A> Type of what we are comparing.
	/// @param comparable1 the first comparable, may be null.
	/// @param comparable2 the second comparable, may be null.
	/// @return the largest of {@code comparable1} and {@code comparable2}.
	/// @see ObjectUtils#max(Comparable...)
	/// @since 3.13.0
	pub fn max<A: /* Java */ java::lang::Comparable /**/>(comparable1: A, comparable2: A) -> A {
		return if ObjectUtils::compare(comparable1, comparable2, false) > 0 { comparable1 } else { comparable2 };
	}

	/// Returns the lesser of two {@link Comparable} values, ignoring null.
	/// <p>
	/// For three or more values, use {@link ObjectUtils#min(Comparable...)}.
	/// </p>
	/// @param <A> Type of what we are comparing.
	/// @param comparable1 the first comparable, may be null.
	/// @param comparable2 the second comparable, may be null.
	/// @return the smallest of {@code comparable1} and {@code comparable2}.
	/// @see ObjectUtils#min(Comparable...)
	/// @since 3.13.0
	pub fn min<A: /* Java */ java::lang::Comparable /**/>(comparable1: A, comparable2: A) -> A {
		return if ObjectUtils::compare(comparable1, comparable2, true) < 0 { comparable1 } else { comparable2 };
	}

	fn new() -> org::apache::commons::lang3::compare::comparable_utils::ComparableUtils {// empty
	}
}

/// Compares objects of a given generic type {@code A}.
/// @param <A> the type of objects that this object may be compared against.
pub struct ComparableCheckBuilder<A: /* Java */ java::lang::Comparable /**/> {
	a: A,
}

impl<A: /* Java */ java::lang::Comparable /**/> ComparableCheckBuilder {
	fn new(a: A) -> org::apache::commons::lang3::compare::comparable_utils::ComparableCheckBuilder {
		self.a = a;
	}

	/// Tests if {@code [b <= a <= c]} or {@code [b >= a >= c]} where the {@code a} is object passed to {@link #is}.
	/// @param b the object to compare to the base object
	/// @param c the object to compare to the base object
	/// @return true if the base object is between b and c
	pub fn between(&self, b: A, c: A) -> bool {
		return self.between_ordered(b, c) || self.between_ordered(c, b);
	}

	/// Tests if {@code (b < a < c)} or {@code (b > a > c)} where the {@code a} is object passed to {@link #is}.
	/// @param b the object to compare to the base object
	/// @param c the object to compare to the base object
	/// @return true if the base object is between b and c and not equal to those
	pub fn between_exclusive(&self, b: A, c: A) -> bool {
		return self.between_ordered_exclusive(b, c) || self.between_ordered_exclusive(c, b);
	}

	fn between_ordered(&self, b: A, c: A) -> bool {
		return self.greater_than_or_equal_to(b) && self.less_than_or_equal_to(c);
	}

	fn between_ordered_exclusive(&self, b: A, c: A) -> bool {
		return self.greater_than(b) && self.less_than(c);
	}

	/// Tests if the object passed to {@link #is} is equal to {@code b}
	/// @param b the object to compare to the base object
	/// @return true if the value returned by {@link Comparable#compareTo} is equal to {@code 0}
	pub fn equal_to(&self, b: A) -> bool {
		return self.a != null && self.a.compareTo(b) == 0;
	}

	/// Tests if the object passed to {@link #is} is greater than {@code b}
	/// @param b the object to compare to the base object
	/// @return true if the value returned by {@link Comparable#compareTo} is greater than {@code 0}
	pub fn greater_than(&self, b: A) -> bool {
		return self.a != null && self.a.compareTo(b) > 0;
	}

	/// Tests if the object passed to {@link #is} is greater than or equal to {@code b}
	/// @param b the object to compare to the base object
	/// @return true if the value returned by {@link Comparable#compareTo} is greater than or equal to {@code 0}
	pub fn greater_than_or_equal_to(&self, b: A) -> bool {
		return self.a != null && self.a.compareTo(b) >= 0;
	}

	/// Tests if the object passed to {@link #is} is less than {@code b}
	/// @param b the object to compare to the base object
	/// @return true if the value returned by {@link Comparable#compareTo} is less than {@code 0}
	pub fn less_than(&self, b: A) -> bool {
		return self.a != null && self.a.compareTo(b) < 0;
	}

	/// Tests if the object passed to {@link #is} is less than or equal to {@code b}
	/// @param b the object to compare to the base object
	/// @return true if the value returned by {@link Comparable#compareTo} is less than or equal to {@code 0}
	pub fn less_than_or_equal_to(&self, b: A) -> bool {
		return self.a != null && self.a.compareTo(b) <= 0;
	}
}