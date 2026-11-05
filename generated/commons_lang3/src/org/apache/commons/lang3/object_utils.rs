use java::io::IOException;
use java::io::Serializable;
use java::lang::reflect::Array;
use java::time::Duration;
use java::util::ArrayList;
use java::util::Collection;
use java::util::Collections;
use java::util::Comparator;
use java::util::HashMap;
use java::util::Hashtable;
use java::util::Map;
use java::util::Objects;
use java::util::Optional;
use java::util::TreeSet;
use java::util::function::Consumer;
use java::util::function::Supplier;
use java::util::stream::Stream;
use crate::org::apache::commons::lang3::exception::clone_failed_exception::CloneFailedException;
use crate::org::apache::commons::lang3::function::consumers::Consumers;
use crate::org::apache::commons::lang3::function::suppliers::Suppliers;
use crate::org::apache::commons::lang3::mutable::mutable_int::MutableInt;
use crate::org::apache::commons::lang3::stream::streams::Streams;
use crate::org::apache::commons::lang3::text::str_builder::StrBuilder;
use crate::org::apache::commons::lang3::time::duration_utils::DurationUtils;

//@Immutable
pub struct ObjectUtils;

impl ObjectUtils {
	const AT_SIGN: u16 = '@';

	/// Tests if all values in the array are not {@code nulls}.
	/// <p>
	/// If any value is {@code null} or the array is {@code null} then {@code false} is returned. If all elements in array are not {@code null} or the array is
	/// empty (contains no elements) {@code true} is returned.
	/// </p>
	/// <pre>
	/// ObjectUtils.allNotNull(*)             = true
	/// ObjectUtils.allNotNull(*, *)          = true
	/// ObjectUtils.allNotNull(null)          = false
	/// ObjectUtils.allNotNull(null, null)    = false
	/// ObjectUtils.allNotNull(null, *)       = false
	/// ObjectUtils.allNotNull(*, null)       = false
	/// ObjectUtils.allNotNull(*, *, null, *) = false
	/// </pre>
	/// @param values the values to test, may be {@code null} or empty.
	/// @return {@code false} if there is at least one {@code null} value in the array or the array is {@code null}, {@code true} if all values in the array are
	/// not {@code null}s or array contains no elements.
	/// @since 3.5
	pub fn all_not_null(values: &[java::lang::Object]) -> bool {
		return values != null && Stream::of(values).noneMatch(Objects::isNull);
	}

	/// Tests if all values in the given array are {@code null}.
	/// <p>
	/// If all the values are {@code null} or the array is {@code null} or empty, then {@code true} is returned, otherwise {@code false} is returned.
	/// </p>
	/// <pre>
	/// ObjectUtils.allNull(*)                = false
	/// ObjectUtils.allNull(*, null)          = false
	/// ObjectUtils.allNull(null, *)          = false
	/// ObjectUtils.allNull(null, null, *, *) = false
	/// ObjectUtils.allNull(null)             = true
	/// ObjectUtils.allNull(null, null)       = true
	/// </pre>
	/// @param values the values to test, may be {@code null} or empty.
	/// @return {@code true} if all values in the array are {@code null}s, {@code false} if there is at least one non-null value in the array.
	/// @since 3.11
	pub fn all_null(values: &[java::lang::Object]) -> bool {
		return !crate::org::apache::commons::lang3::object_utils::ObjectUtils::any_not_null(values);
	}

	/// Tests if any value in the given array is not {@code null}.
	/// <p>
	/// If all the values are {@code null} or the array is {@code null} or empty then {@code false} is returned. Otherwise {@code true} is returned.
	/// </p>
	/// <pre>
	/// ObjectUtils.anyNotNull(*)                = true
	/// ObjectUtils.anyNotNull(*, null)          = true
	/// ObjectUtils.anyNotNull(null, *)          = true
	/// ObjectUtils.anyNotNull(null, null, *, *) = true
	/// ObjectUtils.anyNotNull(null)             = false
	/// ObjectUtils.anyNotNull(null, null)       = false
	/// </pre>
	/// @param values the values to test, may be {@code null} or empty.
	/// @return {@code true} if there is at least one non-null value in the array, {@code false} if all values in the array are {@code null}s. If the array is
	/// {@code null} or empty {@code false} is also returned.
	/// @since 3.5
	pub fn any_not_null(values: &[java::lang::Object]) -> bool {
		return crate::org::apache::commons::lang3::object_utils::ObjectUtils::first_non_null(values) != null;
	}

	/// Tests if any value in the given array is {@code null}.
	/// <p>
	/// If any of the values are {@code null} or the array is {@code null}, then {@code true} is returned, otherwise {@code false} is returned.
	/// </p>
	/// <pre>
	/// ObjectUtils.anyNull(*)             = false
	/// ObjectUtils.anyNull(*, *)          = false
	/// ObjectUtils.anyNull(null)          = true
	/// ObjectUtils.anyNull(null, null)    = true
	/// ObjectUtils.anyNull(null, *)       = true
	/// ObjectUtils.anyNull(*, null)       = true
	/// ObjectUtils.anyNull(*, *, null, *) = true
	/// </pre>
	/// @param values the values to test, may be {@code null} or empty.
	/// @return {@code true} if there is at least one {@code null} value in the array, {@code false} if all the values are non-null. If the array is {@code null}
	/// or empty, {@code true} is also returned.
	/// @since 3.11
	pub fn any_null(values: &[java::lang::Object]) -> bool {
		return !crate::org::apache::commons::lang3::object_utils::ObjectUtils::all_not_null(values);
	}

	/// Clones an object.
	/// @param <T> the type of the object.
	/// @param obj the object to clone, null returns null.
	/// @return the clone if the object implements {@link Cloneable} otherwise {@code null}.
	/// @throws CloneFailedException if the object is cloneable and the clone operation fails.
	/// @since 3.0
	pub fn clone<T>(obj: T) -> T {
		if java::lang::instance_of::<Cloneable>(obj) {
			/* final */ let mut result: Object;
			/* final */ let obj_class: Class = obj.getClass();
			if crate::org::apache::commons::lang3::object_utils::ObjectUtils::is_array(obj) {
				/* final */ let component_type: Class = obj_class.getComponentType();
				if component_type.isPrimitive() {
					let mut length: i32 = Array::getLength(obj);
					result = Array::newInstance(component_type, length);
					while { let length_ = length; length -= 1; length_ } > 0 {
						Array::set(result, length, &Array::get(obj, length));
					}
				} else {
					result = (obj as [Object; _]).clone();
				}
			} else {
				let r0 = 'try0: {
					result = obj_class.getMethod("clone").invoke(obj);
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<ReflectiveOperationException>(e) => {
						break 'try0 Err(CloneFailedException::new("Exception cloning Cloneable type " + obj_class.getName(), e));
					},
					Err(_) => (),
					Ok(_) => (),
				}
			}
			return result as T;
		}
		unimplemented!();
	}

	/// Clones an object if possible.
	/// <p>
	/// This method is similar to {@link #clone(Object)}, but will return the provided instance as the return value instead of {@code null} if the instance is
	/// not cloneable. This is more convenient if the caller uses different implementations (e.g. of a service) and some of the implementations do not allow
	/// concurrent processing or have state. In such cases the implementation can simply provide a proper clone implementation and the caller's code does not
	/// have to change.
	/// </p>
	/// @param <T> the type of the object.
	/// @param obj the object to clone, null returns null.
	/// @return the clone if the object implements {@link Cloneable} otherwise the object itself.
	/// @throws CloneFailedException if the object is cloneable and the clone operation fails.
	/// @since 3.0
	pub fn clone_if_possible<T>(obj: T) -> T {
		/* final */ let clone: T = crate::org::apache::commons::lang3::object_utils::ObjectUtils::clone(obj)?;
		return if clone == null { obj } else { clone };
	}

	/// Null safe comparison of Comparables. {@code null} is assumed to be less than a non-{@code null} value.
	/// <p>
	/// TODO Move to ComparableUtils.
	/// </p>
	/// @param <T> type of the values processed by this method.
	/// @param c1  the first comparable, may be null.
	/// @param c2  the second comparable, may be null.
	/// @return a negative value if c1 &lt; c2, zero if c1 = c2 and a positive value if c1 &gt; c2.
	pub fn compare<T: java::lang::Comparable>(c1: T, c2: T) -> i32 {
		return crate::org::apache::commons::lang3::object_utils::ObjectUtils::compare(c1, c2, false);
	}

	/// Null safe comparison of Comparables.
	/// <p>
	/// TODO Move to ComparableUtils.
	/// </p>
	/// @param <T>         type of the values processed by this method.
	/// @param c1          the first comparable, may be null.
	/// @param c2          the second comparable, may be null.
	/// @param nullGreater if true {@code null} is considered greater than a non-{@code null} value or if false {@code null} is considered less than a
	/// Non-{@code null} value.
	/// @return a negative value if c1 &lt; c2, zero if c1 = c2 and a positive value if c1 &gt; c2.
	/// @see java.util.Comparator#compare(Object, Object)
	pub fn compare<T: java::lang::Comparable>(c1: T, c2: T, null_greater: bool) -> i32 {
		if c1 == c2 {
			return 0;
		}
		if c1 == null {
			return if null_greater { 1 } else { -1 };
		}
		if c2 == null {
			return if null_greater { -1 } else { 1 };
		}
		return c1.compareTo(c2);
	}

	/// Returns the provided value unchanged. This can prevent javac from inlining a constant field, e.g.,
	/// <pre>
	/// public final static boolean MAGIC_FLAG = ObjectUtils.CONST(true);
	/// </pre>
	/// This way any jars that refer to this field do not have to recompile themselves if the field's value changes at some future date.
	/// @param v the boolean value to return.
	/// @return the boolean v, unchanged.
	/// @since 3.2
	pub fn c_o_n_s_t(v: bool) -> bool {
		return v;
	}

	/// Returns the provided value unchanged. This can prevent javac from inlining a constant field, e.g.,
	/// <pre>
	/// public final static byte MAGIC_BYTE = ObjectUtils.CONST((byte) 127);
	/// </pre>
	/// This way any jars that refer to this field do not have to recompile themselves if the field's value changes at some future date.
	/// @param v the byte value to return.
	/// @return the byte v, unchanged.
	/// @since 3.2
	pub fn c_o_n_s_t(v: i8) -> i8 {
		return v;
	}

	/// Returns the provided value unchanged. This can prevent javac from inlining a constant field, e.g.,
	/// <pre>
	/// public final static char MAGIC_CHAR = ObjectUtils.CONST('a');
	/// </pre>
	/// This way any jars that refer to this field do not have to recompile themselves if the field's value changes at some future date.
	/// @param v the char value to return.
	/// @return the char v, unchanged.
	/// @since 3.2
	pub fn c_o_n_s_t(v: u16) -> u16 {
		return v;
	}

	/// Returns the provided value unchanged. This can prevent javac from inlining a constant field, e.g.,
	/// <pre>
	/// public final static double MAGIC_DOUBLE = ObjectUtils.CONST(1.0);
	/// </pre>
	/// This way any jars that refer to this field do not have to recompile themselves if the field's value changes at some future date.
	/// @param v the double value to return.
	/// @return the double v, unchanged.
	/// @since 3.2
	pub fn c_o_n_s_t(v: f64) -> f64 {
		return v;
	}

	/// Returns the provided value unchanged. This can prevent javac from inlining a constant field, e.g.,
	/// <pre>
	/// public final static float MAGIC_FLOAT = ObjectUtils.CONST(1.0f);
	/// </pre>
	/// This way any jars that refer to this field do not have to recompile themselves if the field's value changes at some future date.
	/// @param v the float value to return.
	/// @return the float v, unchanged.
	/// @since 3.2
	pub fn c_o_n_s_t(v: f32) -> f32 {
		return v;
	}

	/// Returns the provided value unchanged. This can prevent javac from inlining a constant field, e.g.,
	/// <pre>
	/// public final static int MAGIC_INT = ObjectUtils.CONST(123);
	/// </pre>
	/// This way any jars that refer to this field do not have to recompile themselves if the field's value changes at some future date.
	/// @param v the int value to return.
	/// @return the int v, unchanged.
	/// @since 3.2
	pub fn c_o_n_s_t(v: i32) -> i32 {
		return v;
	}

	/// Returns the provided value unchanged. This can prevent javac from inlining a constant field, e.g.,
	/// <pre>
	/// public final static long MAGIC_LONG = ObjectUtils.CONST(123L);
	/// </pre>
	/// This way any jars that refer to this field do not have to recompile themselves if the field's value changes at some future date.
	/// @param v the long value to return.
	/// @return the long v, unchanged.
	/// @since 3.2
	pub fn c_o_n_s_t(v: i64) -> i64 {
		return v;
	}

	/// Returns the provided value unchanged. This can prevent javac from inlining a constant field, e.g.,
	/// <pre>
	/// public final static short MAGIC_SHORT = ObjectUtils.CONST((short) 123);
	/// </pre>
	/// This way any jars that refer to this field do not have to recompile themselves if the field's value changes at some future date.
	/// @param v the short value to return.
	/// @return the short v, unchanged.
	/// @since 3.2
	pub fn c_o_n_s_t(v: i16) -> i16 {
		return v;
	}

	/// Returns the provided value unchanged. This can prevent javac from inlining a constant field, e.g.,
	/// <pre>
	/// public final static String MAGIC_STRING = ObjectUtils.CONST("abc");
	/// </pre>
	/// This way any jars that refer to this field do not have to recompile themselves if the field's value changes at some future date.
	/// @param <T> the Object type.
	/// @param v   the genericized Object value to return (typically a String).
	/// @return the genericized Object v, unchanged (typically a String).
	/// @since 3.2
	pub fn c_o_n_s_t<T>(v: T) -> T {
		return v;
	}

	/// Returns the provided value unchanged. This can prevent javac from inlining a constant field, e.g.,
	/// <pre>
	/// public final static byte MAGIC_BYTE = ObjectUtils.CONST_BYTE(127);
	/// </pre>
	/// This way any jars that refer to this field do not have to recompile themselves if the field's value changes at some future date.
	/// @param v the byte literal (as an int) value to return.
	/// @throws IllegalArgumentException if the value passed to v is larger than a byte, that is, smaller than -128 or larger than 127.
	/// @return the byte v, unchanged.
	/// @since 3.2
	pub fn c_o_n_s_t__b_y_t_e(v: i32) -> i8 {
		if v < Byte::MIN_VALUE || v > Byte::MAX_VALUE {
			return Err(IllegalArgumentException::new("Supplied value must be a valid byte literal between -128 and 127: [" + v + "]"));
		}
		return v as i8;
	}

	/// Returns the provided value unchanged. This can prevent javac from inlining a constant field, e.g.,
	/// <pre>
	/// public final static short MAGIC_SHORT = ObjectUtils.CONST_SHORT(127);
	/// </pre>
	/// This way any jars that refer to this field do not have to recompile themselves if the field's value changes at some future date.
	/// @param v the short literal (as an int) value to return.
	/// @throws IllegalArgumentException if the value passed to v is larger than a short, that is, smaller than -32768 or larger than 32767.
	/// @return the byte v, unchanged.
	/// @since 3.2
	pub fn c_o_n_s_t__s_h_o_r_t(v: i32) -> i16 {
		if v < Short::MIN_VALUE || v > Short::MAX_VALUE {
			return Err(IllegalArgumentException::new("Supplied value must be a valid byte literal between -32768 and 32767: [" + v + "]"));
		}
		return v as i16;
	}

	/// Returns a default value if the object passed is {@code null}.
	/// <pre>
	/// ObjectUtils.defaultIfNull(null, null)      = null
	/// ObjectUtils.defaultIfNull(null, "")        = ""
	/// ObjectUtils.defaultIfNull(null, "zz")      = "zz"
	/// ObjectUtils.defaultIfNull("abc", *)        = "abc"
	/// ObjectUtils.defaultIfNull(Boolean.TRUE, *) = Boolean.TRUE
	/// </pre>
	/// @param <T> the type of the object.
	/// @param object  the {@link Object} to test, may be {@code null}.
	/// @param defaultValue  the default value to return, may be {@code null}.
	/// @return {@code object} if it is not {@code null}, defaultValue otherwise.
	/// @see #getIfNull(Object, Object)
	/// @see #getIfNull(Object, Supplier)
	/// @deprecated Use {@link #getIfNull(Object, Object)}.
	pub fn default_if_null<T>(object: T, default_value: T) -> T {
		return crate::org::apache::commons::lang3::object_utils::ObjectUtils::get_if_null(object, default_value);
	}

	// Null-safe equals/hashCode
	/// Compares two objects for equality, where either one or both
	/// objects may be {@code null}.
	/// <pre>
	/// ObjectUtils.equals(null, null)                  = true
	/// ObjectUtils.equals(null, "")                    = false
	/// ObjectUtils.equals("", null)                    = false
	/// ObjectUtils.equals("", "")                      = true
	/// ObjectUtils.equals(Boolean.TRUE, null)          = false
	/// ObjectUtils.equals(Boolean.TRUE, "true")        = false
	/// ObjectUtils.equals(Boolean.TRUE, Boolean.TRUE)  = true
	/// ObjectUtils.equals(Boolean.TRUE, Boolean.FALSE) = false
	/// </pre>
	/// @param object1  the first object, may be {@code null}.
	/// @param object2  the second object, may be {@code null}.
	/// @return {@code true} if the values of both objects are the same.
	/// @deprecated this method has been replaced by {@code java.util.Objects.equals(Object, Object)} in Java 7 and will
	/// be removed from future releases.
	pub fn equals(object1: &java::lang::Object, object2: &java::lang::Object) -> bool {
		return Objects::equals(object1, object2);
	}

	/// Returns the first value in the array which is not {@code null}.
	/// If all the values are {@code null} or the array is {@code null}
	/// or empty then {@code null} is returned.
	/// <pre>
	/// ObjectUtils.firstNonNull(null, null)      = null
	/// ObjectUtils.firstNonNull(null, "")        = ""
	/// ObjectUtils.firstNonNull(null, null, "")  = ""
	/// ObjectUtils.firstNonNull(null, "zz")      = "zz"
	/// ObjectUtils.firstNonNull("abc", *)        = "abc"
	/// ObjectUtils.firstNonNull(null, "xyz", *)  = "xyz"
	/// ObjectUtils.firstNonNull(Boolean.TRUE, *) = Boolean.TRUE
	/// ObjectUtils.firstNonNull()                = null
	/// </pre>
	/// @param <T> the component type of the array.
	/// @param values  the values to test, may be {@code null} or empty.
	/// @return the first value from {@code values} which is not {@code null},
	/// or {@code null} if there are no non-null values.
	/// @since 3.0
	pub fn first_non_null<T>(values: &[T]) -> T {
		return Streams::of(values).filter(Objects::nonNull).findFirst().orElse(null);
	}

	/// Delegates to {@link Object#getClass()} using generics.
	/// @param <T> The argument type or null.
	/// @param object The argument.
	/// @return The argument's Class or null.
	/// @since 3.13.0
	pub fn get_class<T>(object: T) -> java::lang::Class {
		return if object == null { null } else { object.getClass() as Class };
	}

	/// Executes the given suppliers in order and returns the first return value where a value other than {@code null} is returned. Once a non-{@code null} value
	/// is obtained, all following suppliers are not executed anymore. If all the return values are {@code null} or no suppliers are provided then {@code null}
	/// is returned.
	/// <pre>{@code
	/// ObjectUtils.firstNonNullLazy(null, () -> null)                                  = null
	/// ObjectUtils.firstNonNullLazy(() -> null, () -> "")                              = ""
	/// ObjectUtils.firstNonNullLazy(() -> "", () -> throw new IllegalStateException()) = ""
	/// ObjectUtils.firstNonNullLazy(() -> null, () -> "zz)                             = "zz"
	/// ObjectUtils.firstNonNullLazy()                                                  = null
	/// }</pre>
	/// <p>
	/// See also {@link Consumers#accept(Consumer, Object)} and {@link Suppliers#get(Supplier)}.
	/// </p>
	/// @param <T>       the type of the return values.
	/// @param suppliers the suppliers returning the values to test. {@code null} values are ignored. Suppliers may return {@code null} or a value of type
	/// {@code T}.
	/// @return the first return value from {@code suppliers} which is not {@code null}, or {@code null} if there are no non-null values.
	/// @see Consumers#accept(Consumer, Object)
	/// @see Suppliers#get(Supplier)
	/// @since 3.10
	pub fn get_first_non_null<T>(suppliers: &[java::util::function::Supplier]) -> T {
		return Streams::of(suppliers).filter(Objects::nonNull).map(Supplier::get).filter(Objects::nonNull).find_first().or_else(null);
	}

	/// Returns the given {@code object} is it is non-null, otherwise returns the Supplier's {@link Supplier#get()}
	/// value.
	/// <p>
	/// The caller responsible for thread-safety and exception handling of default value supplier.
	/// </p>
	/// <pre>{@code
	/// ObjectUtils.getIfNull(null, () -> null)     = null
	/// ObjectUtils.getIfNull(null, null)           = null
	/// ObjectUtils.getIfNull(null, () -> "")       = ""
	/// ObjectUtils.getIfNull(null, () -> "zz")     = "zz"
	/// ObjectUtils.getIfNull("abc", *)             = "abc"
	/// ObjectUtils.getIfNull(Boolean.TRUE, *)      = Boolean.TRUE
	/// }</pre>
	/// <p>
	/// See also {@link Consumers#accept(Consumer, Object)} and {@link Suppliers#get(Supplier)}.
	/// </p>
	/// @param <T> the type of the object.
	/// @param object the {@link Object} to test, may be {@code null}.
	/// @param defaultSupplier the default value to return, may be {@code null}.
	/// @return {@code object} if it is not {@code null}, {@code defaultValueSupplier.get()} otherwise.
	/// @see #getIfNull(Object, Object)
	/// @see Consumers#accept(Consumer, Object)
	/// @see Suppliers#get(Supplier)
	/// @since 3.10
	pub fn get_if_null<T>(object: T, default_supplier: &java::util::function::Supplier) -> T {
		return if object != null { object } else { Suppliers::get(default_supplier) };
	}

	/// Returns a default value if the object passed is {@code null}.
	/// <pre>
	/// ObjectUtils.getIfNull(null, null)      = null
	/// ObjectUtils.getIfNull(null, "")        = ""
	/// ObjectUtils.getIfNull(null, "zz")      = "zz"
	/// ObjectUtils.getIfNull("abc", *)        = "abc"
	/// ObjectUtils.getIfNull(Boolean.TRUE, *) = Boolean.TRUE
	/// </pre>
	/// <p>
	/// See also {@link Consumers#accept(Consumer, Object)} and {@link Suppliers#get(Supplier)}.
	/// </p>
	/// @param <T> the type of the object.
	/// @param object  the {@link Object} to test, may be {@code null}.
	/// @param defaultValue  the default value to return, may be {@code null}.
	/// @return {@code object} if it is not {@code null}, defaultValue otherwise.
	/// @see #getIfNull(Object, Supplier)
	/// @see Consumers#accept(Consumer, Object)
	/// @see Suppliers#get(Supplier)
	/// @since 3.18.0
	pub fn get_if_null<T>(object: T, default_value: T) -> T {
		return if object != null { object } else { default_value };
	}

	/// Gets the hash code of an object returning zero when the object is {@code null}.
	/// <pre>
	/// ObjectUtils.hashCode(null)   = 0
	/// ObjectUtils.hashCode(obj)    = obj.hashCode()
	/// </pre>
	/// @param obj the object to obtain the hash code of, may be {@code null}.
	/// @return the hash code of the object, or zero if null.
	/// @since 2.1
	/// @deprecated this method has been replaced by {@code java.util.Objects.hashCode(Object)} in Java 7 and will be removed in future releases.
	pub fn hash_code(obj: &java::lang::Object) -> i32 {
		// hashCode(Object) for performance vs. hashCodeMulti(Object[]), as hash code is often critical
		return Objects::hashCode(obj);
	}

	/// Returns the hexadecimal hash code for the given object per {@link Objects#hashCode(Object)}.
	/// <p>
	/// Short hand for {@code Integer.toHexString(Objects.hashCode(object))}.
	/// </p>
	/// @param object object for which the hashCode is to be calculated.
	/// @return Hash code in hexadecimal format.
	/// @since 3.13.0
	pub fn hash_code_hex(object: &java::lang::Object) -> java::lang::String {
		return Integer::toHexString(&Objects::hashCode(object));
	}

	/// Gets the hash code for multiple objects.
	/// <p>
	/// This allows a hash code to be rapidly calculated for a number of objects. The hash code for a single object is the <em>not</em> same as
	/// {@link #hashCode(Object)}. The hash code for multiple objects is the same as that calculated by an {@link ArrayList} containing the specified objects.
	/// </p>
	/// <pre>
	/// ObjectUtils.hashCodeMulti()                 = 1
	/// ObjectUtils.hashCodeMulti((Object[]) null)  = 1
	/// ObjectUtils.hashCodeMulti(a)                = 31 + a.hashCode()
	/// ObjectUtils.hashCodeMulti(a,b)              = (31 + a.hashCode()) * 31 + b.hashCode()
	/// ObjectUtils.hashCodeMulti(a,b,c)            = ((31 + a.hashCode()) * 31 + b.hashCode()) * 31 + c.hashCode()
	/// </pre>
	/// @param objects the objects to obtain the hash code of, may be {@code null}.
	/// @return the hash code of the objects, or zero if null.
	/// @since 3.0
	/// @deprecated this method has been replaced by {@code java.util.Objects.hash(Object...)} in Java 7 and will be removed in future releases.
	pub fn hash_code_multi(objects: &[java::lang::Object]) -> i32 {
		let mut hash: i32 = 1;
		if objects != null {
			for /* final */ object in objects {
				/* final */ let tmp_hash: i32 = Objects::hashCode(object);
				hash = hash * 31 + tmp_hash;
			}
		}
		return hash;
	}

	/// Returns the hexadecimal hash code for the given object per {@link System#identityHashCode(Object)}.
	/// <p>
	/// Short hand for {@code Integer.toHexString(System.identityHashCode(object))}.
	/// </p>
	/// @param object object for which the hashCode is to be calculated.
	/// @return Hash code in hexadecimal format.
	/// @since 3.13.0
	pub fn identity_hash_code_hex(object: &java::lang::Object) -> java::lang::String {
		return Integer::toHexString(&System::identityHashCode(object));
	}

	/// Appends the toString that would be produced by {@link Object}
	/// if a class did not override toString itself. {@code null}
	/// will throw a NullPointerException for either of the two parameters.
	/// <pre>
	/// ObjectUtils.identityToString(appendable, "")            = appendable.append("java.lang.String@1e23")
	/// ObjectUtils.identityToString(appendable, Boolean.TRUE)  = appendable.append("java.lang.Boolean@7fa")
	/// ObjectUtils.identityToString(appendable, Boolean.TRUE)  = appendable.append("java.lang.Boolean@7fa")
	/// </pre>
	/// @param appendable  the appendable to append to.
	/// @param object  the object to create a toString for.
	/// @throws IOException if an I/O error occurs.
	/// @since 3.2
	pub fn identity_to_string(appendable: &java::lang::Appendable, object: &java::lang::Object) /* thrown(java.io.IOException) */ {
		Objects::requireNonNull(object, "object");
		appendable.append(&object.getClass().getName()).append(crate::org::apache::commons::lang3::object_utils::ObjectUtils::AT_SIGN).append(&crate::org::apache::commons::lang3::object_utils::ObjectUtils::identity_hash_code_hex(object));
	}

	/// Gets the toString that would be produced by {@link Object} if a class did not override toString itself. {@code null} will return {@code null}.
	/// <pre>
	/// ObjectUtils.identityToString(null)         = null
	/// ObjectUtils.identityToString("")           = "java.lang.String@1e23"
	/// ObjectUtils.identityToString(Boolean.TRUE) = "java.lang.Boolean@7fa"
	/// </pre>
	/// @param object the object to create a toString for, may be {@code null}.
	/// @return the default toString text, or {@code null} if {@code null} passed in.
	pub fn identity_to_string(object: &java::lang::Object) -> java::lang::String {
		if object == null {
			unimplemented!();
		}
		/* final */ let name: String = object.getClass().getName();
		/* final */ let hex_string: String = crate::org::apache::commons::lang3::object_utils::ObjectUtils::identity_hash_code_hex(object);
		/* final */ let builder: StringBuilder = StringBuilder::new(name.length() + 1 + hex_string.length());
		// @formatter:off
		builder.append(name).append(crate::org::apache::commons::lang3::object_utils::ObjectUtils::AT_SIGN).append(hex_string);
		// @formatter:on
		return builder.toString();
	}

	/// Appends the toString that would be produced by {@link Object}
	/// if a class did not override toString itself. {@code null}
	/// will throw a NullPointerException for either of the two parameters.
	/// <pre>
	/// ObjectUtils.identityToString(builder, "")            = builder.append("java.lang.String@1e23")
	/// ObjectUtils.identityToString(builder, Boolean.TRUE)  = builder.append("java.lang.Boolean@7fa")
	/// ObjectUtils.identityToString(builder, Boolean.TRUE)  = builder.append("java.lang.Boolean@7fa")
	/// </pre>
	/// @param builder  the builder to append to.
	/// @param object  the object to create a toString for.
	/// @since 3.2
	/// @deprecated as of 3.6, because StrBuilder was moved to commons-text,
	/// use one of the other {@code identityToString} methods instead.
	pub fn identity_to_string(builder: &crate::org::apache::commons::lang3::text::str_builder::StrBuilder, object: &java::lang::Object) {
		Objects::requireNonNull(object, "object");
		/* final */ let name: String = object.getClass().getName();
		/* final */ let hex_string: String = crate::org::apache::commons::lang3::object_utils::ObjectUtils::identity_hash_code_hex(object);
		builder.ensure_capacity(builder.length() + name.length() + 1 + hex_string.length());
		builder.append(name).append(crate::org::apache::commons::lang3::object_utils::ObjectUtils::AT_SIGN).append(hex_string);
	}

	/// Appends the toString that would be produced by {@link Object}
	/// if a class did not override toString itself. {@code null}
	/// will throw a NullPointerException for either of the two parameters.
	/// <pre>
	/// ObjectUtils.identityToString(buf, "")            = buf.append("java.lang.String@1e23")
	/// ObjectUtils.identityToString(buf, Boolean.TRUE)  = buf.append("java.lang.Boolean@7fa")
	/// ObjectUtils.identityToString(buf, Boolean.TRUE)  = buf.append("java.lang.Boolean@7fa")
	/// </pre>
	/// @param buffer  the buffer to append to.
	/// @param object  the object to create a toString for.
	/// @since 2.4
	pub fn identity_to_string(buffer: &java::lang::StringBuffer, object: &java::lang::Object) {
		Objects::requireNonNull(object, "object");
		/* final */ let name: String = object.getClass().getName();
		/* final */ let hex_string: String = crate::org::apache::commons::lang3::object_utils::ObjectUtils::identity_hash_code_hex(object);
		buffer.ensureCapacity(buffer.length() + name.length() + 1 + hex_string.length());
		buffer.append(name).append(crate::org::apache::commons::lang3::object_utils::ObjectUtils::AT_SIGN).append(hex_string);
	}

	/// Appends the toString that would be produced by {@link Object}
	/// if a class did not override toString itself. {@code null}
	/// will throw a NullPointerException for either of the two parameters.
	/// <pre>
	/// ObjectUtils.identityToString(builder, "")            = builder.append("java.lang.String@1e23")
	/// ObjectUtils.identityToString(builder, Boolean.TRUE)  = builder.append("java.lang.Boolean@7fa")
	/// ObjectUtils.identityToString(builder, Boolean.TRUE)  = builder.append("java.lang.Boolean@7fa")
	/// </pre>
	/// @param builder  the builder to append to.
	/// @param object  the object to create a toString for.
	/// @since 3.2
	pub fn identity_to_string(builder: &java::lang::StringBuilder, object: &java::lang::Object) {
		Objects::requireNonNull(object, "object");
		/* final */ let name: String = object.getClass().getName();
		/* final */ let hex_string: String = crate::org::apache::commons::lang3::object_utils::ObjectUtils::identity_hash_code_hex(object);
		builder.ensureCapacity(builder.length() + name.length() + 1 + hex_string.length());
		builder.append(name).append(crate::org::apache::commons::lang3::object_utils::ObjectUtils::AT_SIGN).append(hex_string);
	}

	/// Tests whether the given object is an Object array or a primitive array in a null-safe manner.
	/// <p>
	/// A {@code null} {@code object} Object will return {@code false}.
	/// </p>
	/// <pre>
	/// ObjectUtils.isArray(null)             = false
	/// ObjectUtils.isArray("")               = false
	/// ObjectUtils.isArray("ab")             = false
	/// ObjectUtils.isArray(new int[]{})      = true
	/// ObjectUtils.isArray(new int[]{1,2,3}) = true
	/// ObjectUtils.isArray(1234)             = false
	/// </pre>
	/// @param object the object to check, may be {@code null}.
	/// @return {@code true} if the object is an {@code array}, {@code false} otherwise.
	/// @since 3.13.0
	pub fn is_array(object: &java::lang::Object) -> bool {
		return object != null && object.getClass().isArray();
	}

	/// Tests if an Object is empty or null.
	/// <p>
	/// The following types are supported:
	/// </p>
	/// <ul>
	/// <li>{@link CharSequence}: Considered empty if its length is zero.</li>
	/// <li>{@link Array}: Considered empty if its length is zero.</li>
	/// <li>{@link Collection}: Considered empty if it has zero elements.</li>
	/// <li>{@link Map}: Considered empty if it has zero key-value mappings.</li>
	/// <li>{@link Optional}: Considered empty if {@link Optional#isPresent} returns false, regardless of the "emptiness" of the contents.</li>
	/// </ul>
	/// <pre>
	/// ObjectUtils.isEmpty(null)             = true
	/// ObjectUtils.isEmpty("")               = true
	/// ObjectUtils.isEmpty("ab")             = false
	/// ObjectUtils.isEmpty(new int[]{})      = true
	/// ObjectUtils.isEmpty(new int[]{1,2,3}) = false
	/// ObjectUtils.isEmpty(1234)             = false
	/// ObjectUtils.isEmpty(1234)             = false
	/// ObjectUtils.isEmpty(Optional.of(""))  = false
	/// ObjectUtils.isEmpty(Optional.empty()) = true
	/// </pre>
	/// @param object the {@link Object} to test, may be {@code null}.
	/// @return {@code true} if the object has a supported type and is empty or null, {@code false} otherwise.
	/// @since 3.9
	pub fn is_empty(object: &java::lang::Object) -> bool {
		if object == null {
			return true;
		}
		if java::lang::instance_of::<CharSequence>(object) {
			return (object as CharSequence).length() == 0;
		}
		if crate::org::apache::commons::lang3::object_utils::ObjectUtils::is_array(object) {
			return Array::getLength(object) == 0;
		}
		if java::lang::instance_of::<Collection>(object) {
			return (object as Collection).isEmpty();
		}
		if java::lang::instance_of::<Map>(object) {
			return (object as Map).isEmpty();
		}
		if java::lang::instance_of::<Optional>(object) {
			// TODO Java 11 Use Optional#isEmpty()
			return !(object as Optional).isPresent();
		}
		return false;
	}

	/// Tests if an Object is not empty and not null.
	/// <p>
	/// The following types are supported:
	/// </p>
	/// <ul>
	/// <li>{@link CharSequence}: Considered empty if its length is zero.</li>
	/// <li>{@link Array}: Considered empty if its length is zero.</li>
	/// <li>{@link Collection}: Considered empty if it has zero elements.</li>
	/// <li>{@link Map}: Considered empty if it has zero key-value mappings.</li>
	/// <li>{@link Optional}: Considered empty if {@link Optional#isPresent} returns false, regardless of the "emptiness" of the contents.</li>
	/// </ul>
	/// <pre>
	/// ObjectUtils.isNotEmpty(null)             = false
	/// ObjectUtils.isNotEmpty("")               = false
	/// ObjectUtils.isNotEmpty("ab")             = true
	/// ObjectUtils.isNotEmpty(new int[]{})      = false
	/// ObjectUtils.isNotEmpty(new int[]{1,2,3}) = true
	/// ObjectUtils.isNotEmpty(1234)             = true
	/// ObjectUtils.isNotEmpty(Optional.of(""))  = true
	/// ObjectUtils.isNotEmpty(Optional.empty()) = false
	/// </pre>
	/// @param object  the {@link Object} to test, may be {@code null}.
	/// @return {@code true} if the object has an unsupported type or is not empty.
	/// and not null, {@code false} otherwise.
	/// @since 3.9
	pub fn is_not_empty(object: &java::lang::Object) -> bool {
		return !crate::org::apache::commons::lang3::object_utils::ObjectUtils::is_empty(object);
	}

	/// Null safe comparison of Comparables.
	/// <p>
	/// TODO Move to ComparableUtils.
	/// </p>
	/// @param <T>    type of the values processed by this method.
	/// @param values the set of comparable values, may be null.
	/// @return
	/// <ul>
	/// <li>If any objects are non-null and unequal, the greater object.
	/// <li>If all objects are non-null and equal, the first.
	/// <li>If any of the comparables are null, the greater of the non-null objects.
	/// <li>If all the comparables are null, null is returned.
	/// </ul>
	pub fn max<T: java::lang::Comparable>(values: &[T]) -> T {
		let mut result: T = null;
		if values != null {
			for /* final */ value in values {
				if crate::org::apache::commons::lang3::object_utils::ObjectUtils::compare(value, result, false) > 0 {
					result = value;
				}
			}
		}
		return result;
	}

	/// Finds the "best guess" middle value among comparables. If there is an even
	/// number of total values, the lower of the two middle values will be returned.
	/// @param <T> type of values processed by this method.
	/// @param comparator to use for comparisons.
	/// @param items to compare.
	/// @return T at middle position.
	/// @throws NullPointerException if items or comparator is {@code null}.
	/// @throws IllegalArgumentException if items is empty or contains {@code null} values.
	/// @since 3.0.1
	pub fn median<T>(comparator: &java::util::Comparator, items: &[T]) -> T {
		Validate::not_empty(items, "null/empty items")?;
		Validate::no_null_elements(items);
		Objects::requireNonNull(comparator, "comparator");
		/* final */ let tree_set: TreeSet = TreeSet::new(comparator);
		Collections::addAll(tree_set, items);
		return tree_set.toArray()[(tree_set.size() - 1) / 2] as T;
	}

	/// Finds the "best guess" middle value among comparables. If there is an even number of total values, the lower of the two middle values will be returned.
	/// @param <T>   type of values processed by this method.
	/// @param items to compare.
	/// @return T at middle position.
	/// @throws NullPointerException     if items is {@code null}.
	/// @throws IllegalArgumentException if items is empty or contains {@code null} values.
	/// @since 3.0.1
	pub fn median<T: java::lang::Comparable>(items: &[T]) -> T {
		Validate::not_empty(items);
		Validate::no_null_elements(items);
		/* final */ let sort: TreeSet = TreeSet::new();
		Collections::addAll(sort, items);
		return sort.toArray()[(sort.size() - 1) / 2] as T;
	}

	/// Null safe comparison of Comparables.
	/// <p>
	/// TODO Move to ComparableUtils.
	/// </p>
	/// @param <T>    type of the values processed by this method
	/// @param values the set of comparable values, may be null
	/// @return
	/// <ul>
	/// <li>If any objects are non-null and unequal, the lesser object.
	/// <li>If all objects are non-null and equal, the first.
	/// <li>If any of the comparables are null, the lesser of the non-null objects.
	/// <li>If all the comparables are null, null is returned.
	/// </ul>
	pub fn min<T: java::lang::Comparable>(values: &[T]) -> T {
		let mut result: T = null;
		if values != null {
			for /* final */ value in values {
				if crate::org::apache::commons::lang3::object_utils::ObjectUtils::compare(value, result, true) < 0 {
					result = value;
				}
			}
		}
		return result;
	}

	/// Finds the most frequently occurring item.
	/// @param <T> type of values processed by this method.
	/// @param items to check.
	/// @return most populous T, {@code null} if non-unique or no items supplied.
	/// @since 3.0.1
	pub fn mode<T>(items: &[T]) -> T {
		if ArrayUtils::is_not_empty(items) {
			/* final */ let occurrences: HashMap = HashMap::new(items.length);
			for /* final */ t in items {
				ArrayUtils::increment(occurrences, t);
			}
			let mut result: T = null;
			let mut max: i32 = 0;
			for /* final */ e in occurrences.entrySet() {
				/* final */ let cmp: i32 = e.getValue().int_value();
				if cmp == max {
					result = null;
				} else if cmp > max {
					max = cmp;
					result = e.getKey();
				}
			}
			return result;
		}
		unimplemented!();
	}

	/// Compares two objects for inequality, where either one or both
	/// objects may be {@code null}.
	/// <pre>
	/// ObjectUtils.notEqual(null, null)                  = false
	/// ObjectUtils.notEqual(null, "")                    = true
	/// ObjectUtils.notEqual("", null)                    = true
	/// ObjectUtils.notEqual("", "")                      = false
	/// ObjectUtils.notEqual(Boolean.TRUE, null)          = true
	/// ObjectUtils.notEqual(Boolean.TRUE, "true")        = true
	/// ObjectUtils.notEqual(Boolean.TRUE, Boolean.TRUE)  = false
	/// ObjectUtils.notEqual(Boolean.TRUE, Boolean.FALSE) = true
	/// </pre>
	/// @param object1  the first object, may be {@code null}.
	/// @param object2  the second object, may be {@code null}.
	/// @return {@code false} if the values of both objects are the same.
	pub fn not_equal(object1: &java::lang::Object, object2: &java::lang::Object) -> bool {
		return !Objects::equals(object1, object2);
	}

	/// Checks that the specified object reference is not {@code null} or empty per {@link #isEmpty(Object)}. Use this
	/// method for validation, for example:
	/// <pre>
	/// public Foo(Bar bar) {
	/// this.bar = Objects.requireNonEmpty(bar);
	/// }
	/// </pre>
	/// @param <T> the type of the reference.
	/// @param obj the object reference to check for nullity.
	/// @return {@code obj} if not {@code null}.
	/// @throws NullPointerException     if {@code obj} is {@code null}.
	/// @throws IllegalArgumentException if {@code obj} is empty per {@link #isEmpty(Object)}.
	/// @see #isEmpty(Object)
	/// @since 3.12.0
	pub fn require_non_empty<T>(obj: T) -> T {
		return crate::org::apache::commons::lang3::object_utils::ObjectUtils::require_non_empty(obj, "object")?;
	}

	/// Checks that the specified object reference is not {@code null} or empty per {@link #isEmpty(Object)}. Use this
	/// method for validation, for example:
	/// <pre>
	/// public Foo(Bar bar) {
	/// this.bar = Objects.requireNonEmpty(bar, "bar");
	/// }
	/// </pre>
	/// @param <T> the type of the reference.
	/// @param obj the object reference to check for nullity.
	/// @param message the exception message.
	/// @return {@code obj} if not {@code null}.
	/// @throws NullPointerException     if {@code obj} is {@code null}.
	/// @throws IllegalArgumentException if {@code obj} is empty per {@link #isEmpty(Object)}.
	/// @see #isEmpty(Object)
	/// @since 3.12.0
	pub fn require_non_empty<T>(obj: T, message: &java::lang::String) -> T {
		// check for null first to give the most precise exception.
		Objects::requireNonNull(obj, message);
		if crate::org::apache::commons::lang3::object_utils::ObjectUtils::is_empty(obj) {
			return Err(IllegalArgumentException::new(message));
		}
		return obj;
	}

	/// Gets the {@code toString()} of an {@link Object} or the empty string ({@code ""}) if the input is {@code null}.
	/// <pre>
	/// ObjectUtils.toString(null)         = ""
	/// ObjectUtils.toString("")           = ""
	/// ObjectUtils.toString("bat")        = "bat"
	/// ObjectUtils.toString(Boolean.TRUE) = "true"
	/// </pre>
	/// @param obj  the Object to {@code toString()}, may be {@code null}.
	/// @return the input's {@code toString()}, or {@code ""} if the input is {@code null}.
	/// @see Objects#toString(Object)
	/// @see Objects#toString(Object, String)
	/// @see StringUtils#defaultString(String)
	/// @see String#valueOf(Object)
	/// @since 2.0
	pub fn to_string(obj: &java::lang::Object) -> java::lang::String {
		return Objects::toString(obj, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
	}

	/// Gets the {@code toString} of an {@link Object} returning
	/// a specified text if {@code null} input.
	/// <pre>
	/// ObjectUtils.toString(null, null)           = null
	/// ObjectUtils.toString(null, "null")         = "null"
	/// ObjectUtils.toString("", "null")           = ""
	/// ObjectUtils.toString("bat", "null")        = "bat"
	/// ObjectUtils.toString(Boolean.TRUE, "null") = "true"
	/// </pre>
	/// @param obj  the Object to {@code toString}, may be null.
	/// @param nullStr  the String to return if {@code null} input, may be null.
	/// @return the passed in Object's toString, or {@code nullStr} if {@code null} input.
	/// @see Objects#toString(Object)
	/// @see Objects#toString(Object, String)
	/// @see StringUtils#defaultString(String,String)
	/// @see String#valueOf(Object)
	/// @since 2.0
	/// @deprecated this method has been replaced by {@code java.util.Objects.toString(Object, String)} in Java 7 and
	/// will be removed in future releases.
	pub fn to_string(obj: &java::lang::Object, null_str: &java::lang::String) -> java::lang::String {
		return Objects::toString(obj, null_str);
	}

	/// Gets the {@code toString} of an {@link Supplier}'s {@link Supplier#get()} returning
	/// a specified text if {@code null} input.
	/// <pre>{@code
	/// ObjectUtils.toString(() -> obj, () -> expensive())
	/// </pre>
	/// <pre>
	/// ObjectUtils.toString(() -> null, () -> expensive())         = result of expensive()
	/// ObjectUtils.toString(() -> null, () -> expensive())         = result of expensive()
	/// ObjectUtils.toString(() -> "", () -> expensive())           = ""
	/// ObjectUtils.toString(() -> "bat", () -> expensive())        = "bat"
	/// ObjectUtils.toString(() -> Boolean.TRUE, () -> expensive()) = "true"
	/// }</pre>
	/// @param obj  the Object to {@code toString}, may be null.
	/// @param supplier  the Supplier of String used on {@code null} input, may be null.
	/// @return the passed in Object's toString, or {@code nullStr} if {@code null} input.
	/// @since 3.14.0
	pub fn to_string(obj: &java::util::function::Supplier, supplier: &java::util::function::Supplier) -> java::lang::String {
		return if obj == null { Suppliers::get(supplier) } else { crate::org::apache::commons::lang3::object_utils::ObjectUtils::to_string(&obj.get(), supplier) };
	}

	/// Gets the {@code toString} of an {@link Object} returning
	/// a specified text if {@code null} input.
	/// <pre>{@code
	/// ObjectUtils.toString(obj, () -> expensive())
	/// }</pre>
	/// <pre>{@code
	/// ObjectUtils.toString(null, () -> expensive())         = result of expensive()
	/// ObjectUtils.toString(null, () -> expensive())         = result of expensive()
	/// ObjectUtils.toString("", () -> expensive())           = ""
	/// ObjectUtils.toString("bat", () -> expensive())        = "bat"
	/// ObjectUtils.toString(Boolean.TRUE, () -> expensive()) = "true"
	/// }</pre>
	/// @param <T> the obj type (used to provide better source compatibility in 3.14.0).
	/// @param obj  the Object to {@code toString}, may be null.
	/// @param supplier  the Supplier of String used on {@code null} input, may be null.
	/// @return the passed in Object's toString, or {@code nullStr} if {@code null} input.
	/// @since 3.11
	pub fn to_string<T>(obj: T, supplier: &java::util::function::Supplier) -> java::lang::String {
		return if obj == null { Suppliers::get(supplier) } else { obj.toString() };
	}

	/// Calls {@link Object#wait(long, int)} for the given Duration.
	/// @param obj The receiver of the wait call.
	/// @param duration How long to wait.
	/// @throws IllegalArgumentException if the timeout duration is negative.
	/// @throws IllegalMonitorStateException if the current thread is not the owner of the {@code obj}'s monitor.
	/// @throws InterruptedException if any thread interrupted the current thread before or while the current thread was
	/// waiting for a notification. The <em>interrupted status</em> of the current thread is cleared when this
	/// exception is thrown.
	/// @see Object#wait(long, int)
	/// @since 3.12.0
	pub fn wait(obj: &java::lang::Object, duration: &java::time::Duration) /* thrown(java.lang.InterruptedException) */ {
		DurationUtils::accept(obj::wait, &DurationUtils::zero_if_null(duration));
	}

	pub fn new() -> crate::org::apache::commons::lang3::object_utils::ObjectUtils {
		let mut self_ = ObjectUtils;
	// empty
		self_
	}
}

pub static NULL: crate::org::apache::commons::lang3::object_utils::Null = Null::new();

/// Class used as a null placeholder where {@code null} has another meaning.
/// <p>
/// For example, in a {@link HashMap} the {@link java.util.HashMap#get(Object)} method returns {@code null} if the {@link Map} contains {@code null} or if
/// there is no matching key. The {@code null} placeholder can be used to distinguish between these two cases.
/// </p>
/// <p>
/// Another example is {@link Hashtable}, where {@code null} cannot be stored.
/// </p>
pub struct Null;

impl Null {
	const serialVersionUID: i64 = 7092611880189329093;

	fn new() -> crate::org::apache::commons::lang3::object_utils::Null {
		let mut self_ = Null;
		self_
	}

	/// Ensures singleton after serialization.
	/// @return the singleton value.
	fn read_resolve(&self) -> java::lang::Object {
		return crate::org::apache::commons::lang3::object_utils::NULL;
	}
}

impl java::io::Serializable for Null {}