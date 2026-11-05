use java::lang::reflect::AccessibleObject;
use java::lang::reflect::Field;
use java::lang::reflect::Modifier;
use java::util::Collection;
use java::util::Comparator;
use java::util::Objects;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::object_utils::ObjectUtils;

/// Assists in implementing {@link Comparable#compareTo(Object)} methods.
/// <p>It is consistent with {@code equals(Object)} and
/// {@code hashCode()} built with {@link EqualsBuilder} and
/// {@link HashCodeBuilder}.</p>
/// <p>Two Objects that compare equal using {@code equals(Object)} should normally
/// also compare equal using {@code compareTo(Object)}.</p>
/// <p>All relevant fields should be included in the calculation of the
/// comparison. Derived fields may be ignored. The same fields, in the same
/// order, should be used in both {@code compareTo(Object)} and
/// {@code equals(Object)}.</p>
/// <p>To use this class write code as follows:</p>
/// <pre>
/// public class MyClass {
/// String field1;
/// int field2;
/// boolean field3;
/// ...
/// public int compareTo(Object o) {
/// MyClass myClass = (MyClass) o;
/// return new CompareToBuilder()
/// .appendSuper(super.compareTo(o)
/// .append(this.field1, myClass.field1)
/// .append(this.field2, myClass.field2)
/// .append(this.field3, myClass.field3)
/// .toComparison();
/// }
/// }
/// </pre>
/// <p>Values are compared in the order they are appended to the builder. If any comparison returns
/// a non-zero result, then that value will be the result returned by {@code toComparison()} and all
/// subsequent comparisons are skipped.</p>
/// <p>Alternatively, there are {@link #reflectionCompare(Object, Object) reflectionCompare} methods that use
/// reflection to determine the fields to append. Because fields can be private,
/// {@code reflectionCompare} uses {@link java.lang.reflect.AccessibleObject#setAccessible(boolean)} to
/// bypass normal access control checks. This will fail under a security manager,
/// unless the appropriate permissions are set up correctly. It is also
/// slower than appending explicitly.</p>
/// <p>A typical implementation of {@code compareTo(Object)} using
/// {@code reflectionCompare} looks like:</p>
/// <pre>
/// public int compareTo(Object o) {
/// return CompareToBuilder.reflectionCompare(this, o);
/// }
/// </pre>
/// <p>The reflective methods compare object fields in the order returned by
/// {@link Class#getDeclaredFields()}. The fields of the class are compared first, followed by those
/// of its parent classes (in order from the bottom to the top of the class hierarchy).</p>
/// @see Comparable
/// @see Object#equals(Object)
/// @see Object#hashCode()
/// @see EqualsBuilder
/// @see HashCodeBuilder
/// @since 1.0
pub struct CompareToBuilder {
	comparison: i32,
}

impl CompareToBuilder {
	/// Appends to {@code builder} the comparison of {@code lhs}
	/// to {@code rhs} using the fields defined in {@code clazz}.
	/// @param lhs  left-hand side object
	/// @param rhs  right-hand side object
	/// @param clazz  {@link Class} that defines fields to be compared
	/// @param builder  {@link CompareToBuilder} to append to
	/// @param useTransients  whether to compare transient fields
	/// @param excludeFields  fields to exclude
	fn reflection_append(lhs: &java::lang::Object, rhs: &java::lang::Object, clazz: &java::lang::Class, builder: &crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder, use_transients: bool, exclude_fields: &[java::lang::String]) /* thrown(java.lang.IllegalArgumentException) */ {
		/* final */ let fields: [Field; _] = clazz.getDeclaredFields();
		AccessibleObject::setAccessible(fields, true);
		{
			let mut i: i32 = 0;
			while i < fields.length && builder.comparison == 0 {
				/* final */ let field: Field = fields[i];
				if !ArrayUtils::contains(exclude_fields, &field.getName()) && !field.getName().contains("$") && (use_transients || !Modifier::isTransient(&field.getModifiers())) && !Modifier::isStatic(&field.getModifiers()) {
					// IllegalAccessException can't happen. Would get a Security exception instead.
					// Throw a runtime exception in case the impossible happens.
					builder.append(&Reflection::get_unchecked(field, lhs)?, &Reflection::get_unchecked(field, rhs)?);
				}
				i += 1;
			}
		}
	}

	/// Compares two {@link Object}s via reflection.
	/// <p>Fields can be private, thus {@code AccessibleObject.setAccessible}
	/// is used to bypass normal access control checks. This will fail under a
	/// security manager unless the appropriate permissions are set.</p>
	/// <ul>
	/// <li>Static fields will not be compared</li>
	/// <li>Transient members will be not be compared, as they are likely derived
	/// fields</li>
	/// <li>Superclass fields will be compared</li>
	/// </ul>
	/// <p>If both {@code lhs} and {@code rhs} are {@code null},
	/// they are considered equal.</p>
	/// @param lhs  left-hand side object
	/// @param rhs  right-hand side object
	/// @return a negative integer, zero, or a positive integer as {@code lhs}
	/// is less than, equal to, or greater than {@code rhs}
	/// @throws NullPointerException  if either (but not both) parameters are
	/// {@code null}
	/// @throws ClassCastException  if {@code rhs} is not assignment-compatible
	/// with {@code lhs}
	pub fn reflection_compare(lhs: &java::lang::Object, rhs: &java::lang::Object) -> i32 {
		return crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder::reflection_compare(lhs, rhs, false, null)?;
	}

	/// Compares two {@link Object}s via reflection.
	/// <p>Fields can be private, thus {@code AccessibleObject.setAccessible}
	/// is used to bypass normal access control checks. This will fail under a
	/// security manager unless the appropriate permissions are set.</p>
	/// <ul>
	/// <li>Static fields will not be compared</li>
	/// <li>If {@code compareTransients} is {@code true},
	/// compares transient members.  Otherwise ignores them, as they
	/// are likely derived fields.</li>
	/// <li>Superclass fields will be compared</li>
	/// </ul>
	/// <p>If both {@code lhs} and {@code rhs} are {@code null},
	/// they are considered equal.</p>
	/// @param lhs  left-hand side object
	/// @param rhs  right-hand side object
	/// @param compareTransients  whether to compare transient fields
	/// @return a negative integer, zero, or a positive integer as {@code lhs}
	/// is less than, equal to, or greater than {@code rhs}
	/// @throws NullPointerException  if either {@code lhs} or {@code rhs}
	/// (but not both) is {@code null}
	/// @throws ClassCastException  if {@code rhs} is not assignment-compatible
	/// with {@code lhs}
	pub fn reflection_compare(lhs: &java::lang::Object, rhs: &java::lang::Object, compare_transients: bool) -> i32 {
		return crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder::reflection_compare(lhs, rhs, compare_transients, null)?;
	}

	/// Compares two {@link Object}s via reflection.
	/// <p>Fields can be private, thus {@code AccessibleObject.setAccessible}
	/// is used to bypass normal access control checks. This will fail under a
	/// security manager unless the appropriate permissions are set.</p>
	/// <ul>
	/// <li>Static fields will not be compared</li>
	/// <li>If the {@code compareTransients} is {@code true},
	/// compares transient members.  Otherwise ignores them, as they
	/// are likely derived fields.</li>
	/// <li>Compares superclass fields up to and including {@code reflectUpToClass}.
	/// If {@code reflectUpToClass} is {@code null}, compares all superclass fields.</li>
	/// </ul>
	/// <p>If both {@code lhs} and {@code rhs} are {@code null},
	/// they are considered equal.</p>
	/// @param lhs  left-hand side object
	/// @param rhs  right-hand side object
	/// @param compareTransients  whether to compare transient fields
	/// @param reflectUpToClass  last superclass for which fields are compared
	/// @param excludeFields  fields to exclude
	/// @return a negative integer, zero, or a positive integer as {@code lhs}
	/// is less than, equal to, or greater than {@code rhs}
	/// @throws NullPointerException  if either {@code lhs} or {@code rhs}
	/// (but not both) is {@code null}
	/// @throws ClassCastException  if {@code rhs} is not assignment-compatible
	/// with {@code lhs}
	/// @since 2.2 (2.0 as {@code reflectionCompare(Object, Object, boolean, Class)})
	pub fn reflection_compare(lhs: &java::lang::Object, rhs: &java::lang::Object, compare_transients: bool, reflect_up_to_class: &java::lang::Class, exclude_fields: &[java::lang::String]) -> i32 {
		if lhs == rhs {
			return 0;
		}
		Objects::requireNonNull(lhs, "lhs");
		Objects::requireNonNull(rhs, "rhs");
		let mut lhs_clazz: Class = lhs.getClass();
		if !lhs_clazz.isInstance(rhs) {
			return Err(ClassCastException::new());
		}
		/* final */ let compare_to_builder: CompareToBuilder = CompareToBuilder::new();
		crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder::reflection_append(lhs, rhs, lhs_clazz, compare_to_builder, compare_transients, exclude_fields)?;
		while lhs_clazz.getSuperclass() != null && lhs_clazz != reflect_up_to_class {
			lhs_clazz = lhs_clazz.getSuperclass();
			crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder::reflection_append(lhs, rhs, lhs_clazz, compare_to_builder, compare_transients, exclude_fields)?;
		}
		return compare_to_builder.to_comparison();
	}

	/// Compares two {@link Object}s via reflection.
	/// <p>Fields can be private, thus {@code AccessibleObject.setAccessible}
	/// is used to bypass normal access control checks. This will fail under a
	/// security manager unless the appropriate permissions are set.</p>
	/// <ul>
	/// <li>Static fields will not be compared</li>
	/// <li>If {@code compareTransients} is {@code true},
	/// compares transient members.  Otherwise ignores them, as they
	/// are likely derived fields.</li>
	/// <li>Superclass fields will be compared</li>
	/// </ul>
	/// <p>If both {@code lhs} and {@code rhs} are {@code null},
	/// they are considered equal.</p>
	/// @param lhs  left-hand side object
	/// @param rhs  right-hand side object
	/// @param excludeFields  Collection of String fields to exclude
	/// @return a negative integer, zero, or a positive integer as {@code lhs}
	/// is less than, equal to, or greater than {@code rhs}
	/// @throws NullPointerException  if either {@code lhs} or {@code rhs}
	/// (but not both) is {@code null}
	/// @throws ClassCastException  if {@code rhs} is not assignment-compatible
	/// with {@code lhs}
	/// @since 2.2
	pub fn reflection_compare(lhs: &java::lang::Object, rhs: &java::lang::Object, exclude_fields: &java::util::Collection) -> i32 {
		return crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder::reflection_compare(lhs, rhs, &ReflectionToStringBuilder::to_no_null_string_array(exclude_fields));
	}

	/// Compares two {@link Object}s via reflection.
	/// <p>Fields can be private, thus {@code AccessibleObject.setAccessible}
	/// is used to bypass normal access control checks. This will fail under a
	/// security manager unless the appropriate permissions are set.</p>
	/// <ul>
	/// <li>Static fields will not be compared</li>
	/// <li>If {@code compareTransients} is {@code true},
	/// compares transient members.  Otherwise ignores them, as they
	/// are likely derived fields.</li>
	/// <li>Superclass fields will be compared</li>
	/// </ul>
	/// <p>If both {@code lhs} and {@code rhs} are {@code null},
	/// they are considered equal.</p>
	/// @param lhs  left-hand side object
	/// @param rhs  right-hand side object
	/// @param excludeFields  array of fields to exclude
	/// @return a negative integer, zero, or a positive integer as {@code lhs}
	/// is less than, equal to, or greater than {@code rhs}
	/// @throws NullPointerException  if either {@code lhs} or {@code rhs}
	/// (but not both) is {@code null}
	/// @throws ClassCastException  if {@code rhs} is not assignment-compatible
	/// with {@code lhs}
	/// @since 2.2
	pub fn reflection_compare(lhs: &java::lang::Object, rhs: &java::lang::Object, exclude_fields: &[java::lang::String]) -> i32 {
		return crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder::reflection_compare(lhs, rhs, false, null, exclude_fields)?;
	}

	pub fn new() -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		let mut self_ = CompareToBuilder {
			comparison: 0,
		};

		self_.comparison = 0;
		self_
	}

	/// Appends to the {@code builder} the comparison of
	/// two {@code booleans}s.
	/// @param lhs  left-hand side value
	/// @param rhs  right-hand side value
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: bool, rhs: bool) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs {
			self.comparison = 1;
		} else {
			self.comparison = -1;
		}
		return self;
	}

	/// Appends to the {@code builder} the deep comparison of
	/// two {@code boolean} arrays.
	/// <ol>
	/// <li>Check if arrays are the same using {@code ==}</li>
	/// <li>Check if for {@code null}, {@code null} is less than non-{@code null}</li>
	/// <li>Check array length, a shorter length array is less than a longer length array</li>
	/// <li>Check array contents element by element using {@link #append(boolean, boolean)}</li>
	/// </ol>
	/// @param lhs  left-hand side array
	/// @param rhs  right-hand side array
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[bool], rhs: &[bool]) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null {
			self.comparison = -1;
			return self;
		}
		if rhs == null {
			self.comparison = 1;
			return self;
		}
		if lhs.length != rhs.length {
			self.comparison = if lhs.length < rhs.length { -1 } else { 1 };
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.comparison == 0 {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Appends to the {@code builder} the comparison of
	/// two {@code byte}s.
	/// @param lhs  left-hand side value
	/// @param rhs  right-hand side value
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: i8, rhs: i8) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		self.comparison = Byte::compare(lhs, rhs);
		return self;
	}

	/// Appends to the {@code builder} the deep comparison of
	/// two {@code byte} arrays.
	/// <ol>
	/// <li>Check if arrays are the same using {@code ==}</li>
	/// <li>Check if for {@code null}, {@code null} is less than non-{@code null}</li>
	/// <li>Check array length, a shorter length array is less than a longer length array</li>
	/// <li>Check array contents element by element using {@link #append(byte, byte)}</li>
	/// </ol>
	/// @param lhs  left-hand side array
	/// @param rhs  right-hand side array
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[i8], rhs: &[i8]) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null {
			self.comparison = -1;
			return self;
		}
		if rhs == null {
			self.comparison = 1;
			return self;
		}
		if lhs.length != rhs.length {
			self.comparison = if lhs.length < rhs.length { -1 } else { 1 };
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.comparison == 0 {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Appends to the {@code builder} the comparison of
	/// two {@code char}s.
	/// @param lhs  left-hand side value
	/// @param rhs  right-hand side value
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: u16, rhs: u16) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		self.comparison = Character::compare(lhs, rhs);
		return self;
	}

	/// Appends to the {@code builder} the deep comparison of
	/// two {@code char} arrays.
	/// <ol>
	/// <li>Check if arrays are the same using {@code ==}</li>
	/// <li>Check if for {@code null}, {@code null} is less than non-{@code null}</li>
	/// <li>Check array length, a shorter length array is less than a longer length array</li>
	/// <li>Check array contents element by element using {@link #append(char, char)}</li>
	/// </ol>
	/// @param lhs  left-hand side array
	/// @param rhs  right-hand side array
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[u16], rhs: &[u16]) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null {
			self.comparison = -1;
			return self;
		}
		if rhs == null {
			self.comparison = 1;
			return self;
		}
		if lhs.length != rhs.length {
			self.comparison = if lhs.length < rhs.length { -1 } else { 1 };
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.comparison == 0 {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Appends to the {@code builder} the comparison of
	/// two {@code double}s.
	/// <p>This handles NaNs, Infinities, and {@code -0.0}.</p>
	/// <p>It is compatible with the hash code generated by
	/// {@link HashCodeBuilder}.</p>
	/// @param lhs  left-hand side value
	/// @param rhs  right-hand side value
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: f64, rhs: f64) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		self.comparison = Double::compare(lhs, rhs);
		return self;
	}

	/// Appends to the {@code builder} the deep comparison of
	/// two {@code double} arrays.
	/// <ol>
	/// <li>Check if arrays are the same using {@code ==}</li>
	/// <li>Check if for {@code null}, {@code null} is less than non-{@code null}</li>
	/// <li>Check array length, a shorter length array is less than a longer length array</li>
	/// <li>Check array contents element by element using {@link #append(double, double)}</li>
	/// </ol>
	/// @param lhs  left-hand side array
	/// @param rhs  right-hand side array
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[f64], rhs: &[f64]) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null {
			self.comparison = -1;
			return self;
		}
		if rhs == null {
			self.comparison = 1;
			return self;
		}
		if lhs.length != rhs.length {
			self.comparison = if lhs.length < rhs.length { -1 } else { 1 };
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.comparison == 0 {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Appends to the {@code builder} the comparison of
	/// two {@code float}s.
	/// <p>This handles NaNs, Infinities, and {@code -0.0}.</p>
	/// <p>It is compatible with the hash code generated by
	/// {@link HashCodeBuilder}.</p>
	/// @param lhs  left-hand side value
	/// @param rhs  right-hand side value
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: f32, rhs: f32) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		self.comparison = Float::compare(lhs, rhs);
		return self;
	}

	/// Appends to the {@code builder} the deep comparison of
	/// two {@code float} arrays.
	/// <ol>
	/// <li>Check if arrays are the same using {@code ==}</li>
	/// <li>Check if for {@code null}, {@code null} is less than non-{@code null}</li>
	/// <li>Check array length, a shorter length array is less than a longer length array</li>
	/// <li>Check array contents element by element using {@link #append(float, float)}</li>
	/// </ol>
	/// @param lhs  left-hand side array
	/// @param rhs  right-hand side array
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[f32], rhs: &[f32]) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null {
			self.comparison = -1;
			return self;
		}
		if rhs == null {
			self.comparison = 1;
			return self;
		}
		if lhs.length != rhs.length {
			self.comparison = if lhs.length < rhs.length { -1 } else { 1 };
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.comparison == 0 {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Appends to the {@code builder} the comparison of
	/// two {@code int}s.
	/// @param lhs  left-hand side value
	/// @param rhs  right-hand side value
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: i32, rhs: i32) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		self.comparison = Integer::compare(lhs, rhs);
		return self;
	}

	/// Appends to the {@code builder} the deep comparison of
	/// two {@code int} arrays.
	/// <ol>
	/// <li>Check if arrays are the same using {@code ==}</li>
	/// <li>Check if for {@code null}, {@code null} is less than non-{@code null}</li>
	/// <li>Check array length, a shorter length array is less than a longer length array</li>
	/// <li>Check array contents element by element using {@link #append(int, int)}</li>
	/// </ol>
	/// @param lhs  left-hand side array
	/// @param rhs  right-hand side array
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[i32], rhs: &[i32]) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null {
			self.comparison = -1;
			return self;
		}
		if rhs == null {
			self.comparison = 1;
			return self;
		}
		if lhs.length != rhs.length {
			self.comparison = if lhs.length < rhs.length { -1 } else { 1 };
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.comparison == 0 {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Appends to the {@code builder} the comparison of
	/// two {@code long}s.
	/// @param lhs  left-hand side value
	/// @param rhs  right-hand side value
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: i64, rhs: i64) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		self.comparison = Long::compare(lhs, rhs);
		return self;
	}

	/// Appends to the {@code builder} the deep comparison of
	/// two {@code long} arrays.
	/// <ol>
	/// <li>Check if arrays are the same using {@code ==}</li>
	/// <li>Check if for {@code null}, {@code null} is less than non-{@code null}</li>
	/// <li>Check array length, a shorter length array is less than a longer length array</li>
	/// <li>Check array contents element by element using {@link #append(long, long)}</li>
	/// </ol>
	/// @param lhs  left-hand side array
	/// @param rhs  right-hand side array
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[i64], rhs: &[i64]) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null {
			self.comparison = -1;
			return self;
		}
		if rhs == null {
			self.comparison = 1;
			return self;
		}
		if lhs.length != rhs.length {
			self.comparison = if lhs.length < rhs.length { -1 } else { 1 };
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.comparison == 0 {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Appends to the {@code builder} the comparison of
	/// two {@link Object}s.
	/// <ol>
	/// <li>Check if {@code lhs == rhs}</li>
	/// <li>Check if either {@code lhs} or {@code rhs} is {@code null},
	/// a {@code null} object is less than a non-{@code null} object</li>
	/// <li>Check the object contents</li>
	/// </ol>
	/// <p>{@code lhs} must either be an array or implement {@link Comparable}.</p>
	/// @param lhs  left-hand side object
	/// @param rhs  right-hand side object
	/// @return {@code this} instance.
	/// @throws ClassCastException  if {@code rhs} is not assignment-compatible
	/// with {@code lhs}
	pub fn append(&mut self, lhs: &java::lang::Object, rhs: &java::lang::Object) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		return self.append(lhs, rhs, null);
	}

	/// Appends to the {@code builder} the comparison of
	/// two {@link Object}s.
	/// <ol>
	/// <li>Check if {@code lhs == rhs}</li>
	/// <li>Check if either {@code lhs} or {@code rhs} is {@code null},
	/// a {@code null} object is less than a non-{@code null} object</li>
	/// <li>Check the object contents</li>
	/// </ol>
	/// <p>If {@code lhs} is an array, array comparison methods will be used.
	/// Otherwise {@code comparator} will be used to compare the objects.
	/// If {@code comparator} is {@code null}, {@code lhs} must
	/// implement {@link Comparable} instead.</p>
	/// @param lhs  left-hand side object
	/// @param rhs  right-hand side object
	/// @param comparator  {@link Comparator} used to compare the objects,
	/// {@code null} means treat lhs as {@link Comparable}
	/// @return {@code this} instance.
	/// @throws ClassCastException  if {@code rhs} is not assignment-compatible
	/// with {@code lhs}
	/// @since 2.0
	pub fn append(&mut self, lhs: &java::lang::Object, rhs: &java::lang::Object, comparator: &java::util::Comparator) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null {
			self.comparison = -1;
			return self;
		}
		if rhs == null {
			self.comparison = 1;
			return self;
		}
		if ObjectUtils::is_array(lhs) {
			// factor out array case in order to keep method small enough to be inlined
			self.append_array(lhs, rhs, comparator);
		} else // the simple case, not an array, just test the element
		if comparator == null {
			/* final */ let comparable: Comparable = lhs as Comparable;
			self.comparison = comparable.compareTo(rhs);
		} else {
			/* final */ let comparator2: Comparator = comparator as Comparator;
			self.comparison = comparator2.compare(lhs, rhs);
		}
		return self;
	}

	/// Appends to the {@code builder} the deep comparison of
	/// two {@link Object} arrays.
	/// <ol>
	/// <li>Check if arrays are the same using {@code ==}</li>
	/// <li>Check if for {@code null}, {@code null} is less than non-{@code null}</li>
	/// <li>Check array length, a short length array is less than a long length array</li>
	/// <li>Check array contents element by element using {@link #append(Object, Object, Comparator)}</li>
	/// </ol>
	/// <p>This method will also will be called for the top level of multi-dimensional,
	/// ragged, and multi-typed arrays.</p>
	/// @param lhs  left-hand side array
	/// @param rhs  right-hand side array
	/// @return {@code this} instance.
	/// @throws ClassCastException  if {@code rhs} is not assignment-compatible
	/// with {@code lhs}
	pub fn append(&mut self, lhs: &[java::lang::Object], rhs: &[java::lang::Object]) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		return self.append(lhs, rhs, null);
	}

	/// Appends to the {@code builder} the deep comparison of
	/// two {@link Object} arrays.
	/// <ol>
	/// <li>Check if arrays are the same using {@code ==}</li>
	/// <li>Check if for {@code null}, {@code null} is less than non-{@code null}</li>
	/// <li>Check array length, a short length array is less than a long length array</li>
	/// <li>Check array contents element by element using {@link #append(Object, Object, Comparator)}</li>
	/// </ol>
	/// <p>This method will also will be called for the top level of multi-dimensional,
	/// ragged, and multi-typed arrays.</p>
	/// @param lhs  left-hand side array
	/// @param rhs  right-hand side array
	/// @param comparator  {@link Comparator} to use to compare the array elements,
	/// {@code null} means to treat {@code lhs} elements as {@link Comparable}.
	/// @return {@code this} instance.
	/// @throws ClassCastException  if {@code rhs} is not assignment-compatible
	/// with {@code lhs}
	/// @since 2.0
	pub fn append(&mut self, lhs: &[java::lang::Object], rhs: &[java::lang::Object], comparator: &java::util::Comparator) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null {
			self.comparison = -1;
			return self;
		}
		if rhs == null {
			self.comparison = 1;
			return self;
		}
		if lhs.length != rhs.length {
			self.comparison = if lhs.length < rhs.length { -1 } else { 1 };
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.comparison == 0 {
				self.append(lhs[i], rhs[i], comparator);
				i += 1;
			}
		}
		return self;
	}

	/// Appends to the {@code builder} the comparison of
	/// two {@code short}s.
	/// @param lhs  left-hand side value
	/// @param rhs  right-hand side value
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: i16, rhs: i16) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		self.comparison = Short::compare(lhs, rhs);
		return self;
	}

	/// Appends to the {@code builder} the deep comparison of
	/// two {@code short} arrays.
	/// <ol>
	/// <li>Check if arrays are the same using {@code ==}</li>
	/// <li>Check if for {@code null}, {@code null} is less than non-{@code null}</li>
	/// <li>Check array length, a shorter length array is less than a longer length array</li>
	/// <li>Check array contents element by element using {@link #append(short, short)}</li>
	/// </ol>
	/// @param lhs  left-hand side array
	/// @param rhs  right-hand side array
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[i16], rhs: &[i16]) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null {
			self.comparison = -1;
			return self;
		}
		if rhs == null {
			self.comparison = 1;
			return self;
		}
		if lhs.length != rhs.length {
			self.comparison = if lhs.length < rhs.length { -1 } else { 1 };
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.comparison == 0 {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	fn append_array(&mut self, lhs: &java::lang::Object, rhs: &java::lang::Object, comparator: &java::util::Comparator) {
		// throws a ClassCastException if rhs is not the correct array type
		if java::lang::instance_of::<[i64; _]>(lhs) {
			self.append(lhs as [i64; _], rhs as [i64; _]);
		} else if java::lang::instance_of::<[i32; _]>(lhs) {
			self.append(lhs as [i32; _], rhs as [i32; _]);
		} else if java::lang::instance_of::<[i16; _]>(lhs) {
			self.append(lhs as [i16; _], rhs as [i16; _]);
		} else if java::lang::instance_of::<[char; _]>(lhs) {
			self.append(lhs as [char; _], rhs as [char; _]);
		} else if java::lang::instance_of::<[i8; _]>(lhs) {
			self.append(lhs as [i8; _], rhs as [i8; _]);
		} else if java::lang::instance_of::<[f64; _]>(lhs) {
			self.append(lhs as [f64; _], rhs as [f64; _]);
		} else if java::lang::instance_of::<[f32; _]>(lhs) {
			self.append(lhs as [f32; _], rhs as [f32; _]);
		} else if java::lang::instance_of::<[bool; _]>(lhs) {
			self.append(lhs as [bool; _], rhs as [bool; _]);
		} else {
			// not an array of primitives
			// throws a ClassCastException if rhs is not an array
			self.append(lhs as [Object; _], rhs as [Object; _], comparator);
		}
	}

	/// Appends to the {@code builder} the {@code compareTo(Object)}
	/// result of the superclass.
	/// @param superCompareTo  result of calling {@code super.compareTo(Object)}
	/// @return {@code this} instance.
	/// @since 2.0
	pub fn append_super(&mut self, super_compare_to: i32) -> crate::org::apache::commons::lang3::builder::compare_to_builder::CompareToBuilder {
		if self.comparison != 0 {
			return self;
		}
		self.comparison = super_compare_to;
		return self;
	}

	/// Returns a negative Integer, a positive Integer, or zero as
	/// the {@code builder} has judged the "left-hand" side
	/// as less than, greater than, or equal to the "right-hand"
	/// side.
	/// @return final comparison result as an Integer
	/// @see #toComparison()
	/// @since 3.0
	pub fn build(&self) -> java::lang::Integer {
		return Integer::valueOf(&self.to_comparison());
	}

	/// Returns a negative integer, a positive integer, or zero as
	/// the {@code builder} has judged the "left-hand" side
	/// as less than, greater than, or equal to the "right-hand"
	/// side.
	/// @return final comparison result
	/// @see #build()
	pub fn to_comparison(&self) -> i32 {
		return self.comparison;
	}
}

impl crate::org::apache::commons::lang3::builder::builder::Builder for CompareToBuilder {}