use java::io::Serializable;
use java::util::Objects;
use crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder;

/// A triple consisting of three elements.
/// <p>This class is an abstract implementation defining the basic API.
/// It refers to the elements as 'left', 'middle' and 'right'.</p>
/// <p>Subclass implementations may be mutable or immutable.
/// However, there is no restriction on the type of the stored objects that may be stored.
/// If mutable objects are stored in the triple, then the triple itself effectively becomes mutable.</p>
/// @param <L> the left element type.
/// @param <M> the middle element type.
/// @param <R> the right element type.
/// @since 3.2
pub struct Triple<L, M, R>;

impl<L, M, R> Triple {
	const serialVersionUID: i64 = 1;

	/// Returns the empty array singleton that can be assigned without compiler warning.
	/// @param <L> the left element type.
	/// @param <M> the middle element type.
	/// @param <R> the right element type.
	/// @return the empty array singleton that can be assigned without compiler warning.
	/// @since 3.10
	pub fn empty_array<L, M, R>() -> &[crate::org::apache::commons::lang3::tuple::triple::Triple] {
		return crate::org::apache::commons::lang3::tuple::triple::EMPTY_ARRAY as [Triple<L, M, R>; _];
	}

	/// Obtains an immutable triple of three objects inferring the generic types.
	/// @param <L> the left element type.
	/// @param <M> the middle element type.
	/// @param <R> the right element type.
	/// @param left  the left element, may be null.
	/// @param middle the middle element, may be null.
	/// @param right  the right element, may be null.
	/// @return an immutable triple formed from the three parameters, not null.
	pub fn of<L, M, R>(left: L, middle: M, right: R) -> crate::org::apache::commons::lang3::tuple::triple::Triple {
		return ImmutableTriple::of(left, middle, right);
	}

	/// Obtains an immutable triple of three non-null objects inferring the generic types.
	/// @param <L> the left element type.
	/// @param <M> the middle element type.
	/// @param <R> the right element type.
	/// @param left  the left element, may not be null.
	/// @param middle  the middle element, may not be null.
	/// @param right  the right element, may not be null.
	/// @return an immutable triple formed from the three parameters, not null.
	/// @throws NullPointerException if any input is null.
	/// @since 3.13.0
	pub fn of_non_null<L, M, R>(left: L, middle: M, right: R) -> crate::org::apache::commons::lang3::tuple::triple::Triple {
		return ImmutableTriple::of_non_null(left, middle, right);
	}

	pub fn new() -> crate::org::apache::commons::lang3::tuple::triple::Triple {
		let mut self_ = Triple;
	// empty
		self_
	}

	/// Compares the triple based on the left element, followed by the middle element,
	/// finally the right element.
	/// The types must be {@link Comparable}.
	/// @param other  the other triple, not null.
	/// @return negative if this is less, zero if equal, positive if greater.
	pub fn compare_to(&self, other: &crate::org::apache::commons::lang3::tuple::triple::Triple) -> i32 {
		return CompareToBuilder::new().append(&self.get_left(), &other.get_left()).append(&self.get_middle(), &other.get_middle()).append(&self.get_right(), &other.get_right()).to_comparison();
	}

	/// Compares this triple to another based on the three elements.
	/// @param obj  the object to compare to, null returns false.
	/// @return true if the elements of the triple are equal.
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if obj == self {
			return true;
		}
		if java::lang::instance_of::<Triple<?, ?, ?>>(obj) {
			/* final */ let other: Triple<?, ?, ?> = obj as Triple<?, ?, ?>;
			return Objects::equals(&self.get_left(), &other.get_left()) && Objects::equals(&self.get_middle(), &other.get_middle()) && Objects::equals(&self.get_right(), &other.get_right());
		}
		return false;
	}

	/// Gets the left element from this triple.
	/// @return the left element, may be null.
	pub fn get_left(&self) -> L {}

	/// Gets the middle element from this triple.
	/// @return the middle element, may be null.
	pub fn get_middle(&self) -> M {}

	/// Gets the right element from this triple.
	/// @return the right element, may be null.
	pub fn get_right(&self) -> R {}

	/// Returns a suitable hash code.
	/// <p>
	/// The hash code is adapted from the definition in {@code Map.Entry}.
	/// </p>
	/// @return the hash code.
	pub fn hash_code(&self) -> i32 {
		// See Map.Entry API specification
		return Objects::hashCode(&self.get_left()) ^ Objects::hashCode(&self.get_middle()) ^ Objects::hashCode(&self.get_right());
	}

	/// Returns a String representation of this triple using the format {@code (left,middle,right)}.
	/// @return a string describing this object, not null.
	pub fn to_string(&self) -> java::lang::String {
		return "(" + self.get_left() + "," + self.get_middle() + "," + self.get_right() + ")";
	}

	/// Formats the receiver using the given format.
	/// <p>This uses {@link java.util.Formattable} to perform the formatting. Three variables may
	/// be used to embed the left and right elements. Use {@code %1$s} for the left
	/// element, {@code %2$s} for the middle and {@code %3$s} for the right element.
	/// The default format used by {@code toString()} is {@code (%1$s,%2$s,%3$s)}.</p>
	/// @param format  the format string, optionally containing {@code %1$s}, {@code %2$s} and {@code %3$s}, not null.
	/// @return the formatted string, not null.
	pub fn to_string(&self, format: &java::lang::String) -> java::lang::String {
		return String::format(format, &self.get_left(), &self.get_middle(), &self.get_right());
	}
}

impl<L, M, R> java::lang::Comparable for Triple<L, M, R> {}

impl<L, M, R> java::io::Serializable for Triple<L, M, R> {}

pub static EMPTY_ARRAY: &[crate::org::apache::commons::lang3::tuple::triple::Triple] = ;