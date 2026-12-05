use crate::org::apache::commons::lang3::builder::*;
use java::lang::*;
use java::io::Serializable;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::List;
use java::util::Objects;
use java::util::function::Supplier;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::object_utils::ObjectUtils;

/// Assists in implementing {@link Diffable#diff(Object)} methods.
/// <p>
/// To use this class, write code as follows:
/// </p>
/// <pre>{@code
/// public class Person implements Diffable<Person> {
/// String name;
/// int age;
/// boolean smoker;
/// ...
/// public DiffResult<Person> diff(Person obj) {
/// // No need for null check, as NullPointerException correct if obj is null
/// return DiffBuilder.<Person>builder()
/// .setLeft(this)
/// .setRight(obj)
/// .setStyle(ToStringStyle.SHORT_PREFIX_STYLE)
/// .build()
/// .append("name", this.name, obj.name)
/// .append("age", this.age, obj.age)
/// .append("smoker", this.smoker, obj.smoker)
/// .build();
/// }
/// }
/// }</pre>
/// <p>
/// The {@link ToStringStyle} passed to the constructor is embedded in the returned {@link DiffResult} and influences the style of the
/// {@code DiffResult.toString()} method. This style choice can be overridden by calling {@link DiffResult#toString(ToStringStyle)}.
/// </p>
/// <p>
/// See {@link ReflectionDiffBuilder} for a reflection based version of this class.
/// </p>
/// @param <T> type of the left and right object.
/// @see Diffable
/// @see Diff
/// @see DiffResult
/// @see ToStringStyle
/// @see ReflectionDiffBuilder
/// @since 3.3
pub struct DiffBuilder<T> {
	diffs: List,
	equals: bool,
	left: T,
	right: T,
	style: ToStringStyle,
	to_string_format: String,
}

impl<T> DiffBuilder {
	const TO_STRING_FORMAT: String = "%s differs from %s";

	/// Constructs a new {@link Builder}.
	/// @param <T> type of the left and right object.
	/// @return a new {@link Builder}.
	/// @since 3.15.0
	pub fn builder<T>() -> Builder {
		return Builder::new();
	}

	pub fn new(left: T, right: T, style: &ToStringStyle) -> DiffBuilder {
		DiffBuilder::new(left, right, style, true)
	}

	pub fn new(left: T, right: T, style: &ToStringStyle, test_objects_equals: bool) -> DiffBuilder {
		DiffBuilder::new(left, right, style, test_objects_equals, crate::org::apache::commons::lang3::builder::diff_builder::DiffBuilder::TO_STRING_FORMAT)
	}

	fn new(left: T, right: T, style: &ToStringStyle, test_objects_equals: bool, to_string_format: &String) -> DiffBuilder {
		let mut self_ = DiffBuilder {
			diffs: null,
			equals: false,
			left: null,
			right: null,
			style: null,
			to_string_format: null,
		};

		self_.left = Objects::requireNonNull(left, "left");
		self_.right = Objects::requireNonNull(right, "right");
		self_.diffs = ArrayList::new();
		self_.toStringFormat = to_string_format;
		self_.style = if style != null { style } else { crate::org::apache::commons::lang3::builder::to_string_style::DEFAULT_STYLE };
		// Don't compare any fields if objects equal
		self_.equals = test_objects_equals && Objects::equals(left, right);
		self_
	}

	fn add<F>(&self, field_name: &String, left: &SerializableSupplier, right: &SerializableSupplier, r#type: &Class) -> DiffBuilder {
		self.diffs.add(SDiff::new(field_name, left, right, r#type));
		return self;
	}

	/// Tests if two {@code boolean}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code boolean}.
	/// @param rhs       the right-hand side {@code boolean}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: bool, rhs: bool) -> DiffBuilder {
		return if self.equals || lhs == rhs { self } else { self.add(field_name, || Boolean::valueOf(lhs), || Boolean::valueOf(rhs), java::lang::class_of::<Boolean>()) };
	}

	/// Tests if two {@code boolean[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code boolean[]}.
	/// @param rhs       the right-hand side {@code boolean[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: &[bool], rhs: &[bool]) -> DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils::to_object(rhs), java::lang::class_of::<[Boolean; _]>()) };
	}

	/// Tests if two {@code byte}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code byte}.
	/// @param rhs       the right-hand side {@code byte}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: i8, rhs: i8) -> DiffBuilder {
		return if self.equals || lhs == rhs { self } else { self.add(field_name, || Byte::valueOf(lhs), || Byte::valueOf(rhs), java::lang::class_of::<Byte>()) };
	}

	/// Tests if two {@code byte[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code byte[]}.
	/// @param rhs       the right-hand side {@code byte[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: &[i8], rhs: &[i8]) -> DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils::to_object(rhs), java::lang::class_of::<[Byte; _]>()) };
	}

	/// Tests if two {@code char}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code char}.
	/// @param rhs       the right-hand side {@code char}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: u16, rhs: u16) -> DiffBuilder {
		return if self.equals || lhs == rhs { self } else { self.add(field_name, || Character::valueOf(lhs), || Character::valueOf(rhs), java::lang::class_of::<Character>()) };
	}

	/// Tests if two {@code char[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code char[]}.
	/// @param rhs       the right-hand side {@code char[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: &[u16], rhs: &[u16]) -> DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils::to_object(rhs), java::lang::class_of::<[Character; _]>()) };
	}

	/// Appends diffs from another {@link DiffResult}.
	/// <p>
	/// Useful this method to compare properties which are themselves Diffable and would like to know which specific part of it is different.
	/// </p>
	/// <pre>{@code
	/// public class Person implements Diffable<Person> {
	/// String name;
	/// Address address; // implements Diffable<Address>
	/// ...
	/// public DiffResult diff(Person obj) {
	/// return new DiffBuilder(this, obj, ToStringStyle.SHORT_PREFIX_STYLE)
	/// .append("name", this.name, obj.name)
	/// .append("address", this.address.diff(obj.address))
	/// .build();
	/// }
	/// }
	/// }
	/// </pre>
	/// @param fieldName  the field name.
	/// @param diffResult the {@link DiffResult} to append.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null} or diffResult is {@code null}.
	/// @since 3.5
	pub fn append(&self, field_name: &String, diff_result: &DiffResult) -> DiffBuilder {
		Objects::requireNonNull(diff_result, "diffResult");
		if self.equals {
			return self;
		}
		diff_result.get_diffs().forEach(|diff| self.append(field_name + "." + diff.get_field_name(), &diff.get_left(), &diff.get_right()));
		return self;
	}

	/// Tests if two {@code double}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code double}.
	/// @param rhs       the right-hand side {@code double}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: f64, rhs: f64) -> DiffBuilder {
		return if self.equals || Double::doubleToLongBits(lhs) == Double::doubleToLongBits(rhs) { self } else { self.add(field_name, || Double::valueOf(lhs), || Double::valueOf(rhs), java::lang::class_of::<Double>()) };
	}

	/// Tests if two {@code double[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code double[]}.
	/// @param rhs       the right-hand side {@code double[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: &[f64], rhs: &[f64]) -> DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils::to_object(rhs), java::lang::class_of::<[Double; _]>()) };
	}

	/// Test if two {@code float}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code float}.
	/// @param rhs       the right-hand side {@code float}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: f32, rhs: f32) -> DiffBuilder {
		return if self.equals || Float::floatToIntBits(lhs) == Float::floatToIntBits(rhs) { self } else { self.add(field_name, || Float::valueOf(lhs), || Float::valueOf(rhs), java::lang::class_of::<Float>()) };
	}

	/// Tests if two {@code float[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code float[]}.
	/// @param rhs       the right-hand side {@code float[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: &[f32], rhs: &[f32]) -> DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils::to_object(rhs), java::lang::class_of::<[Float; _]>()) };
	}

	/// Tests if two {@code int}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code int}.
	/// @param rhs       the right-hand side {@code int}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: i32, rhs: i32) -> DiffBuilder {
		return if self.equals || lhs == rhs { self } else { self.add(field_name, || Integer::valueOf(lhs), || Integer::valueOf(rhs), java::lang::class_of::<Integer>()) };
	}

	/// Tests if two {@code int[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code int[]}.
	/// @param rhs       the right-hand side {@code int[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: &[i32], rhs: &[i32]) -> DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils::to_object(rhs), java::lang::class_of::<[Integer; _]>()) };
	}

	/// Tests if two {@code long}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code long}.
	/// @param rhs       the right-hand side {@code long}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: i64, rhs: i64) -> DiffBuilder {
		return if self.equals || lhs == rhs { self } else { self.add(field_name, || Long::valueOf(lhs), || Long::valueOf(rhs), java::lang::class_of::<Long>()) };
	}

	/// Tests if two {@code long[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code long[]}.
	/// @param rhs       the right-hand side {@code long[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: &[i64], rhs: &[i64]) -> DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils::to_object(rhs), java::lang::class_of::<[Long; _]>()) };
	}

	/// Tests if two {@link Objects}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@link Object}.
	/// @param rhs       the right-hand side {@link Object}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: &Object, rhs: &Object) -> DiffBuilder {
		if self.equals || lhs == rhs {
			return self;
		}
		// rhs cannot be null, as lhs != rhs
		/* final */ let test: Object = if lhs != null { lhs } else { rhs };
		if ObjectUtils::is_array(test) {
			if java::lang::instance_of::<[bool; _]>(test) {
				return self.append(field_name, lhs as [bool; _], rhs as [bool; _]);
			}
			if java::lang::instance_of::<[i8; _]>(test) {
				return self.append(field_name, lhs as [i8; _], rhs as [i8; _]);
			}
			if java::lang::instance_of::<[char; _]>(test) {
				return self.append(field_name, lhs as [char; _], rhs as [char; _]);
			}
			if java::lang::instance_of::<[f64; _]>(test) {
				return self.append(field_name, lhs as [f64; _], rhs as [f64; _]);
			}
			if java::lang::instance_of::<[f32; _]>(test) {
				return self.append(field_name, lhs as [f32; _], rhs as [f32; _]);
			}
			if java::lang::instance_of::<[i32; _]>(test) {
				return self.append(field_name, lhs as [i32; _], rhs as [i32; _]);
			}
			if java::lang::instance_of::<[i64; _]>(test) {
				return self.append(field_name, lhs as [i64; _], rhs as [i64; _]);
			}
			if java::lang::instance_of::<[i16; _]>(test) {
				return self.append(field_name, lhs as [i16; _], rhs as [i16; _]);
			}
			return self.append(field_name, lhs as [Object; _], rhs as [Object; _]);
		}
		// Not array type
		return if Objects::equals(lhs, rhs) { self } else { self.add(field_name, || lhs, || rhs, java::lang::class_of::<Object>()) };
	}

	/// Tests if two {@code Object[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code Object[]}.
	/// @param rhs       the right-hand side {@code Object[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: &[Object], rhs: &[Object]) -> DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || lhs, || rhs, java::lang::class_of::<[Object; _]>()) };
	}

	/// Tests if two {@code short}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code short}.
	/// @param rhs       the right-hand side {@code short}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: i16, rhs: i16) -> DiffBuilder {
		return if self.equals || lhs == rhs { self } else { self.add(field_name, || Short::valueOf(lhs), || Short::valueOf(rhs), java::lang::class_of::<Short>()) };
	}

	/// Tests if two {@code short[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code short[]}.
	/// @param rhs       the right-hand side {@code short[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: &String, lhs: &[i16], rhs: &[i16]) -> DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils::to_object(rhs), java::lang::class_of::<[Short; _]>()) };
	}

	/// Builds a {@link DiffResult} based on the differences appended to this builder.
	/// @return a {@link DiffResult} containing the differences between the two objects.
	pub fn build(&self) -> DiffResult {
		return DiffResult::new(self.left, self.right, self.diffs, self.style, self.to_string_format);
	}

	/// Gets the left object.
	/// @return the left object.
	fn get_left(&self) -> T {
		return self.left;
	}

	/// Gets the right object.
	/// @return the right object.
	fn get_right(&self) -> T {
		return self.right;
	}
}

impl<T> Builder for DiffBuilder<T> {}

/// Constructs a new instance.
/// @param <T> type of the left and right object.
/// @since 3.15.0
pub struct Builder<T> {
	left: T,
	right: T,
	style: ToStringStyle,
	test_objects_equals: bool = true,
	to_string_format: String = crate::org::apache::commons::lang3::builder::diff_builder::DiffBuilder::TO_STRING_FORMAT,
}

impl<T> Builder {
	pub fn new() -> Builder {
	// empty
		Builder {
			left: null,
			right: null,
			style: null,
			..
		}
	}

	/// Builds a new configured {@link DiffBuilder}.
	/// @return a new configured {@link DiffBuilder}.
	pub fn build(&self) -> DiffBuilder {
		return DiffBuilder::new(self.left, self.right, self.style, self.test_objects_equals, self.to_string_format);
	}

	/// Sets the left object.
	/// @param left the left object.
	/// @return {@code this} instance.
	pub fn set_left(&mut self, left: T) -> Builder {
		self.left = left;
		return self;
	}

	/// Sets the right object.
	/// @param right the left object.
	/// @return {@code this} instance.
	pub fn set_right(&mut self, right: T) -> Builder {
		self.right = right;
		return self;
	}

	/// Sets the style will to use when outputting the objects, {@code null} uses the default.
	/// @param style the style to use when outputting the objects, {@code null} uses the default.
	/// @return {@code this} instance.
	pub fn set_style(&mut self, style: &ToStringStyle) -> Builder {
		self.style = if style != null { style } else { crate::org::apache::commons::lang3::builder::to_string_style::DEFAULT_STYLE };
		return self;
	}

	/// Sets whether to test if left and right are the same or equal. All of the append(fieldName, left, right) methods will abort without creating a field
	/// {@link Diff} if the trivially equal test is enabled and returns true. The result of this test is never changed throughout the life of this
	/// {@link DiffBuilder}.
	/// @param testObjectsEquals If true, this will test if lhs and rhs are the same or equal. All of the append(fieldName, left, right) methods will abort
	/// without creating a field {@link Diff} if the trivially equal test is enabled and returns true. The result of this test is
	/// never changed throughout the life of this {@link DiffBuilder}.
	/// @return {@code this} instance.
	pub fn set_test_objects_equals(&mut self, test_objects_equals: bool) -> Builder {
		self.testObjectsEquals = test_objects_equals;
		return self;
	}

	/// Sets the two-argument format string for {@link String#format(String, Object...)}, for example {@code "%s differs from %s"}.
	/// @param toStringFormat {@code null} uses the default.
	/// @return {@code this} instance.
	pub fn set_to_string_format(&mut self, to_string_format: &String) -> Builder {
		self.toStringFormat = if to_string_format != null { to_string_format } else { crate::org::apache::commons::lang3::builder::diff_builder::DiffBuilder::TO_STRING_FORMAT };
		return self;
	}
}

struct SDiff<T> {
	base: Diff,
	left_supplier: SerializableSupplier,
	right_supplier: SerializableSupplier,
}

impl<T> SDiff {
	const serialVersionUID: i64 = 1;

	fn new(field_name: &String, left_supplier: &SerializableSupplier, right_supplier: &SerializableSupplier, r#type: &Class) -> SDiff {
		let mut self_ = SDiff {
			base: Diff::new(field_name, r#type),
			left_supplier: null,
			right_supplier: null,
		};

		self_.leftSupplier = Objects::requireNonNull(left_supplier);
		self_.rightSupplier = Objects::requireNonNull(right_supplier);
		self_
	}

	pub fn get_left(&self) -> T {
		return self.left_supplier.get();
	}

	pub fn get_right(&self) -> T {
		return self.right_supplier.get();
	}
}

impl<T> java::util::Map::Entry for SDiff<T> {}

impl<T> Comparable for SDiff<T> {}

impl<T> Serializable for SDiff<T> {}

/// Private interface while we still have to support serialization.
/// @param <T> the type of results supplied by this supplier.
trait SerializableSupplier: Supplier, Serializable<T> {}