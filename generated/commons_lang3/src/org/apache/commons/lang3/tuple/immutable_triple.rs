use java::util::Objects;

/// An immutable triple consisting of three {@link Object} elements.
/// <p>Although the implementation is immutable, there is no restriction on the objects
/// that may be stored. If mutable objects are stored in the triple, then the triple
/// itself effectively becomes mutable.</p>
/// <p>#ThreadSafe# if all three objects are thread-safe.</p>
/// @param <L> the left element type.
/// @param <M> the middle element type.
/// @param <R> the right element type.
/// @since 3.2
pub trait ImmutableTriple: crate::org::apache::commons::lang3::tuple::triple::Triple {}

pub struct ImmutableTriple<L, M, R> {
	base: crate::org::apache::commons::lang3::tuple::triple::Triple,
	left: L,
	middle: M,
	right: R,
}

impl crate::org::apache::commons::lang3::tuple::triple::Triple for ImmutableTriple {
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
	/// Left object.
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

impl crate::org::apache::commons::lang3::tuple::immutable_triple::ImmutableTriple for ImmutableTriple {

}

impl<L, M, R> ImmutableTriple {
	const serialVersionUID: i64 = 1;

	/// An immutable triple of nulls.
	/// Gets the empty array singleton that can be assigned without compiler warning.
	/// @param <L> the left element type.
	/// @param <M> the middle element type.
	/// @param <R> the right element type.
	/// @return the empty array singleton that can be assigned without compiler warning.
	/// @since 3.10
	pub fn empty_array<L, M, R>() -> &[crate::org::apache::commons::lang3::tuple::immutable_triple::ImmutableTriple] {
		return crate::org::apache::commons::lang3::tuple::immutable_triple::EMPTY_ARRAY as [ImmutableTriple<L, M, R>; _];
	}

	/// Gets the immutable triple of nulls singleton.
	/// @param <L> the left element of this triple. Value is {@code null}.
	/// @param <M> the middle element of this triple. Value is {@code null}.
	/// @param <R> the right element of this triple. Value is {@code null}.
	/// @return an immutable triple of nulls.
	/// @since 3.6
	pub fn null_triple<L, M, R>() -> crate::org::apache::commons::lang3::tuple::immutable_triple::ImmutableTriple {
		return crate::org::apache::commons::lang3::tuple::immutable_triple::NULL;
	}

	/// Creates an immutable triple of three objects inferring the generic types.
	/// @param <L> the left element type.
	/// @param <M> the middle element type.
	/// @param <R> the right element type.
	/// @param left  the left element, may be null.
	/// @param middle  the middle element, may be null.
	/// @param right  the right element, may be null.
	/// @return an immutable triple formed from the three parameters, not null.
	pub fn of<L, M, R>(left: L, middle: M, right: R) -> crate::org::apache::commons::lang3::tuple::immutable_triple::ImmutableTriple {
		return if left != null | middle != null || right != null { ImmutableTriple::new(left, middle, right) } else { crate::org::apache::commons::lang3::tuple::immutable_triple::ImmutableTriple::null_triple() };
	}

	/// Creates an immutable triple of three non-null objects inferring the generic types.
	/// @param <L> the left element type.
	/// @param <M> the middle element type.
	/// @param <R> the right element type.
	/// @param left  the left element, may not be null.
	/// @param middle  the middle element, may not be null.
	/// @param right  the right element, may not be null.
	/// @return an immutable triple formed from the three parameters, not null.
	/// @throws NullPointerException if any input is null.
	/// @since 3.13.0
	pub fn of_non_null<L, M, R>(left: L, middle: M, right: R) -> crate::org::apache::commons::lang3::tuple::immutable_triple::ImmutableTriple {
		return crate::org::apache::commons::lang3::tuple::immutable_triple::ImmutableTriple::of(&Objects::requireNonNull(left, "left"), &Objects::requireNonNull(middle, "middle"), &Objects::requireNonNull(right, "right"));
	}

	pub fn new(left: L, middle: M, right: R) -> crate::org::apache::commons::lang3::tuple::immutable_triple::ImmutableTriple {
		let mut self_ = ImmutableTriple {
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

impl<L, M, R> java::lang::Comparable for ImmutableTriple<L, M, R> {}

impl<L, M, R> java::io::Serializable for ImmutableTriple<L, M, R> {}

pub static EMPTY_ARRAY: &[crate::org::apache::commons::lang3::tuple::immutable_triple::ImmutableTriple] = ;

static NULL: crate::org::apache::commons::lang3::tuple::immutable_triple::ImmutableTriple = ImmutableTriple::new(null, null, null);