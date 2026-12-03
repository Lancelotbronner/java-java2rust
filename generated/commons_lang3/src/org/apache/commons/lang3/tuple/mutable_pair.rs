use java::util::Map;
use java::util::Objects;

/// A mutable pair consisting of two {@link Object} elements.
/// <p>Not #ThreadSafe#</p>
/// @param <L> the left element type.
/// @param <R> the right element type.
/// @since 3.0
pub trait MutablePair: crate::org::apache::commons::lang3::tuple::pair::Pair {
	/// Sets the left element of the pair.
	/// @param left  the new value of the left element, may be null.
	fn set_left(&mut self, left: L);
	/// Sets the right element of the pair.
	/// @param right  the new value of the right element, may be null.
	fn set_right(&mut self, right: R);
	/// Sets the {@code Map.Entry} value.
	/// This sets the right element of the pair.
	/// @param value  the right value to set, not null.
	/// @return the old value for the right element.
	fn set_value(&mut self, value: R) -> R;
}

pub struct MutablePair<L, R> {
	base: crate::org::apache::commons::lang3::tuple::pair::Pair,
	left: L,
	right: R,
}

impl crate::org::apache::commons::lang3::tuple::pair::Pair for MutablePair {
	/// Accepts this key and value as arguments to the given consumer.
	/// @param <E> The kind of thrown exception or error.
	/// @param consumer the consumer to call.
	/// @throws E Thrown when the consumer fails.
	/// @since 3.13.0
	fn accept<E: java::lang::Throwable>(&self, consumer: &crate::org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer) /* thrown(E | E) */ { consumer.accept(&self.get_key(), &self.get_value())? }
	/// Applies this key and value as arguments to the given function.
	/// @param <V> The function return type.
	/// @param <E> The kind of thrown exception or error.
	/// @param function the consumer to call.
	/// @return the function's return value.
	/// @throws E Thrown when the consumer fails.
	/// @since 3.13.0
	fn apply<V, E: java::lang::Throwable>(&self, function: &crate::org::apache::commons::lang3::function::failable_bi_function::FailableBiFunction) -> V { function.apply(&self.get_key(), &self.get_value())? }
	/// Compares the pair based on the left element followed by the right element.
	/// The types must be {@link Comparable}.
	/// @param other  the other pair, not null.
	/// @return negative if this is less, zero if equal, positive if greater.
	fn compare_to(&self, other: &crate::org::apache::commons::lang3::tuple::pair::Pair) -> i32 { CompareToBuilder::new().append(&self.get_left(), &other.get_left()).append(&self.get_right(), &other.get_right()).to_comparison() }
	/// Compares this pair to another based on the two elements.
	/// @param obj  the object to compare to, null returns false.
	/// @return true if the elements of the pair are equal.
	fn equals(&self, obj: &java::lang::Object) -> bool {
		if obj == self {
			return true;
		}
		if java::lang::instance_of::<Entry>(obj) {
			/* final */ let other: Entry = obj as Entry;
			return Objects::equals(&self.get_key(), &other.getKey()) && Objects::equals(&self.get_value(), &other.getValue());
		}
		return false;
	}
	/// Gets the key from this pair.
	/// <p>This method implements the {@code Map.Entry} interface returning the
	/// left element as the key.</p>
	/// @return the left element as the key, may be null.
	fn get_key(&self) -> L { self.get_left() }
	/// {@inheritDoc}
	fn get_left(&self) -> L { self.left }
	/// {@inheritDoc}
	fn get_right(&self) -> R { self.right }
	/// Gets the value from this pair.
	/// <p>This method implements the {@code Map.Entry} interface returning the
	/// right element as the value.</p>
	/// @return the right element as the value, may be null.
	fn get_value(&self) -> R { self.get_right() }
	/// Returns a suitable hash code.
	/// <p>
	/// The hash code follows the definition in {@code Map.Entry}.
	/// </p>
	/// @return the hash code.
	fn hash_code(&self) -> i32 { Objects::hashCode(&self.get_key()) ^ Objects::hashCode(&self.get_value()) }
	/// Returns a String representation of this pair using the format {@code (left,right)}.
	/// @return a string describing this object, not null.
	fn to_string(&self) -> java::lang::String { "(" + self.get_left() + ',' + self.get_right() + ')' }
	/// Returns a String representation of this pair using the format {@code (left,right)}.
	/// @return a string describing this object, not null.
	fn to_string(&self) -> java::lang::String { "(" + self.get_left() + ',' + self.get_right() + ')' }
}

impl crate::org::apache::commons::lang3::tuple::mutable_pair::MutablePair for MutablePair {
	/// Sets the left element of the pair.
	/// @param left  the new value of the left element, may be null.
	fn set_left(&mut self, left: L) { self.left = left }
	/// Sets the right element of the pair.
	/// @param right  the new value of the right element, may be null.
	fn set_right(&mut self, right: R) { self.right = right }
	/// Sets the {@code Map.Entry} value.
	/// This sets the right element of the pair.
	/// @param value  the right value to set, not null.
	/// @return the old value for the right element.
	fn set_value(&mut self, value: R) -> R {
		/* final */ let result: R = self.get_right();
		self.set_right(value);
		return result;
	}
}

impl<L, R> MutablePair {
	const serialVersionUID: i64 = 4954918890077093841;

	/// Returns the empty array singleton that can be assigned without compiler warning.
	/// @param <L> the left element type.
	/// @param <R> the right element type.
	/// @return the empty array singleton that can be assigned without compiler warning.
	/// @since 3.10
	pub fn empty_array<L, R>() -> &[crate::org::apache::commons::lang3::tuple::mutable_pair::MutablePair] {
		return crate::org::apache::commons::lang3::tuple::mutable_pair::EMPTY_ARRAY as [MutablePair<L, R>; _];
	}

	/// Creates a mutable pair of two objects inferring the generic types.
	/// @param <L> the left element type.
	/// @param <R> the right element type.
	/// @param left  the left element, may be null.
	/// @param right  the right element, may be null.
	/// @return a mutable pair formed from the two parameters, not null.
	pub fn of<L, R>(left: L, right: R) -> crate::org::apache::commons::lang3::tuple::mutable_pair::MutablePair {
		return MutablePair::new(left, right);
	}

	/// Creates a mutable pair from a map entry.
	/// @param <L> the left element type.
	/// @param <R> the right element type.
	/// @param pair the existing map entry.
	/// @return a mutable pair formed from the map entry.
	pub fn of<L, R>(pair: &java::util::Map::Entry) -> crate::org::apache::commons::lang3::tuple::mutable_pair::MutablePair {
		/* final */ let mut left: L;
		/* final */ let mut right: R;
		if pair != null {
			left = pair.getKey();
			right = pair.getValue();
		} else {
			left = null;
			right = null;
		}
		return MutablePair::new(left, right);
	}

	/// Creates a mutable pair of two non-null objects inferring the generic types.
	/// @param <L> the left element type.
	/// @param <R> the right element type.
	/// @param left  the left element, may not be null.
	/// @param right  the right element, may not be null.
	/// @return a mutable pair formed from the two parameters, not null.
	/// @throws NullPointerException if any input is null.
	/// @since 3.13.0
	pub fn of_non_null<L, R>(left: L, right: R) -> crate::org::apache::commons::lang3::tuple::mutable_pair::MutablePair {
		return crate::org::apache::commons::lang3::tuple::mutable_pair::MutablePair::of(&Objects::requireNonNull(left, "left"), &Objects::requireNonNull(right, "right"));
	}

	/// Creates a mutable pair from a map entry.
	/// @param <L> the left element type
	/// @param <R> the right element type
	/// @param pair the existing map entry.
	/// @return a mutable pair formed from the map entry
	/// @throws NullPointerException if the pair is null.
	/// @since 3.20
	pub fn of_non_null<L, R>(pair: &java::util::Map::Entry) -> crate::org::apache::commons::lang3::tuple::mutable_pair::MutablePair {
		return crate::org::apache::commons::lang3::tuple::mutable_pair::MutablePair::of(&Objects::requireNonNull(pair, "pair"));
	}

	pub fn new() -> crate::org::apache::commons::lang3::tuple::mutable_pair::MutablePair {
		let mut self_ = MutablePair {
			base: crate::org::apache::commons::lang3::tuple::pair::Pair::new(),
			left: null,
			right: null,
		};
		self_
	}

	pub fn new(left: L, right: R) -> crate::org::apache::commons::lang3::tuple::mutable_pair::MutablePair {
		let mut self_ = MutablePair {
			base: crate::org::apache::commons::lang3::tuple::pair::Pair::new(),
			left: null,
			right: null,
		};

		self_.left = left;
		self_.right = right;
		self_
	}
}

impl<L, R> java::util::Map::Entry for MutablePair<L, R> {}

impl<L, R> java::lang::Comparable for MutablePair<L, R> {}

impl<L, R> java::io::Serializable for MutablePair<L, R> {}

pub static EMPTY_ARRAY: &[crate::org::apache::commons::lang3::tuple::mutable_pair::MutablePair] = ;