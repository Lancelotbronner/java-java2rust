use java::lang::reflect::AccessibleObject;
use java::lang::reflect::Field;
use java::lang::reflect::Modifier;
use java::util::ArrayList;
use java::util::Collection;
use java::util::HashSet;
use java::util::List;
use java::util::Set;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::class_utils::ClassUtils;
use crate::org::apache::commons::lang3::tuple::pair::Pair;

/// Assists in implementing {@link Object#equals(Object)} methods.
/// <p>This class provides methods to build a good equals method for any
/// class. It follows rules laid out in
/// <a href="https://www.oracle.com/java/technologies/effectivejava.html">Effective Java</a>
/// , by Joshua Bloch. In particular the rule for comparing {@code doubles},
/// {@code floats}, and arrays can be tricky. Also, making sure that
/// {@code equals()} and {@code hashCode()} are consistent can be
/// difficult.</p>
/// <p>Two Objects that compare as equals must generate the same hash code,
/// but two Objects with the same hash code do not have to be equal.</p>
/// <p>All relevant fields should be included in the calculation of equals.
/// Derived fields may be ignored. In particular, any field used in
/// generating a hash code must be used in the equals method, and vice
/// versa.</p>
/// <p>Typical use for the code is as follows:</p>
/// <pre>
/// public boolean equals(Object obj) {
/// if (obj == null) { return false; }
/// if (obj == this) { return true; }
/// if (obj.getClass() != getClass()) {
/// return false;
/// }
/// MyClass rhs = (MyClass) obj;
/// return new EqualsBuilder()
/// .appendSuper(super.equals(obj))
/// .append(field1, rhs.field1)
/// .append(field2, rhs.field2)
/// .append(field3, rhs.field3)
/// .isEquals();
/// }
/// </pre>
/// <p>Alternatively, there is a method that uses reflection to determine
/// the fields to test. Because these fields are usually private, the method,
/// {@code reflectionEquals}, uses {@code AccessibleObject.setAccessible} to
/// change the visibility of the fields. This will fail under a security
/// manager, unless the appropriate permissions are set up correctly. It is
/// also slower than testing explicitly.  Non-primitive fields are compared using
/// {@code equals()}.</p>
/// <p>A typical invocation for this method would look like:</p>
/// <pre>
/// public boolean equals(Object obj) {
/// return EqualsBuilder.reflectionEquals(this, obj);
/// }
/// </pre>
/// <p>The {@link EqualsExclude} annotation can be used to exclude fields from being
/// used by the {@code reflectionEquals} methods.</p>
/// @since 1.0
pub struct EqualsBuilder {
	is_equals: bool,
	test_transients: bool,
	test_recursive: bool,
	bypass_reflection_classes: java::util::List,
	reflect_up_to_class: java::lang::Class,
	exclude_fields: &[java::lang::String],
}

impl EqualsBuilder {
	/*
	     * NOTE: we cannot store the actual objects in a HashSet, as that would use the very hashCode()
	     * we are in the process of calculating.
	     *
	     * So we generate a one-to-one mapping from the original object to a new object.
	     *
	     * Now HashSet uses equals() to determine if two elements with the same hash code really
	     * are equal, so we also need to ensure that the replacement objects are only equal
	     * if the original objects are identical.
	     *
	     * The original implementation (2.4 and before) used the System.identityHashCode()
	     * method - however this is not guaranteed to generate unique ids (e.g. LANG-459)
	     *
	     * We now use the IDKey helper class (adapted from org.apache.axis.utils.IDKey)
	     * to disambiguate the duplicate ids.
	     */
	/// Converters value pair into a register pair.
	/// @param lhs {@code this} object
	/// @param rhs the other object
	/// @return the pair
	fn get_register_pair(lhs: &java::lang::Object, rhs: &java::lang::Object) -> crate::org::apache::commons::lang3::tuple::pair::Pair {
		return Pair::of(IDKey::new(lhs), IDKey::new(rhs));
	}

	/// Gets the registry of object pairs being traversed by the reflection
	/// methods in the current thread.
	/// @return Set the registry of objects being traversed
	/// @since 3.0
	fn get_registry() -> java::util::Set {
		return crate::org::apache::commons::lang3::builder::equals_builder::REGISTRY.get();
	}

	/// Tests whether the registry contains the given object pair.
	/// <p>
	/// Used by the reflection methods to avoid infinite loops.
	/// Objects might be swapped therefore a check is needed if the object pair
	/// is registered in given or swapped order.
	/// </p>
	/// @param lhs {@code this} object to lookup in registry
	/// @param rhs the other object to lookup on registry
	/// @return boolean {@code true} if the registry contains the given object.
	/// @since 3.0
	fn is_registered(lhs: &java::lang::Object, rhs: &java::lang::Object) -> bool {
		/* final */ let registry: Set = crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder::get_registry();
		/* final */ let pair: Pair<IDKey, IDKey> = crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder::get_register_pair(lhs, rhs);
		/* final */ let swapped_pair: Pair<IDKey, IDKey> = Pair::of(&pair.get_right(), &pair.get_left());
		return registry != null && (registry.contains(pair) || registry.contains(swapped_pair));
	}

	/// This method uses reflection to determine if the two {@link Object}s
	/// are equal.
	/// <p>It uses {@code AccessibleObject.setAccessible} to gain access to private
	/// fields. This means that it will throw a security exception if run under
	/// a security manager, if the permissions are not set up correctly. It is also
	/// not as efficient as testing explicitly. Non-primitive fields are compared using
	/// {@code equals()}.</p>
	/// <p>If the TestTransients parameter is set to {@code true}, transient
	/// members will be tested, otherwise they are ignored, as they are likely
	/// derived fields, and not part of the value of the {@link Object}.</p>
	/// <p>Static fields will not be tested. Superclass fields will be included.</p>
	/// @param lhs  {@code this} object
	/// @param rhs  the other object
	/// @param testTransients  whether to include transient fields
	/// @return {@code true} if the two Objects have tested equals.
	/// @see EqualsExclude
	pub fn reflection_equals(lhs: &java::lang::Object, rhs: &java::lang::Object, test_transients: bool) -> bool {
		return crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder::reflection_equals(lhs, rhs, test_transients, null);
	}

	/// This method uses reflection to determine if the two {@link Object}s
	/// are equal.
	/// <p>It uses {@code AccessibleObject.setAccessible} to gain access to private
	/// fields. This means that it will throw a security exception if run under
	/// a security manager, if the permissions are not set up correctly. It is also
	/// not as efficient as testing explicitly. Non-primitive fields are compared using
	/// {@code equals()}.</p>
	/// <p>If the testTransients parameter is set to {@code true}, transient
	/// members will be tested, otherwise they are ignored, as they are likely
	/// derived fields, and not part of the value of the {@link Object}.</p>
	/// <p>Static fields will not be included. Superclass fields will be appended
	/// up to and including the specified superclass. A null superclass is treated
	/// as java.lang.Object.</p>
	/// <p>If the testRecursive parameter is set to {@code true}, non primitive
	/// (and non primitive wrapper) field types will be compared by
	/// {@link EqualsBuilder} recursively instead of invoking their
	/// {@code equals()} method. Leading to a deep reflection equals test.
	/// @param lhs  {@code this} object
	/// @param rhs  the other object
	/// @param testTransients  whether to include transient fields
	/// @param reflectUpToClass  the superclass to reflect up to (inclusive),
	/// may be {@code null}
	/// @param testRecursive  whether to call reflection equals on non-primitive
	/// fields recursively.
	/// @param excludeFields  array of field names to exclude from testing
	/// @return {@code true} if the two Objects have tested equals.
	/// @see EqualsExclude
	/// @since 3.6
	pub fn reflection_equals(lhs: &java::lang::Object, rhs: &java::lang::Object, test_transients: bool, reflect_up_to_class: &java::lang::Class, test_recursive: bool, exclude_fields: &[java::lang::String]) -> bool {
		if lhs == rhs {
			return true;
		}
		if lhs == null || rhs == null {
			return false;
		}
		// @formatter:off
		return EqualsBuilder::new().set_exclude_fields(exclude_fields).set_reflect_up_to_class(reflect_up_to_class).set_test_transients(test_transients).set_test_recursive(test_recursive).reflection_append(lhs, rhs).is_equals();
	// @formatter:on
	}

	/// This method uses reflection to determine if the two {@link Object}s
	/// are equal.
	/// <p>It uses {@code AccessibleObject.setAccessible} to gain access to private
	/// fields. This means that it will throw a security exception if run under
	/// a security manager, if the permissions are not set up correctly. It is also
	/// not as efficient as testing explicitly. Non-primitive fields are compared using
	/// {@code equals()}.</p>
	/// <p>If the testTransients parameter is set to {@code true}, transient
	/// members will be tested, otherwise they are ignored, as they are likely
	/// derived fields, and not part of the value of the {@link Object}.</p>
	/// <p>Static fields will not be included. Superclass fields will be appended
	/// up to and including the specified superclass. A null superclass is treated
	/// as java.lang.Object.</p>
	/// @param lhs  {@code this} object
	/// @param rhs  the other object
	/// @param testTransients  whether to include transient fields
	/// @param reflectUpToClass  the superclass to reflect up to (inclusive),
	/// may be {@code null}
	/// @param excludeFields  array of field names to exclude from testing
	/// @return {@code true} if the two Objects have tested equals.
	/// @see EqualsExclude
	/// @since 2.0
	pub fn reflection_equals(lhs: &java::lang::Object, rhs: &java::lang::Object, test_transients: bool, reflect_up_to_class: &java::lang::Class, exclude_fields: &[java::lang::String]) -> bool {
		return crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder::reflection_equals(lhs, rhs, test_transients, reflect_up_to_class, false, exclude_fields);
	}

	/// This method uses reflection to determine if the two {@link Object}s
	/// are equal.
	/// <p>It uses {@code AccessibleObject.setAccessible} to gain access to private
	/// fields. This means that it will throw a security exception if run under
	/// a security manager, if the permissions are not set up correctly. It is also
	/// not as efficient as testing explicitly. Non-primitive fields are compared using
	/// {@code equals()}.</p>
	/// <p>Transient members will be not be tested, as they are likely derived
	/// fields, and not part of the value of the Object.</p>
	/// <p>Static fields will not be tested. Superclass fields will be included.</p>
	/// @param lhs  {@code this} object
	/// @param rhs  the other object
	/// @param excludeFields  Collection of String field names to exclude from testing
	/// @return {@code true} if the two Objects have tested equals.
	/// @see EqualsExclude
	pub fn reflection_equals(lhs: &java::lang::Object, rhs: &java::lang::Object, exclude_fields: &java::util::Collection) -> bool {
		return crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder::reflection_equals(lhs, rhs, &ReflectionToStringBuilder::to_no_null_string_array(exclude_fields));
	}

	/// This method uses reflection to determine if the two {@link Object}s
	/// are equal.
	/// <p>It uses {@code AccessibleObject.setAccessible} to gain access to private
	/// fields. This means that it will throw a security exception if run under
	/// a security manager, if the permissions are not set up correctly. It is also
	/// not as efficient as testing explicitly. Non-primitive fields are compared using
	/// {@code equals()}.</p>
	/// <p>Transient members will be not be tested, as they are likely derived
	/// fields, and not part of the value of the Object.</p>
	/// <p>Static fields will not be tested. Superclass fields will be included.</p>
	/// @param lhs  {@code this} object
	/// @param rhs  the other object
	/// @param excludeFields  array of field names to exclude from testing
	/// @return {@code true} if the two Objects have tested equals.
	/// @see EqualsExclude
	pub fn reflection_equals(lhs: &java::lang::Object, rhs: &java::lang::Object, exclude_fields: &[java::lang::String]) -> bool {
		return crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder::reflection_equals(lhs, rhs, false, null, exclude_fields);
	}

	/// Registers the given object pair.
	/// Used by the reflection methods to avoid infinite loops.
	/// @param lhs {@code this} object to register
	/// @param rhs the other object to register
	fn register(lhs: &java::lang::Object, rhs: &java::lang::Object) {
		crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder::get_registry().add(&crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder::get_register_pair(lhs, rhs));
	}

	/// Unregisters the given object pair.
	/// <p>
	/// Used by the reflection methods to avoid infinite loops.
	/// </p>
	/// @param lhs {@code this} object to unregister
	/// @param rhs the other object to unregister
	/// @since 3.0
	fn unregister(lhs: &java::lang::Object, rhs: &java::lang::Object) {
		/* final */ let registry: Set = crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder::get_registry();
		registry.remove(&crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder::get_register_pair(lhs, rhs));
		if registry.isEmpty() {
			crate::org::apache::commons::lang3::builder::equals_builder::REGISTRY.remove();
		}
	}

	pub fn new() -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		let mut self_ = EqualsBuilder {
			is_equals: true,
			test_transients: false,
			test_recursive: false,
			bypass_reflection_classes: null,
			reflect_up_to_class: null,
			exclude_fields: null,
		};

		// set up default classes to bypass reflection for
		self_.bypass_reflection_classes = ArrayList::new(1);
		//hashCode field being lazy but not transient
		self_.bypass_reflection_classes.add(java::lang::class_of::<String>());
		self_
	}

	/// Test if two {@code booleans}s are equal.
	/// @param lhs  the left-hand side {@code boolean}
	/// @param rhs  the right-hand side {@code boolean}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: bool, rhs: bool) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if !self.is_equals {
			return self;
		}
		self.is_equals = lhs == rhs;
		return self;
	}

	/// Deep comparison of array of {@code boolean}. Length and all
	/// values are compared.
	/// <p>The method {@link #append(boolean, boolean)} is used.</p>
	/// @param lhs  the left-hand side {@code boolean[]}
	/// @param rhs  the right-hand side {@code boolean[]}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[bool], rhs: &[bool]) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if !self.is_equals {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null || rhs == null {
			self.set_equals(false);
			return self;
		}
		if lhs.length != rhs.length {
			self.set_equals(false);
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.is_equals {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Test if two {@code byte}s are equal.
	/// @param lhs  the left-hand side {@code byte}
	/// @param rhs  the right-hand side {@code byte}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: i8, rhs: i8) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if self.is_equals {
			self.is_equals = lhs == rhs;
		}
		return self;
	}

	/// Deep comparison of array of {@code byte}. Length and all
	/// values are compared.
	/// <p>The method {@link #append(byte, byte)} is used.</p>
	/// @param lhs  the left-hand side {@code byte[]}
	/// @param rhs  the right-hand side {@code byte[]}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[i8], rhs: &[i8]) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if !self.is_equals {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null || rhs == null {
			self.set_equals(false);
			return self;
		}
		if lhs.length != rhs.length {
			self.set_equals(false);
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.is_equals {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Test if two {@code char}s are equal.
	/// @param lhs  the left-hand side {@code char}
	/// @param rhs  the right-hand side {@code char}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: u16, rhs: u16) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if self.is_equals {
			self.is_equals = lhs == rhs;
		}
		return self;
	}

	/// Deep comparison of array of {@code char}. Length and all
	/// values are compared.
	/// <p>The method {@link #append(char, char)} is used.</p>
	/// @param lhs  the left-hand side {@code char[]}
	/// @param rhs  the right-hand side {@code char[]}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[u16], rhs: &[u16]) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if !self.is_equals {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null || rhs == null {
			self.set_equals(false);
			return self;
		}
		if lhs.length != rhs.length {
			self.set_equals(false);
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.is_equals {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Test if two {@code double}s are equal by testing that the
	/// pattern of bits returned by {@code doubleToLong} are equal.
	/// <p>This handles NaNs, Infinities, and {@code -0.0}.</p>
	/// <p>It is compatible with the hash code generated by
	/// {@link HashCodeBuilder}.</p>
	/// @param lhs  the left-hand side {@code double}
	/// @param rhs  the right-hand side {@code double}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: f64, rhs: f64) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if self.is_equals {
			return self.append(&Double::doubleToLongBits(lhs), &Double::doubleToLongBits(rhs));
		}
		return self;
	}

	/// Deep comparison of array of {@code double}. Length and all
	/// values are compared.
	/// <p>The method {@link #append(double, double)} is used.</p>
	/// @param lhs  the left-hand side {@code double[]}
	/// @param rhs  the right-hand side {@code double[]}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[f64], rhs: &[f64]) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if !self.is_equals {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null || rhs == null {
			self.set_equals(false);
			return self;
		}
		if lhs.length != rhs.length {
			self.set_equals(false);
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.is_equals {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Test if two {@code float}s are equal by testing that the
	/// pattern of bits returned by doubleToLong are equal.
	/// <p>This handles NaNs, Infinities, and {@code -0.0}.</p>
	/// <p>It is compatible with the hash code generated by
	/// {@link HashCodeBuilder}.</p>
	/// @param lhs  the left-hand side {@code float}
	/// @param rhs  the right-hand side {@code float}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: f32, rhs: f32) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if self.is_equals {
			return self.append(&Float::floatToIntBits(lhs), &Float::floatToIntBits(rhs));
		}
		return self;
	}

	/// Deep comparison of array of {@code float}. Length and all
	/// values are compared.
	/// <p>The method {@link #append(float, float)} is used.</p>
	/// @param lhs  the left-hand side {@code float[]}
	/// @param rhs  the right-hand side {@code float[]}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[f32], rhs: &[f32]) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if !self.is_equals {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null || rhs == null {
			self.set_equals(false);
			return self;
		}
		if lhs.length != rhs.length {
			self.set_equals(false);
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.is_equals {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Test if two {@code int}s are equal.
	/// @param lhs  the left-hand side {@code int}
	/// @param rhs  the right-hand side {@code int}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: i32, rhs: i32) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if self.is_equals {
			self.is_equals = lhs == rhs;
		}
		return self;
	}

	/// Deep comparison of array of {@code int}. Length and all
	/// values are compared.
	/// <p>The method {@link #append(int, int)} is used.</p>
	/// @param lhs  the left-hand side {@code int[]}
	/// @param rhs  the right-hand side {@code int[]}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[i32], rhs: &[i32]) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if !self.is_equals {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null || rhs == null {
			self.set_equals(false);
			return self;
		}
		if lhs.length != rhs.length {
			self.set_equals(false);
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.is_equals {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Test if two {@code long}s are equal.
	/// @param lhs
	/// the left-hand side {@code long}
	/// @param rhs
	/// the right-hand side {@code long}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: i64, rhs: i64) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if self.is_equals {
			self.is_equals = lhs == rhs;
		}
		return self;
	}

	/// Deep comparison of array of {@code long}. Length and all
	/// values are compared.
	/// <p>The method {@link #append(long, long)} is used.</p>
	/// @param lhs  the left-hand side {@code long[]}
	/// @param rhs  the right-hand side {@code long[]}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[i64], rhs: &[i64]) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if !self.is_equals {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null || rhs == null {
			self.set_equals(false);
			return self;
		}
		if lhs.length != rhs.length {
			self.set_equals(false);
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.is_equals {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Test if two {@link Object}s are equal using either
	/// #{@link #reflectionAppend(Object, Object)}, if object are non
	/// primitives (or wrapper of primitives) or if field {@code testRecursive}
	/// is set to {@code false}. Otherwise, using their
	/// {@code equals} method.
	/// @param lhs  the left-hand side object
	/// @param rhs  the right-hand side object
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &java::lang::Object, rhs: &java::lang::Object) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if !self.is_equals {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null || rhs == null {
			self.set_equals(false);
			return self;
		}
		/* final */ let lhs_class: Class = lhs.getClass();
		if lhs_class.isArray() {
			// factor out array case in order to keep method small enough
			// to be inlined
			self.append_array(lhs, rhs);
		} else // The simple case, not an array, just test the element
		if self.test_recursive && !ClassUtils::is_primitive_or_wrapper(lhs_class) {
			self.reflection_append(lhs, rhs);
		} else {
			self.is_equals = lhs.equals(rhs);
		}
		return self;
	}

	/// Performs a deep comparison of two {@link Object} arrays.
	/// <p>This also will be called for the top level of
	/// multi-dimensional, ragged, and multi-typed arrays.</p>
	/// <p>Note that this method does not compare the type of the arrays; it only
	/// compares the contents.</p>
	/// @param lhs  the left-hand side {@code Object[]}
	/// @param rhs  the right-hand side {@code Object[]}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[java::lang::Object], rhs: &[java::lang::Object]) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if !self.is_equals {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null || rhs == null {
			self.set_equals(false);
			return self;
		}
		if lhs.length != rhs.length {
			self.set_equals(false);
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.is_equals {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Test if two {@code short}s are equal.
	/// @param lhs  the left-hand side {@code short}
	/// @param rhs  the right-hand side {@code short}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: i16, rhs: i16) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if self.is_equals {
			self.is_equals = lhs == rhs;
		}
		return self;
	}

	/// Deep comparison of array of {@code short}. Length and all
	/// values are compared.
	/// <p>The method {@link #append(short, short)} is used.</p>
	/// @param lhs  the left-hand side {@code short[]}
	/// @param rhs  the right-hand side {@code short[]}
	/// @return {@code this} instance.
	pub fn append(&mut self, lhs: &[i16], rhs: &[i16]) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if !self.is_equals {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null || rhs == null {
			self.set_equals(false);
			return self;
		}
		if lhs.length != rhs.length {
			self.set_equals(false);
			return self;
		}
		{
			let mut i: i32 = 0;
			while i < lhs.length && self.is_equals {
				self.append(lhs[i], rhs[i]);
				i += 1;
			}
		}
		return self;
	}

	/// Test if an {@link Object} is equal to an array.
	/// @param lhs  the left-hand side object, an array
	/// @param rhs  the right-hand side object
	fn append_array(&mut self, lhs: &java::lang::Object, rhs: &java::lang::Object) {
		// This handles multidimensional arrays of the same depth
		if lhs.getClass() != rhs.getClass() {
			self.set_equals(false);
		} else if java::lang::instance_of::<[i64; _]>(lhs) {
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
			// Not an array of primitives
			self.append(lhs as [Object; _], rhs as [Object; _]);
		}
	}

	/// Adds the result of {@code super.equals()} to this builder.
	/// @param superEquals  the result of calling {@code super.equals()}
	/// @return {@code this} instance.
	/// @since 2.0
	pub fn append_super(&mut self, super_equals: bool) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if !self.is_equals {
			return self;
		}
		self.is_equals = super_equals;
		return self;
	}

	/// Returns {@code true} if the fields that have been checked
	/// are all equal.
	/// @return {@code true} if all of the fields that have been checked
	/// are equal, {@code false} otherwise.
	/// @since 3.0
	pub fn build(&self) -> java::lang::Boolean {
		return Boolean::valueOf(&self.is_equals());
	}

	/// Returns {@code true} if the fields that have been checked
	/// are all equal.
	/// @return boolean
	pub fn is_equals(&self) -> bool {
		return self.is_equals;
	}

	/// Tests if two {@code objects} by using reflection.
	/// <p>It uses {@code AccessibleObject.setAccessible} to gain access to private
	/// fields. This means that it will throw a security exception if run under
	/// a security manager, if the permissions are not set up correctly. It is also
	/// not as efficient as testing explicitly. Non-primitive fields are compared using
	/// {@code equals()}.</p>
	/// <p>If the testTransients field is set to {@code true}, transient
	/// members will be tested, otherwise they are ignored, as they are likely
	/// derived fields, and not part of the value of the {@link Object}.</p>
	/// <p>Static fields will not be included. Superclass fields will be appended
	/// up to and including the specified superclass in field {@code reflectUpToClass}.
	/// A null superclass is treated as java.lang.Object.</p>
	/// <p>Field names listed in field {@code excludeFields} will be ignored.</p>
	/// <p>If either class of the compared objects is contained in
	/// {@code bypassReflectionClasses}, both objects are compared by calling
	/// the equals method of the left-hand side object with the right-hand side object as an argument.</p>
	/// @param lhs  the left-hand side object
	/// @param rhs  the right-hand side object
	/// @return {@code this} instance.
	pub fn reflection_append(&mut self, lhs: &java::lang::Object, rhs: &java::lang::Object) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		if !self.is_equals {
			return self;
		}
		if lhs == rhs {
			return self;
		}
		if lhs == null || rhs == null {
			self.is_equals = false;
			return self;
		}
		// Find the leaf class since there may be transients in the leaf
		// class or in classes between the leaf and root.
		// If we are not testing transients or a subclass has no ivars,
		// then a subclass can test equals to a superclass.
		/* final */ let lhs_class: Class = lhs.getClass();
		/* final */ let rhs_class: Class = rhs.getClass();
		let mut test_class: Class;
		if lhs_class.isInstance(rhs) {
			test_class = lhs_class;
			if !rhs_class.isInstance(lhs) {
				// rhsClass is a subclass of lhsClass
				test_class = rhs_class;
			}
		} else if rhs_class.isInstance(lhs) {
			test_class = rhs_class;
			if !lhs_class.isInstance(rhs) {
				// lhsClass is a subclass of rhsClass
				test_class = lhs_class;
			}
		} else {
			// The two classes are not related.
			self.is_equals = false;
			return self;
		}
		let r0 = 'try0: {
			if test_class.isArray() {
				self.append(lhs, rhs);
			} else //If either class is being excluded, call normal object equals method on lhsClass.
			if self.bypass_reflection_classes != null && (self.bypass_reflection_classes.contains(lhs_class) || self.bypass_reflection_classes.contains(rhs_class)) {
				self.is_equals = lhs.equals(rhs);
			} else {
				self.reflection_append(lhs, rhs, test_class);
				while test_class.getSuperclass() != null && test_class != self.reflect_up_to_class {
					test_class = test_class.getSuperclass();
					self.reflection_append(lhs, rhs, test_class);
				}
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IllegalArgumentException>(e) => {
				// In this case, we tried to test a subclass vs. a superclass and
				// the subclass has ivars or the ivars are transient and
				// we are testing transients.
				// If a subclass has ivars that we are trying to test them, we get an
				// exception and we know that the objects are not equal.
				self.is_equals = false;
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return self;
	}

	/// Appends the fields and values defined by the given object of the
	/// given Class.
	/// @param lhs  the left-hand side object
	/// @param rhs  the right-hand side object
	/// @param clazz  the class to append details of
	fn reflection_append(&mut self, lhs: &java::lang::Object, rhs: &java::lang::Object, clazz: &java::lang::Class) /* thrown(java.lang.IllegalArgumentException) */ {
		if crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder::is_registered(lhs, rhs) {
			return;
		}
		let r0 = 'try0: {
			crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder::register(lhs, rhs);
			/* final */ let fields: [Field; _] = clazz.getDeclaredFields();
			AccessibleObject::setAccessible(fields, true);
			{
				let mut i: i32 = 0;
				while i < fields.length && self.is_equals {
					/* final */ let field: Field = fields[i];
					if !ArrayUtils::contains(self.exclude_fields, &field.getName()) && !field.getName().contains("$") && (self.test_transients || !Modifier::isTransient(&field.getModifiers())) && !Modifier::isStatic(&field.getModifiers()) && !field.isAnnotationPresent(java::lang::class_of::<EqualsExclude>()) {
						self.append(&match Reflection::get_unchecked(field, lhs) {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						}, &match Reflection::get_unchecked(field, rhs) {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						});
					}
					i += 1;
				}
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) => (),
			Ok(_) => (),
		}
		crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder::unregister(lhs, rhs);

	}

	/// Reset the EqualsBuilder so you can use the same object again.
	/// @since 2.5
	pub fn reset(&mut self) {
		self.is_equals = true;
	}

	/// Sets {@link Class}es whose instances should be compared by calling their {@code equals}
	/// although being in recursive mode. So the fields of these classes will not be compared recursively by reflection.
	/// <p>Here you should name classes having non-transient fields which are cache fields being set lazily.<br>
	/// Prominent example being {@link String} class with its hash code cache field. Due to the importance
	/// of the {@link String} class, it is included in the default bypasses classes. Usually, if you use
	/// your own set of classes here, remember to include {@link String} class, too.</p>
	/// @param bypassReflectionClasses  classes to bypass reflection test
	/// @return {@code this} instance.
	/// @see #setTestRecursive(boolean)
	/// @since 3.8
	pub fn set_bypass_reflection_classes(&mut self, bypass_reflection_classes: &java::util::List) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		self.bypassReflectionClasses = bypass_reflection_classes;
		return self;
	}

	/// Sets the {@code isEquals} value.
	/// @param isEquals The value to set.
	/// @since 2.1
	fn set_equals(&mut self, is_equals: bool) {
		self.isEquals = is_equals;
	}

	/// Sets field names to be excluded by reflection tests.
	/// @param excludeFields the fields to exclude
	/// @return {@code this} instance.
	/// @since 3.6
	pub fn set_exclude_fields(&mut self, exclude_fields: &[java::lang::String]) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		self.excludeFields = exclude_fields;
		return self;
	}

	/// Sets the superclass to reflect up to at reflective tests.
	/// @param reflectUpToClass the super class to reflect up to
	/// @return {@code this} instance.
	/// @since 3.6
	pub fn set_reflect_up_to_class(&mut self, reflect_up_to_class: &java::lang::Class) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		self.reflectUpToClass = reflect_up_to_class;
		return self;
	}

	/// Sets whether to test fields recursively, instead of using their equals method, when reflectively comparing objects.
	/// String objects, which cache a hash value, are automatically excluded from recursive testing.
	/// You may specify other exceptions by calling {@link #setBypassReflectionClasses(List)}.
	/// @param testRecursive whether to do a recursive test
	/// @return {@code this} instance.
	/// @see #setBypassReflectionClasses(List)
	/// @since 3.6
	pub fn set_test_recursive(&mut self, test_recursive: bool) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		self.testRecursive = test_recursive;
		return self;
	}

	/// Sets whether to include transient fields when reflectively comparing objects.
	/// @param testTransients whether to test transient fields
	/// @return {@code this} instance.
	/// @since 3.6
	pub fn set_test_transients(&mut self, test_transients: bool) -> crate::org::apache::commons::lang3::builder::equals_builder::EqualsBuilder {
		self.testTransients = test_transients;
		return self;
	}
}

impl crate::org::apache::commons::lang3::builder::builder::Builder for EqualsBuilder {}

static REGISTRY: java::lang::ThreadLocal = ThreadLocal::withInitial(HashSet::new);