use java::util::Objects;

/// A mutable triple consisting of three {@link Object} elements.
/// <p>Not #ThreadSafe#</p>
/// @param <L> the left element type.
/// @param <M> the middle element type.
/// @param <R> the right element type.
/// @since 3.2
pub trait MutableTriple: crate::org::apache::commons::lang3::tuple::triple::Triple {
	/// Sets the left element of the triple.
	/// @param left  the new value of the left element, may be null.
	fn set_left(&mut self, left: L);
	/// Sets the middle element of the triple.
	/// @param middle  the new value of the middle element, may be null.
	fn set_middle(&mut self, middle: M);
	/// Sets the right element of the triple.
	/// @param right  the new value of the right element, may be null.
	fn set_right(&mut self, right: R);
}

pub struct MutableTriple<L, M, R> {
	base: crate::org::apache::commons::lang3::tuple::triple::Triple,
	left: L,
	middle: M,
	right: R,
}

impl crate::org::apache::commons::lang3::tuple::triple::Triple for MutableTriple {
	/// Compares the triple based on the left element, followed by the middle element,
	/// finally the right element.
	/// The types must be {@link Comparable}.
	/// @param other  the other triple, not null.
	/// @return negative if this is less, zero if equal, positive if greater.
	fn compare_to(&self, other: &crate::org::apache::commons::lang3::tuple::triple::Triple) -> i32 { CompareToBuilder::new().append(&self.get_left(), &other.get_left()).append(&self.get_middle(), &other.get_middle()).append(&self.get_right(), &other.get_right()).to_comparison() }
	/// Compares this triple to another based on the three elements.
	/// @param obj  the object to compare to, null returns false.
	/// @return true if the elements of the triple are equal.
	fn equals(&self, obj: &java::lang::Object) -> bool {
		if obj == self {
			return true;
		}
		if java::lang::instance_of::<Triple<?, ?, ?>>(obj) {
			/* final */ let other: Triple<?, ?, ?> = obj as Triple<?, ?, ?>;
			return Objects::equals(&self.get_left(), &other.get_left()) && Objects::equals(&self.get_middle(), &other.get_middle()) && Objects::equals(&self.get_right(), &other.get_right());
		}
		return false;
	}
	/// {@inheritDoc}
	fn get_left(&self) -> L { self.left }
	/// {@inheritDoc}
	fn get_middle(&self) -> M { self.middle }
	/// {@inheritDoc}
	fn get_right(&self) -> R { self.right }
	/// Returns a suitable hash code.
	/// <p>
	/// The hash code is adapted from the definition in {@code Map.Entry}.
	/// </p>
	/// @return the hash code.
	fn hash_code(&self) -> i32 { Objects::hashCode(&self.get_left()) ^ Objects::hashCode(&self.get_middle()) ^ Objects::hashCode(&self.get_right()) }
	/// Returns a String representation of this triple using the format {@code (left,middle,right)}.
	/// @return a string describing this object, not null.
	fn to_string(&self) -> java::lang::String { "(" + self.get_left() + "," + self.get_middle() + "," + self.get_right() + ")" }
	/// Returns a String representation of this triple using the format {@code (left,middle,right)}.
	/// @return a string describing this object, not null.
	fn to_string(&self) -> java::lang::String { "(" + self.get_left() + "," + self.get_middle() + "," + self.get_right() + ")" }
}

impl crate::org::apache::commons::lang3::tuple::mutable_triple::MutableTriple for MutableTriple {
	/// Sets the left element of the triple.
	/// @param left  the new value of the left element, may be null.
	fn set_left(&mut self, left: L) { self.left = left }
	/// Sets the middle element of the triple.
	/// @param middle  the new value of the middle element, may be null.
	fn set_middle(&mut self, middle: M) { self.middle = middle }
	/// Sets the right element of the triple.
	/// @param right  the new value of the right element, may be null.
	fn set_right(&mut self, right: R) { self.right = right }
}

impl<L, M, R> MutableTriple {
	const serialVersionUID: i64 = 1;

	/// Returns the empty array singleton that can be assigned without compiler warning.
	/// @param <L> the left element type.
	/// @param <M> the middle element type.
	/// @param <R> the right element type.
	/// @return the empty array singleton that can be assigned without compiler warning.
	/// @since 3.10
	pub fn empty_array<L, M, R>() -> &[crate::org::apache::commons::lang3::tuple::mutable_triple::MutableTriple] {
		return crate::org::apache::commons::lang3::tuple::mutable_triple::EMPTY_ARRAY as [MutableTriple<L, M, R>; _];
	}

	/// Obtains a mutable triple of three objects inferring the generic types.
	/// @param <L> the left element type.
	/// @param <M> the middle element type.
	/// @param <R> the right element type.
	/// @param left  the left element, may be null.
	/// @param middle  the middle element, may be null.
	/// @param right  the right element, may be null.
	/// @return a mutable triple formed from the three parameters, not null.
	pub fn of<L, M, R>(left: L, middle: M, right: R) -> crate::org::apache::commons::lang3::tuple::mutable_triple::MutableTriple {
		return MutableTriple::new(left, middle, right);
	}

	/// Obtains a mutable triple of three non-null objects inferring the generic types.
	/// @param <L> the left element type.
	/// @param <M> the middle element type.
	/// @param <R> the right element type.
	/// @param left  the left element, may not be null.
	/// @param middle  the middle element, may not be null.
	/// @param right  the right element, may not be null.
	/// @return a mutable triple formed from the three parameters, not null.
	/// @throws NullPointerException if any input is null.
	/// @since 3.13.0
	pub fn of_non_null<L, M, R>(left: L, middle: M, right: R) -> crate::org::apache::commons::lang3::tuple::mutable_triple::MutableTriple {
		return crate::org::apache::commons::lang3::tuple::mutable_triple::MutableTriple::of(&Objects::requireNonNull(left, "left"), &Objects::requireNonNull(middle, "middle"), &Objects::requireNonNull(right, "right"));
	}

	pub fn new() -> crate::org::apache::commons::lang3::tuple::mutable_triple::MutableTriple {
		let mut self_ = MutableTriple {
			base: crate::org::apache::commons::lang3::tuple::triple::Triple::new(),
			left: null,
			middle: null,
			right: null,
		};
		self_
	}

	pub fn new(left: L, middle: M, right: R) -> crate::org::apache::commons::lang3::tuple::mutable_triple::MutableTriple {
		let mut self_ = MutableTriple {
			base: crate::org::apache::commons::lang3::tuple::triple::Triple::new(),
			left: null,
			middle: null,
			right: null,
		};

		self_.left = left;
		self_.middle = middle;
		self_.right = right;
		self_
	}
}

impl<L, M, R> java::lang::Comparable for MutableTriple<L, M, R> {}

impl<L, M, R> java::io::Serializable for MutableTriple<L, M, R> {}

pub static EMPTY_ARRAY: &[crate::org::apache::commons::lang3::tuple::mutable_triple::MutableTriple] = ;