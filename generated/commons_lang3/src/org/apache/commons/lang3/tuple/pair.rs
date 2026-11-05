use java::io::Serializable;
use java::util::Map;
use java::util::Objects;
use crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder;
use crate::org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer;
use crate::org::apache::commons::lang3::function::failable_bi_function::FailableBiFunction;

/// A pair consisting of two elements.
/// <p>This class is an abstract implementation defining the basic API.
/// It refers to the elements as 'left' and 'right'. It also implements the
/// {@code Map.Entry} interface where the key is 'left' and the value is 'right'.</p>
/// <p>Subclass implementations may be mutable or immutable.
/// However, there is no restriction on the type of the stored objects that may be stored.
/// If mutable objects are stored in the pair, then the pair itself effectively becomes mutable.</p>
/// @param <L> the left element type.
/// @param <R> the right element type.
/// @since 3.0
pub struct Pair<L, R>;

impl<L, R> Pair {
	const serialVersionUID: i64 = 4954918890077093841;

	/// Returns the empty array singleton that can be assigned without compiler warning.
	/// @param <L> the left element type.
	/// @param <R> the right element type.
	/// @return the empty array singleton that can be assigned without compiler warning.
	/// @since 3.10
	pub fn empty_array<L, R>() -> &[crate::org::apache::commons::lang3::tuple::pair::Pair] {
		return crate::org::apache::commons::lang3::tuple::pair::EMPTY_ARRAY as [Pair<L, R>; _];
	}

	/// Creates an immutable pair of two objects inferring the generic types.
	/// @param <L> the left element type.
	/// @param <R> the right element type.
	/// @param left  the left element, may be null.
	/// @param right  the right element, may be null.
	/// @return an immutable pair formed from the two parameters, not null.
	pub fn of<L, R>(left: L, right: R) -> crate::org::apache::commons::lang3::tuple::pair::Pair {
		return ImmutablePair::of(left, right);
	}

	/// Creates an immutable pair from a map entry.
	/// @param <L> the left element type.
	/// @param <R> the right element type.
	/// @param pair the map entry.
	/// @return an immutable pair formed from the map entry.
	/// @since 3.10
	pub fn of<L, R>(pair: &java::util::Map::Entry) -> crate::org::apache::commons::lang3::tuple::pair::Pair {
		return ImmutablePair::of(pair);
	}

	/// Creates an immutable pair of two non-null objects inferring the generic types.
	/// @param <L> the left element type.
	/// @param <R> the right element type.
	/// @param left  the left element, may not be null.
	/// @param right  the right element, may not  be null.
	/// @return an immutable pair formed from the two parameters, not null.
	/// @throws NullPointerException if any input is null.
	/// @since 3.13.0
	pub fn of_non_null<L, R>(left: L, right: R) -> crate::org::apache::commons::lang3::tuple::pair::Pair {
		return ImmutablePair::of_non_null(left, right);
	}

	pub fn new() -> crate::org::apache::commons::lang3::tuple::pair::Pair {
		let mut self_ = Pair;
	// empty
		self_
	}

	/// Accepts this key and value as arguments to the given consumer.
	/// @param <E> The kind of thrown exception or error.
	/// @param consumer the consumer to call.
	/// @throws E Thrown when the consumer fails.
	/// @since 3.13.0
	pub fn accept<E: java::lang::Throwable>(&self, consumer: &crate::org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer) /* thrown(E | E) */ {
		consumer.accept(&self.get_key(), &self.get_value())?;
	}

	/// Applies this key and value as arguments to the given function.
	/// @param <V> The function return type.
	/// @param <E> The kind of thrown exception or error.
	/// @param function the consumer to call.
	/// @return the function's return value.
	/// @throws E Thrown when the consumer fails.
	/// @since 3.13.0
	pub fn apply<V, E: java::lang::Throwable>(&self, function: &crate::org::apache::commons::lang3::function::failable_bi_function::FailableBiFunction) -> V {
		return function.apply(&self.get_key(), &self.get_value())?;
	}

	/// Compares the pair based on the left element followed by the right element.
	/// The types must be {@link Comparable}.
	/// @param other  the other pair, not null.
	/// @return negative if this is less, zero if equal, positive if greater.
	pub fn compare_to(&self, other: &crate::org::apache::commons::lang3::tuple::pair::Pair) -> i32 {
		// @formatter:off
		return CompareToBuilder::new().append(&self.get_left(), &other.get_left()).append(&self.get_right(), &other.get_right()).to_comparison();
	// @formatter:on
	}

	/// Compares this pair to another based on the two elements.
	/// @param obj  the object to compare to, null returns false.
	/// @return true if the elements of the pair are equal.
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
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
	pub fn get_key(&self) -> L {
		return self.get_left();
	}

	/// Gets the left element from this pair.
	/// <p>When treated as a key-value pair, this is the key.</p>
	/// @return the left element, may be null.
	pub fn get_left(&self) -> L {}

	/// Gets the right element from this pair.
	/// <p>When treated as a key-value pair, this is the value.</p>
	/// @return the right element, may be null.
	pub fn get_right(&self) -> R {}

	/// Gets the value from this pair.
	/// <p>This method implements the {@code Map.Entry} interface returning the
	/// right element as the value.</p>
	/// @return the right element as the value, may be null.
	pub fn get_value(&self) -> R {
		return self.get_right();
	}

	/// Returns a suitable hash code.
	/// <p>
	/// The hash code follows the definition in {@code Map.Entry}.
	/// </p>
	/// @return the hash code.
	pub fn hash_code(&self) -> i32 {
		// See Map.Entry API specification
		return Objects::hashCode(&self.get_key()) ^ Objects::hashCode(&self.get_value());
	}

	/// Returns a String representation of this pair using the format {@code (left,right)}.
	/// @return a string describing this object, not null.
	pub fn to_string(&self) -> java::lang::String {
		return "(" + self.get_left() + ',' + self.get_right() + ')';
	}

	/// Formats the receiver using the given format.
	/// <p>
	/// This uses {@link String#format(String, Object...)} to the format. Two variables may be used to embed the left and right elements. Use {@code %1$s} for
	/// the left element (key) and {@code %2$s} for the right element (value).
	/// </p>
	/// @param format the format string, optionally containing {@code %1$s} and {@code %2$s}, not null.
	/// @return the formatted string, not null.
	/// @see String#format(String, Object...)
	pub fn to_string(&self, format: &java::lang::String) -> java::lang::String {
		return String::format(format, &self.get_left(), &self.get_right());
	}
}

impl<L, R> java::util::Map::Entry for Pair<L, R> {}

impl<L, R> java::lang::Comparable for Pair<L, R> {}

impl<L, R> java::io::Serializable for Pair<L, R> {}

pub static EMPTY_ARRAY: &[crate::org::apache::commons::lang3::tuple::pair::Pair] = ;