use java::lang::reflect::AccessibleObject;
use java::lang::reflect::Field;
use java::lang::reflect::Modifier;
use java::util::Collection;
use java::util::Comparator;
use java::util::HashSet;
use java::util::Objects;
use java::util::Set;
use crate::org::apache::commons::lang3::array_sorter::ArraySorter;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::object_utils::ObjectUtils;
use crate::org::apache::commons::lang3::validate::Validate;

/// Assists in implementing {@link Object#hashCode()} methods.
/// <p>
/// This class enables a good {@code hashCode} method to be built for any class. It follows the rules laid out in
/// the book <a href="https://www.oracle.com/technetwork/java/effectivejava-136174.html">Effective Java</a> by Joshua Bloch. Writing a
/// good {@code hashCode} method is actually quite difficult. This class aims to simplify the process.
/// </p>
/// <p>
/// The following is the approach taken. When appending a data field, the current total is multiplied by the
/// multiplier then a relevant value
/// for that data type is added. For example, if the current hashCode is 17, and the multiplier is 37, then
/// appending the integer 45 will create a hash code of 674, namely 17 * 37 + 45.
/// </p>
/// <p>
/// All relevant fields from the object should be included in the {@code hashCode} method. Derived fields may be
/// excluded. In general, any field used in the {@code equals} method must be used in the {@code hashCode}
/// method.
/// </p>
/// <p>
/// To use this class write code as follows:
/// </p>
/// <pre>
/// public class Person {
/// String name;
/// int age;
/// boolean smoker;
/// ...
/// public int hashCode() {
/// // you pick a hard-coded, randomly chosen, non-zero, odd number
/// // ideally different for each class
/// return new HashCodeBuilder(17, 37).
/// append(name).
/// append(age).
/// append(smoker).
/// toHashCode();
/// }
/// }
/// </pre>
/// <p>
/// If required, the superclass {@code hashCode()} can be added using {@link #appendSuper}.
/// </p>
/// <p>
/// Alternatively, there is a method that uses reflection to determine the fields to test. Because these fields are
/// usually private, the method, {@code reflectionHashCode}, uses {@code AccessibleObject.setAccessible}
/// to change the visibility of the fields. This will fail under a security manager, unless the appropriate permissions
/// are set up correctly. It is also slower than testing explicitly.
/// </p>
/// <p>
/// A typical invocation for this method would look like:
/// </p>
/// <pre>
/// public int hashCode() {
/// return HashCodeBuilder.reflectionHashCode(this);
/// }
/// </pre>
/// <p>The {@link HashCodeExclude} annotation can be used to exclude fields from being
/// used by the {@code reflectionHashCode} methods.</p>
/// @since 1.0
pub struct HashCodeBuilder {
	i_constant: i32,
	i_total: i32,
}

impl HashCodeBuilder {
	const DEFAULT_INITIAL_VALUE: i32 = 17;

	const DEFAULT_MULTIPLIER_VALUE: i32 = 37;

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
	/// Gets the registry of objects being traversed by the reflection methods in the current thread.
	/// @return Set the registry of objects being traversed
	/// @since 2.3
	fn get_registry() -> java::util::Set {
		return crate::org::apache::commons::lang3::builder::hash_code_builder::REGISTRY.get();
	}

	/// Tests whether the registry contains the given object. Used by the reflection methods to avoid
	/// infinite loops.
	/// @param value
	/// The object to lookup in the registry.
	/// @return boolean {@code true} if the registry contains the given object.
	/// @since 2.3
	fn is_registered(value: &java::lang::Object) -> bool {
		/* final */ let registry: Set = crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::get_registry();
		return registry != null && registry.contains(IDKey::new(value));
	}

	/// Appends the fields and values defined by the given object of the given {@link Class}.
	/// @param object
	/// the object to append details of
	/// @param clazz
	/// the class to append details of
	/// @param builder
	/// the builder to append to
	/// @param useTransients
	/// whether to use transient fields
	/// @param excludeFields
	/// Collection of String field names to exclude from use in calculation of hash code
	fn reflection_append(object: &java::lang::Object, clazz: &java::lang::Class, builder: &crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder, use_transients: bool, exclude_fields: &[java::lang::String]) /* thrown(java.lang.IllegalArgumentException) */ {
		if crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::is_registered(object) {
			return;
		}
		let r0 = 'try0: {
			crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::register(object);
			// The elements in the returned array are not sorted and are not in any particular order.
			/* final */ let fields: [Field; _] = ArraySorter::sort(&clazz.getDeclaredFields(), &Comparator::comparing(Field::getName));
			AccessibleObject::setAccessible(fields, true);
			for /* final */ field in fields {
				if !ArrayUtils::contains(exclude_fields, &field.getName()) && !field.getName().contains("$") && (use_transients || !Modifier::isTransient(&field.getModifiers())) && !Modifier::isStatic(&field.getModifiers()) && !field.isAnnotationPresent(java::lang::class_of::<HashCodeExclude>()) {
					builder.append(&match Reflection::get_unchecked(field, object) {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					});
				}
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) => (),
			Ok(_) => (),
		}
		crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::unregister(object);

	}

	/// Uses reflection to build a valid hash code from the fields of {@code object}.
	/// <p>
	/// It uses {@code AccessibleObject.setAccessible} to gain access to private fields. This means that it will
	/// throw a security exception if run under a security manager, if the permissions are not set up correctly. It is
	/// also not as efficient as testing explicitly.
	/// </p>
	/// <p>
	/// Transient members will be not be used, as they are likely derived fields, and not part of the value of the
	/// {@link Object}.
	/// </p>
	/// <p>
	/// Static fields will not be tested. Superclass fields will be included.
	/// </p>
	/// <p>
	/// Two randomly chosen, non-zero, odd numbers must be passed in. Ideally these should be different for each class,
	/// however this is not vital. Prime numbers are preferred, especially for the multiplier.
	/// </p>
	/// @param initialNonZeroOddNumber
	/// a non-zero, odd number used as the initial value. This will be the returned
	/// value if no fields are found to include in the hash code
	/// @param multiplierNonZeroOddNumber
	/// a non-zero, odd number used as the multiplier
	/// @param object
	/// the Object to create a {@code hashCode} for
	/// @return int hash code
	/// @throws NullPointerException
	/// if the Object is {@code null}
	/// @throws IllegalArgumentException
	/// if the number is zero or even
	/// @see HashCodeExclude
	pub fn reflection_hash_code(initial_non_zero_odd_number: i32, multiplier_non_zero_odd_number: i32, object: &java::lang::Object) -> i32 {
		return crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::reflection_hash_code(initial_non_zero_odd_number, multiplier_non_zero_odd_number, object, false, null);
	}

	/// Uses reflection to build a valid hash code from the fields of {@code object}.
	/// <p>
	/// It uses {@code AccessibleObject.setAccessible} to gain access to private fields. This means that it will
	/// throw a security exception if run under a security manager, if the permissions are not set up correctly. It is
	/// also not as efficient as testing explicitly.
	/// </p>
	/// <p>
	/// If the TestTransients parameter is set to {@code true}, transient members will be tested, otherwise they
	/// are ignored, as they are likely derived fields, and not part of the value of the {@link Object}.
	/// </p>
	/// <p>
	/// Static fields will not be tested. Superclass fields will be included.
	/// </p>
	/// <p>
	/// Two randomly chosen, non-zero, odd numbers must be passed in. Ideally these should be different for each class,
	/// however this is not vital. Prime numbers are preferred, especially for the multiplier.
	/// </p>
	/// @param initialNonZeroOddNumber
	/// a non-zero, odd number used as the initial value. This will be the returned
	/// value if no fields are found to include in the hash code
	/// @param multiplierNonZeroOddNumber
	/// a non-zero, odd number used as the multiplier
	/// @param object
	/// the Object to create a {@code hashCode} for
	/// @param testTransients
	/// whether to include transient fields
	/// @return int hash code
	/// @throws NullPointerException
	/// if the Object is {@code null}
	/// @throws IllegalArgumentException
	/// if the number is zero or even
	/// @see HashCodeExclude
	pub fn reflection_hash_code(initial_non_zero_odd_number: i32, multiplier_non_zero_odd_number: i32, object: &java::lang::Object, test_transients: bool) -> i32 {
		return crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::reflection_hash_code(initial_non_zero_odd_number, multiplier_non_zero_odd_number, object, test_transients, null);
	}

	/// Uses reflection to build a valid hash code from the fields of {@code object}.
	/// <p>
	/// It uses {@code AccessibleObject.setAccessible} to gain access to private fields. This means that it will
	/// throw a security exception if run under a security manager, if the permissions are not set up correctly. It is
	/// also not as efficient as testing explicitly.
	/// </p>
	/// <p>
	/// If the TestTransients parameter is set to {@code true}, transient members will be tested, otherwise they
	/// are ignored, as they are likely derived fields, and not part of the value of the {@link Object}.
	/// </p>
	/// <p>
	/// Static fields will not be included. Superclass fields will be included up to and including the specified
	/// superclass. A null superclass is treated as java.lang.Object.
	/// </p>
	/// <p>
	/// Two randomly chosen, non-zero, odd numbers must be passed in. Ideally these should be different for each class,
	/// however this is not vital. Prime numbers are preferred, especially for the multiplier.
	/// </p>
	/// @param <T>
	/// the type of the object involved
	/// @param initialNonZeroOddNumber
	/// a non-zero, odd number used as the initial value. This will be the returned
	/// value if no fields are found to include in the hash code
	/// @param multiplierNonZeroOddNumber
	/// a non-zero, odd number used as the multiplier
	/// @param object
	/// the Object to create a {@code hashCode} for
	/// @param testTransients
	/// whether to include transient fields
	/// @param reflectUpToClass
	/// the superclass to reflect up to (inclusive), may be {@code null}
	/// @param excludeFields
	/// array of field names to exclude from use in calculation of hash code
	/// @return int hash code
	/// @throws NullPointerException
	/// if the Object is {@code null}
	/// @throws IllegalArgumentException
	/// if the number is zero or even
	/// @see HashCodeExclude
	/// @since 2.0
	pub fn reflection_hash_code<T>(initial_non_zero_odd_number: i32, multiplier_non_zero_odd_number: i32, object: T, test_transients: bool, reflect_up_to_class: &java::lang::Class, exclude_fields: &[java::lang::String]) -> i32 {
		Objects::requireNonNull(object, "object");
		/* final */ let builder: HashCodeBuilder = HashCodeBuilder::new(initial_non_zero_odd_number, multiplier_non_zero_odd_number);
		let mut clazz: Class = object.getClass();
		crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::reflection_append(object, clazz, builder, test_transients, exclude_fields)?;
		while clazz.getSuperclass() != null && clazz != reflect_up_to_class {
			clazz = clazz.getSuperclass();
			crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::reflection_append(object, clazz, builder, test_transients, exclude_fields)?;
		}
		return builder.to_hash_code();
	}

	/// Uses reflection to build a valid hash code from the fields of {@code object}.
	/// <p>
	/// This constructor uses two hard coded choices for the constants needed to build a hash code.
	/// </p>
	/// <p>
	/// It uses {@code AccessibleObject.setAccessible} to gain access to private fields. This means that it will
	/// throw a security exception if run under a security manager, if the permissions are not set up correctly. It is
	/// also not as efficient as testing explicitly.
	/// </p>
	/// <p>
	/// If the TestTransients parameter is set to {@code true}, transient members will be tested, otherwise they
	/// are ignored, as they are likely derived fields, and not part of the value of the {@link Object}.
	/// </p>
	/// <p>
	/// Static fields will not be tested. Superclass fields will be included. If no fields are found to include
	/// in the hash code, the result of this method will be constant.
	/// </p>
	/// @param object
	/// the Object to create a {@code hashCode} for
	/// @param testTransients
	/// whether to include transient fields
	/// @return int hash code
	/// @throws NullPointerException
	/// if the object is {@code null}
	/// @see HashCodeExclude
	pub fn reflection_hash_code(object: &java::lang::Object, test_transients: bool) -> i32 {
		return crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::reflection_hash_code(crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::DEFAULT_INITIAL_VALUE, crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::DEFAULT_MULTIPLIER_VALUE, object, test_transients, null)?;
	}

	/// Uses reflection to build a valid hash code from the fields of {@code object}.
	/// <p>
	/// This constructor uses two hard coded choices for the constants needed to build a hash code.
	/// </p>
	/// <p>
	/// It uses {@code AccessibleObject.setAccessible} to gain access to private fields. This means that it will
	/// throw a security exception if run under a security manager, if the permissions are not set up correctly. It is
	/// also not as efficient as testing explicitly.
	/// </p>
	/// <p>
	/// Transient members will be not be used, as they are likely derived fields, and not part of the value of the
	/// {@link Object}.
	/// </p>
	/// <p>
	/// Static fields will not be tested. Superclass fields will be included. If no fields are found to include
	/// in the hash code, the result of this method will be constant.
	/// </p>
	/// @param object
	/// the Object to create a {@code hashCode} for
	/// @param excludeFields
	/// Collection of String field names to exclude from use in calculation of hash code
	/// @return int hash code
	/// @throws NullPointerException
	/// if the object is {@code null}
	/// @see HashCodeExclude
	pub fn reflection_hash_code(object: &java::lang::Object, exclude_fields: &java::util::Collection) -> i32 {
		return crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::reflection_hash_code(object, &ReflectionToStringBuilder::to_no_null_string_array(exclude_fields));
	}

	/// Uses reflection to build a valid hash code from the fields of {@code object}.
	/// <p>
	/// This constructor uses two hard coded choices for the constants needed to build a hash code.
	/// </p>
	/// <p>
	/// It uses {@code AccessibleObject.setAccessible} to gain access to private fields. This means that it will
	/// throw a security exception if run under a security manager, if the permissions are not set up correctly. It is
	/// also not as efficient as testing explicitly.
	/// </p>
	/// <p>
	/// Transient members will be not be used, as they are likely derived fields, and not part of the value of the
	/// {@link Object}.
	/// </p>
	/// <p>
	/// Static fields will not be tested. Superclass fields will be included. If no fields are found to include
	/// in the hash code, the result of this method will be constant.
	/// </p>
	/// @param object
	/// the Object to create a {@code hashCode} for
	/// @param excludeFields
	/// array of field names to exclude from use in calculation of hash code
	/// @return int hash code
	/// @throws NullPointerException
	/// if the object is {@code null}
	/// @see HashCodeExclude
	pub fn reflection_hash_code(object: &java::lang::Object, exclude_fields: &[java::lang::String]) -> i32 {
		return crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::reflection_hash_code(crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::DEFAULT_INITIAL_VALUE, crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::DEFAULT_MULTIPLIER_VALUE, object, false, null, exclude_fields)?;
	}

	/// Registers the given object. Used by the reflection methods to avoid infinite loops.
	/// @param value
	/// The object to register.
	fn register(value: &java::lang::Object) {
		crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::get_registry().add(IDKey::new(value));
	}

	/// Unregisters the given object.
	/// <p>
	/// Used by the reflection methods to avoid infinite loops.
	/// </p>
	/// @param value
	/// The object to unregister.
	/// @since 2.3
	fn unregister(value: &java::lang::Object) {
		/* final */ let registry: Set = crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder::get_registry();
		registry.remove(IDKey::new(value));
		if registry.isEmpty() {
			crate::org::apache::commons::lang3::builder::hash_code_builder::REGISTRY.remove();
		}
	}

	pub fn new() -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		let mut self_ = HashCodeBuilder {
			i_constant: 0,
			i_total: 0,
		};

		self_.i_constant = 37;
		self_.i_total = 17;
		self_
	}

	pub fn new(initial_odd_number: i32, multiplier_odd_number: i32) /* thrown(java.lang.IllegalArgumentException) */ -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		let mut self_ = HashCodeBuilder {
			i_constant: 0,
			i_total: 0,
		};

		Validate::is_true(initial_odd_number % 2 != 0, "HashCodeBuilder requires an odd initial value")?;
		Validate::is_true(multiplier_odd_number % 2 != 0, "HashCodeBuilder requires an odd multiplier")?;
		self_.i_constant = multiplier_odd_number;
		self_.i_total = initial_odd_number;
		self_
	}

	/// Append a {@code hashCode} for a {@code boolean}.
	/// <p>
	/// This adds {@code 1} when true, and {@code 0} when false to the {@code hashCode}.
	/// </p>
	/// <p>
	/// This is in contrast to the standard {@link Boolean#hashCode()} handling, which computes
	/// a {@code hashCode} value of {@code 1231} for {@link Boolean} instances
	/// that represent {@code true} or {@code 1237} for {@link Boolean} instances
	/// that represent {@code false}.
	/// </p>
	/// <p>
	/// This is in accordance with the <em>Effective Java</em> design.
	/// </p>
	/// @param value
	/// the boolean to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, value: bool) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		self.i_total = self.i_total * self.i_constant + (if value { 0 } else { 1 });
		return self;
	}

	/// Append a {@code hashCode} for a {@code boolean} array.
	/// @param array
	/// the array to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, array: &[bool]) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		if array == null {
			self.i_total = self.i_total * self.i_constant;
		} else {
			for /* final */ element in array {
				self.append(element);
			}
		}
		return self;
	}

	/// Append a {@code hashCode} for a {@code byte}.
	/// @param value
	/// the byte to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, value: i8) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		self.i_total = self.i_total * self.i_constant + value;
		return self;
	}

	/// Append a {@code hashCode} for a {@code byte} array.
	/// @param array
	/// the array to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, array: &[i8]) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		if array == null {
			self.i_total = self.i_total * self.i_constant;
		} else {
			for /* final */ element in array {
				self.append(element);
			}
		}
		return self;
	}

	/// Append a {@code hashCode} for a {@code char}.
	/// @param value
	/// the char to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, value: u16) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		self.i_total = self.i_total * self.i_constant + value;
		return self;
	}

	/// Append a {@code hashCode} for a {@code char} array.
	/// @param array
	/// the array to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, array: &[u16]) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		if array == null {
			self.i_total = self.i_total * self.i_constant;
		} else {
			for /* final */ element in array {
				self.append(element);
			}
		}
		return self;
	}

	/// Append a {@code hashCode} for a {@code double}.
	/// @param value
	/// the double to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, value: f64) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		return self.append(&Double::doubleToLongBits(value));
	}

	/// Append a {@code hashCode} for a {@code double} array.
	/// @param array
	/// the array to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, array: &[f64]) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		if array == null {
			self.i_total = self.i_total * self.i_constant;
		} else {
			for /* final */ element in array {
				self.append(element);
			}
		}
		return self;
	}

	/// Append a {@code hashCode} for a {@code float}.
	/// @param value
	/// the float to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, value: f32) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		self.i_total = self.i_total * self.i_constant + Float::floatToIntBits(value);
		return self;
	}

	/// Append a {@code hashCode} for a {@code float} array.
	/// @param array
	/// the array to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, array: &[f32]) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		if array == null {
			self.i_total = self.i_total * self.i_constant;
		} else {
			for /* final */ element in array {
				self.append(element);
			}
		}
		return self;
	}

	/// Append a {@code hashCode} for an {@code int}.
	/// @param value
	/// the int to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, value: i32) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		self.i_total = self.i_total * self.i_constant + value;
		return self;
	}

	/// Append a {@code hashCode} for an {@code int} array.
	/// @param array
	/// the array to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, array: &[i32]) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		if array == null {
			self.i_total = self.i_total * self.i_constant;
		} else {
			for /* final */ element in array {
				self.append(element);
			}
		}
		return self;
	}

	/// Append a {@code hashCode} for a {@code long}.
	/// @param value
	/// the long to add to the {@code hashCode}
	/// @return {@code this} instance.
	// NOTE: This method uses >> and not >>> as Effective Java and
	//       Long.hashCode do. Ideally we should switch to >>> at
	//       some stage. There are backwards compat issues, so
	//       that will have to wait for the time being. cf LANG-342.
	pub fn append(&mut self, value: i64) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		self.i_total = self.i_total * self.i_constant + (value ^ value /* signed */ >> 32) as i32;
		return self;
	}

	/// Append a {@code hashCode} for a {@code long} array.
	/// @param array
	/// the array to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, array: &[i64]) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		if array == null {
			self.i_total = self.i_total * self.i_constant;
		} else {
			for /* final */ element in array {
				self.append(element);
			}
		}
		return self;
	}

	/// Append a {@code hashCode} for an {@link Object}.
	/// @param object
	/// the Object to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, object: &java::lang::Object) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		if object == null {
			self.i_total = self.i_total * self.i_constant;
		} else if ObjectUtils::is_array(object) {
			// factor out array case in order to keep method small enough
			// to be inlined
			self.append_array(object);
		} else {
			self.i_total = self.i_total * self.i_constant + object.hashCode();
		}
		return self;
	}

	/// Append a {@code hashCode} for an {@link Object} array.
	/// @param array
	/// the array to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, array: &[java::lang::Object]) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		if array == null {
			self.i_total = self.i_total * self.i_constant;
		} else {
			for /* final */ element in array {
				self.append(element);
			}
		}
		return self;
	}

	/// Append a {@code hashCode} for a {@code short}.
	/// @param value
	/// the short to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, value: i16) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		self.i_total = self.i_total * self.i_constant + value;
		return self;
	}

	/// Append a {@code hashCode} for a {@code short} array.
	/// @param array
	/// the array to add to the {@code hashCode}
	/// @return {@code this} instance.
	pub fn append(&mut self, array: &[i16]) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		if array == null {
			self.i_total = self.i_total * self.i_constant;
		} else {
			for /* final */ element in array {
				self.append(element);
			}
		}
		return self;
	}

	/// Append a {@code hashCode} for an array.
	/// @param object
	/// the array to add to the {@code hashCode}
	fn append_array(&mut self, object: &java::lang::Object) {
		// This handles multidimensional arrays
		if java::lang::instance_of::<[i64; _]>(object) {
			self.append(object as [i64; _]);
		} else if java::lang::instance_of::<[i32; _]>(object) {
			self.append(object as [i32; _]);
		} else if java::lang::instance_of::<[i16; _]>(object) {
			self.append(object as [i16; _]);
		} else if java::lang::instance_of::<[char; _]>(object) {
			self.append(object as [char; _]);
		} else if java::lang::instance_of::<[i8; _]>(object) {
			self.append(object as [i8; _]);
		} else if java::lang::instance_of::<[f64; _]>(object) {
			self.append(object as [f64; _]);
		} else if java::lang::instance_of::<[f32; _]>(object) {
			self.append(object as [f32; _]);
		} else if java::lang::instance_of::<[bool; _]>(object) {
			self.append(object as [bool; _]);
		} else {
			// Not an array of primitives
			self.append(object as [Object; _]);
		}
	}

	/// Adds the result of super.hashCode() to this builder.
	/// @param superHashCode
	/// the result of calling {@code super.hashCode()}
	/// @return {@code this} instance.
	/// @since 2.0
	pub fn append_super(&mut self, super_hash_code: i32) -> crate::org::apache::commons::lang3::builder::hash_code_builder::HashCodeBuilder {
		self.i_total = self.i_total * self.i_constant + super_hash_code;
		return self;
	}

	/// Returns the computed {@code hashCode}.
	/// @return {@code hashCode} based on the fields appended
	/// @since 3.0
	pub fn build(&self) -> java::lang::Integer {
		return Integer::valueOf(&self.to_hash_code());
	}

	/// Implements equals using the hash code.
	/// @since 3.13.0
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if self == obj {
			return true;
		}
		if !(java::lang::instance_of::<HashCodeBuilder>(obj)) {
			return false;
		}
		/* final */ let other: HashCodeBuilder = obj as HashCodeBuilder;
		return self.i_total == other.iTotal;
	}

	/// The computed {@code hashCode} from toHashCode() is returned due to the likelihood
	/// of bugs in mis-calling toHashCode() and the unlikeliness of it mattering what the hashCode for
	/// HashCodeBuilder itself is.
	/// @return {@code hashCode} based on the fields appended
	/// @since 2.5
	pub fn hash_code(&self) -> i32 {
		return self.to_hash_code();
	}

	/// Returns the computed {@code hashCode}.
	/// @return {@code hashCode} based on the fields appended
	pub fn to_hash_code(&self) -> i32 {
		return self.i_total;
	}
}

impl crate::org::apache::commons::lang3::builder::builder::Builder for HashCodeBuilder {}

static REGISTRY: java::lang::ThreadLocal = ThreadLocal::withInitial(HashSet::new);