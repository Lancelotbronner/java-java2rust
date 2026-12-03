use java::lang::reflect::Type;
use java::util::Objects;
use crate::org::apache::commons::lang3::object_utils::ObjectUtils;
use crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils;
use crate::org::apache::commons::lang3::tuple::pair::Pair;

/// A {@link Diff} contains the differences between two {@link Diffable} class fields.
/// <p>
/// Typically, {@link Diff}s are retrieved by using a {@link DiffBuilder} to produce a {@link DiffResult}, containing the differences between two objects.
/// </p>
/// @param <T> The type of object contained within this {@link Diff}. Differences between primitive objects are stored as their Object wrapper equivalent.
/// @since 3.3
pub trait Diff: crate::org::apache::commons::lang3::tuple::pair::Pair {
	/// Gets the name of the field.
	/// @return the field name.
	fn get_field_name(&self) -> java::lang::String;
	/// Gets the type of the field.
	/// @return the field type.
	/// @deprecated Unused, will be removed in 4.0.0.
	fn get_type(&self) -> java::lang::reflect::Type;
	/// Throws {@link UnsupportedOperationException}.
	/// @param value
	/// ignored.
	/// @return Throws {@link UnsupportedOperationException}.
	fn set_value(&self, value: T) -> T;
}

pub struct Diff<T> {
	base: crate::org::apache::commons::lang3::tuple::pair::Pair,
	r#type: java::lang::reflect::Type,
	field_name: java::lang::String,
}

impl crate::org::apache::commons::lang3::tuple::pair::Pair for Diff {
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
	/// Gets the left element from this pair.
	/// <p>When treated as a key-value pair, this is the key.</p>
	/// @return the left element, may be null.
	fn get_left(&self) -> L {}
	/// Gets the right element from this pair.
	/// <p>When treated as a key-value pair, this is the value.</p>
	/// @return the right element, may be null.
	fn get_right(&self) -> R {}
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
	/// Returns a {@link String} representation of the {@link Diff}, with the
	/// following format:
	/// <pre>
	/// [fieldname: left-value, right-value]
	/// </pre>
	/// @return the string representation.
	fn to_string(&self) -> java::lang::String { String::format("[%s: %s, %s]", self.field_name, &self.get_left(), &self.get_right()) }
	/// Returns a {@link String} representation of the {@link Diff}, with the
	/// following format:
	/// <pre>
	/// [fieldname: left-value, right-value]
	/// </pre>
	/// @return the string representation.
	fn to_string(&self) -> java::lang::String { String::format("[%s: %s, %s]", self.field_name, &self.get_left(), &self.get_right()) }
}

impl crate::org::apache::commons::lang3::builder::diff::Diff for Diff {
	/// Gets the name of the field.
	/// @return the field name.
	fn get_field_name(&self) -> java::lang::String { self.field_name }
	/// Gets the type of the field.
	/// @return the field type.
	/// @deprecated Unused, will be removed in 4.0.0.
	fn get_type(&self) -> java::lang::reflect::Type { self.r#type }
	/// Throws {@link UnsupportedOperationException}.
	/// @param value
	/// ignored.
	/// @return Throws {@link UnsupportedOperationException}.
	fn set_value(&self, value: T) -> T {
		return Err(UnsupportedOperationException::new("Cannot alter Diff object."));
	}
}

impl<T> Diff {
	const serialVersionUID: i64 = 1;

	fn new(field_name: &java::lang::String) -> crate::org::apache::commons::lang3::builder::diff::Diff {
		let mut self_ = Diff {
			base: crate::org::apache::commons::lang3::tuple::pair::Pair::new(),
			r#type: null,
			field_name: null,
		};

		self_.fieldName = Objects::requireNonNull(field_name);
		self_.type = ObjectUtils::get_if_null(&TypeUtils::get_type_arguments(&self_.getClass(), java::lang::class_of::<Diff>()).get(java::lang::class_of::<Diff>().getTypeParameters()[0]), java::lang::class_of::<Object>());
		self_
	}

	fn new(field_name: &java::lang::String, r#type: &java::lang::reflect::Type) -> crate::org::apache::commons::lang3::builder::diff::Diff {
		let mut self_ = Diff {
			base: crate::org::apache::commons::lang3::tuple::pair::Pair::new(),
			r#type: null,
			field_name: null,
		};

		self_.fieldName = Objects::requireNonNull(field_name);
		self_.type = Objects::requireNonNull(r#type);
		self_
	}
}

impl<T> java::util::Map::Entry for Diff<T> {}

impl<T> java::lang::Comparable for Diff<T> {}

impl<T> java::io::Serializable for Diff<T> {}