use java::io::Serializable;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::List;
use java::util::Objects;
use java::util::function::Supplier;
use crate::org::apache::commons::lang3::ArrayUtils;
use crate::org::apache::commons::lang3::ObjectUtils;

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
	diffs: Vec<org::apache::commons::lang3::builder::diff::Diff>,
	equals: bool,
	left: T,
	right: T,
	style: org::apache::commons::lang3::builder::to_string_style::ToStringStyle,
	to_string_format: String,
}

impl<T> DiffBuilder {
	static TO_STRING_FORMAT: String = "%s differs from %s";

	/// Constructs a new {@link Builder}.
	/// @param <T> type of the left and right object.
	/// @return a new {@link Builder}.
	/// @since 3.15.0
	pub fn builder<T>() -> org::apache::commons::lang3::builder::diff_builder::Builder {
		return Builder::new();
	}

	pub fn new(left: T, right: T, style: &org::apache::commons::lang3::builder::to_string_style::ToStringStyle) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		this(left, right, style, true);
	}

	pub fn new(left: T, right: T, style: &org::apache::commons::lang3::builder::to_string_style::ToStringStyle, test_objects_equals: bool) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		this(left, right, style, test_objects_equals, self.TO_STRING_FORMAT);
	}

	fn new(left: T, right: T, style: &org::apache::commons::lang3::builder::to_string_style::ToStringStyle, test_objects_equals: bool, to_string_format: String) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		self.left = Objects::requireNonNull(left, "left");
		self.right = Objects::requireNonNull(right, "right");
		self.diffs = ArrayList::new();
		self.toStringFormat = to_string_format;
		self.style = if style != null { style } else { ToStringStyle::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::DEFAULT_STYLE };
		// Don't compare any fields if objects equal
		self.equals = test_objects_equals && Objects::equals(left, right);
	}

	fn add<F>(&self, field_name: String, left: &org::apache::commons::lang3::builder::diff_builder::SerializableSupplier, right: &org::apache::commons::lang3::builder::diff_builder::SerializableSupplier, type_: &/* Java */ java::lang::Class /**/) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		self.diffs.add(SDiff::new(field_name, left, right, type_));
		return self;
	}

	/// Tests if two {@code boolean}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code boolean}.
	/// @param rhs       the right-hand side {@code boolean}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: bool, rhs: bool) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || lhs == rhs { self } else { self.add(field_name, || Boolean::valueOf(lhs), || Boolean::valueOf(rhs), bool.class) };
	}

	/// Tests if two {@code boolean[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code boolean[]}.
	/// @param rhs       the right-hand side {@code boolean[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: &[bool], rhs: &[bool]) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils::to_object(rhs), [bool; _].class) };
	}

	/// Tests if two {@code byte}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code byte}.
	/// @param rhs       the right-hand side {@code byte}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: i8, rhs: i8) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || lhs == rhs { self } else { self.add(field_name, || Byte::valueOf(lhs), || Byte::valueOf(rhs), i8.class) };
	}

	/// Tests if two {@code byte[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code byte[]}.
	/// @param rhs       the right-hand side {@code byte[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: &[i8], rhs: &[i8]) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils::to_object(rhs), [i8; _].class) };
	}

	/// Tests if two {@code char}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code char}.
	/// @param rhs       the right-hand side {@code char}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: u16, rhs: u16) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || lhs == rhs { self } else { self.add(field_name, || Character::valueOf(lhs), || Character::valueOf(rhs), u16.class) };
	}

	/// Tests if two {@code char[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code char[]}.
	/// @param rhs       the right-hand side {@code char[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: &[u16], rhs: &[u16]) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils::to_object(rhs), [u16; _].class) };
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
	pub fn append(&self, field_name: String, diff_result: &org::apache::commons::lang3::builder::diff_result::DiffResult) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		Objects::requireNonNull(diff_result, "diffResult");
		if self.equals {
			return self;
		}
		diff_result.get_diffs().forEach(|diff| self.append(format!("{field_name}.{a0 = diff.get_field_name()}"), &diff.get_left(), &diff.get_right()));
		return self;
	}

	/// Tests if two {@code double}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code double}.
	/// @param rhs       the right-hand side {@code double}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: f64, rhs: f64) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || Double::doubleToLongBits(lhs) == Double::doubleToLongBits(rhs) { self } else { self.add(field_name, || Double::valueOf(lhs), || Double::valueOf(rhs), f64.class) };
	}

	/// Tests if two {@code double[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code double[]}.
	/// @param rhs       the right-hand side {@code double[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: &[f64], rhs: &[f64]) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils::to_object(rhs), [f64; _].class) };
	}

	/// Test if two {@code float}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code float}.
	/// @param rhs       the right-hand side {@code float}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: f32, rhs: f32) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || Float::floatToIntBits(lhs) == Float::floatToIntBits(rhs) { self } else { self.add(field_name, || Float::valueOf(lhs), || Float::valueOf(rhs), f32.class) };
	}

	/// Tests if two {@code float[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code float[]}.
	/// @param rhs       the right-hand side {@code float[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: &[f32], rhs: &[f32]) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || Arrays.equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils::to_object(rhs), [f32; _].class) };
	}

	/// Tests if two {@code int}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code int}.
	/// @param rhs       the right-hand side {@code int}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: i32, rhs: i32) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || lhs == rhs { self } else { self.add(field_name, || Integer::valueOf(lhs), || Integer::valueOf(rhs), i32.class) };
	}

	/// Tests if two {@code int[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code int[]}.
	/// @param rhs       the right-hand side {@code int[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: &[i32], rhs: &[i32]) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || Arrays.equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils.to_object(lhs), || ArrayUtils::to_object(rhs), [i32; _].class) };
	}

	/// Tests if two {@code long}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code long}.
	/// @param rhs       the right-hand side {@code long}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: i64, rhs: i64) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || lhs == rhs { self } else { self.add(field_name, || Long::valueOf(lhs), || Long::valueOf(rhs), i64.class) };
	}

	/// Tests if two {@code long[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code long[]}.
	/// @param rhs       the right-hand side {@code long[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: &[i64], rhs: &[i64]) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils.to_object(lhs), || ArrayUtils.to_object(rhs), [i64; _].class) };
	}

	/// Tests if two {@link Objects}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@link Object}.
	/// @param rhs       the right-hand side {@link Object}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: (), rhs: ()) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		if self.equals || lhs == rhs {
			return self;
		}
		// rhs cannot be null, as lhs != rhs
		/* final */ let test: () = if lhs != null { lhs } else { rhs };
		if ObjectUtils::is_array(test) {
			if test instanceof [bool; _] {
				return self.append(field_name, lhs as [bool; _], rhs as [bool; _]);
			}
			if test instanceof [i8; _] {
				return self.append(field_name, lhs as [i8; _], rhs as [i8; _]);
			}
			if test instanceof [char; _] {
				return self.append(field_name, lhs as [char; _], rhs as [char; _]);
			}
			if test instanceof [f64; _] {
				return self.append(field_name, lhs as [f64; _], rhs as [f64; _]);
			}
			if test instanceof [f32; _] {
				return self.append(field_name, lhs as [f32; _], rhs as [f32; _]);
			}
			if test instanceof [i32; _] {
				return self.append(field_name, lhs as [i32; _], rhs as [i32; _]);
			}
			if test instanceof [i64; _] {
				return self.append(field_name, lhs as [i64; _], rhs as [i64; _]);
			}
			if test instanceof [i16; _] {
				return self.append(field_name, lhs as [i16; _], rhs as [i16; _]);
			}
			return self.append(field_name, lhs as [(); _], rhs as [(); _]);
		}
		// Not array type
		return if Objects::equals(lhs, rhs) { self } else { self.add(field_name, || lhs, || rhs, ().class) };
	}

	/// Tests if two {@code Object[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code Object[]}.
	/// @param rhs       the right-hand side {@code Object[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: &[()], rhs: &[()]) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || lhs, || rhs, [(); _].class) };
	}

	/// Tests if two {@code short}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code short}.
	/// @param rhs       the right-hand side {@code short}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: i16, rhs: i16) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || lhs == rhs { self } else { self.add(field_name, || Short::valueOf(lhs), || Short::valueOf(rhs), i16.class) };
	}

	/// Tests if two {@code short[]}s are equal.
	/// @param fieldName the field name.
	/// @param lhs       the left-hand side {@code short[]}.
	/// @param rhs       the right-hand side {@code short[]}.
	/// @return {@code this} instance.
	/// @throws NullPointerException if field name is {@code null}.
	pub fn append(&self, field_name: String, lhs: &[i16], rhs: &[i16]) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils.to_object(lhs), || ArrayUtils.to_object(rhs), [i16; _].class) };
	}

	/// Builds a {@link DiffResult} based on the differences appended to this builder.
	/// @return a {@link DiffResult} containing the differences between the two objects.
	pub fn build(&self) -> org::apache::commons::lang3::builder::diff_result::DiffResult {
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

impl<T> org::apache::commons::lang3::builder::builder::Builder for DiffBuilder<T> {}

/// Constructs a new instance.
/// @param <T> type of the left and right object.
/// @since 3.15.0
pub struct Builder<T> {
	left: T,
	right: T,
	style: org::apache::commons::lang3::builder::to_string_style::ToStringStyle,
	test_objects_equals: bool = true,
	to_string_format: String = TO_STRING_FORMAT,
}

impl<T> Builder {
	pub fn new() -> org::apache::commons::lang3::builder::diff_builder::Builder {// empty
	}

	/// Builds a new configured {@link DiffBuilder}.
	/// @return a new configured {@link DiffBuilder}.
	pub fn build(&self) -> org::apache::commons::lang3::builder::diff_builder::DiffBuilder {
		return DiffBuilder::new(self.left, self.right, self.style, self.test_objects_equals, self.to_string_format);
	}

	/// Sets the left object.
	/// @param left the left object.
	/// @return {@code this} instance.
	pub fn set_left(&mut self, left: T) -> org::apache::commons::lang3::builder::diff_builder::Builder {
		self.left = left;
		return self;
	}

	/// Sets the right object.
	/// @param right the left object.
	/// @return {@code this} instance.
	pub fn set_right(&mut self, right: T) -> org::apache::commons::lang3::builder::diff_builder::Builder {
		self.right = right;
		return self;
	}

	/// Sets the style will to use when outputting the objects, {@code null} uses the default.
	/// @param style the style to use when outputting the objects, {@code null} uses the default.
	/// @return {@code this} instance.
	pub fn set_style(&mut self, style: &org::apache::commons::lang3::builder::to_string_style::ToStringStyle) -> org::apache::commons::lang3::builder::diff_builder::Builder {
		self.style = if style != null { style } else { ToStringStyle::org::apache::commons::lang3::builder::to_string_style::ToStringStyle::DEFAULT_STYLE };
		return self;
	}

	/// Sets whether to test if left and right are the same or equal. All of the append(fieldName, left, right) methods will abort without creating a field
	/// {@link Diff} if the trivially equal test is enabled and returns true. The result of this test is never changed throughout the life of this
	/// {@link DiffBuilder}.
	/// @param testObjectsEquals If true, this will test if lhs and rhs are the same or equal. All of the append(fieldName, left, right) methods will abort
	/// without creating a field {@link Diff} if the trivially equal test is enabled and returns true. The result of this test is
	/// never changed throughout the life of this {@link DiffBuilder}.
	/// @return {@code this} instance.
	pub fn set_test_objects_equals(&mut self, test_objects_equals: bool) -> org::apache::commons::lang3::builder::diff_builder::Builder {
		self.testObjectsEquals = test_objects_equals;
		return self;
	}

	/// Sets the two-argument format string for {@link String#format(String, Object...)}, for example {@code "%s differs from %s"}.
	/// @param toStringFormat {@code null} uses the default.
	/// @return {@code this} instance.
	pub fn set_to_string_format(&mut self, to_string_format: String) -> org::apache::commons::lang3::builder::diff_builder::Builder {
		self.toStringFormat = if to_string_format != null { to_string_format } else { TO_STRING_FORMAT };
		return self;
	}
}

struct SDiff<T> {
	type_: /* Java */ java::lang::reflect::Type /**/,
	field_name: String,
	left_supplier: org::apache::commons::lang3::builder::diff_builder::SerializableSupplier,
	right_supplier: org::apache::commons::lang3::builder::diff_builder::SerializableSupplier,
}

impl<T> SDiff {
	static serialVersionUID: i64 = 1;

	fn new(field_name: String, left_supplier: &org::apache::commons::lang3::builder::diff_builder::SerializableSupplier, right_supplier: &org::apache::commons::lang3::builder::diff_builder::SerializableSupplier, type_: &/* Java */ java::lang::Class /**/) -> org::apache::commons::lang3::builder::diff_builder::SDiff {
		super(field_name, type_);
		self.leftSupplier = Objects::requireNonNull(left_supplier);
		self.rightSupplier = Objects::requireNonNull(right_supplier);
	}

	pub fn get_left(&self) -> T {
		return self.left_supplier.get();
	}

	pub fn get_right(&self) -> T {
		return self.right_supplier.get();
	}
}

impl<T> /* Java */ java::util::Map::Entry /**/ for SDiff<T> {}

impl<T> /* Java */ java::lang::Comparable /**/ for SDiff<T> {}

impl<T> /* Java */ java::io::Serializable /**/ for SDiff<T> {}

/// Private interface while we still have to support serialization.
/// @param <T> the type of results supplied by this supplier.
trait SerializableSupplier: Supplier, Serializable<T> {}