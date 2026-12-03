use java::util::Arrays;
use java::util::Collections;
use java::util::List;
use java::util::function::Consumer;
use crate::org::apache::commons::lang3::math::number_utils::NumberUtils;

/// Operations on boolean primitives and Boolean objects.
/// <p>This class tries to handle {@code null} input gracefully.
/// An exception will not be thrown for a {@code null} input.
/// Each method documents its behavior in more detail.</p>
/// <p>#ThreadSafe#</p>
/// @since 2.0
pub struct BooleanUtils;

impl BooleanUtils {
	pub const FALSE: java::lang::String = "false";

	pub const NO: java::lang::String = "no";

	pub const OFF: java::lang::String = "off";

	pub const ON: java::lang::String = "on";

	pub const TRUE: java::lang::String = "true";

	pub const YES: java::lang::String = "yes";

	/// Performs an 'and' operation on a set of booleans.
	/// <pre>
	/// BooleanUtils.and(true, true)         = true
	/// BooleanUtils.and(false, false)       = false
	/// BooleanUtils.and(true, false)        = false
	/// BooleanUtils.and(true, true, false)  = false
	/// BooleanUtils.and(true, true, true)   = true
	/// </pre>
	/// @param array  an array of {@code boolean}s
	/// @return the result of the logical 'and' operation. That is {@code false}
	/// if any of the parameters is {@code false} and {@code true} otherwise.
	/// @throws NullPointerException if {@code array} is {@code null}
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.0.1
	pub fn and(array: &[bool]) -> bool {
		ObjectUtils::require_non_empty(array, "array")?;
		for /* final */ element in array {
			if !element {
				return false;
			}
		}
		return true;
	}

	/// Performs an 'and' operation on an array of Booleans.
	/// <pre>
	/// BooleanUtils.and(Boolean.TRUE, Boolean.TRUE)                 = Boolean.TRUE
	/// BooleanUtils.and(Boolean.FALSE, Boolean.FALSE)               = Boolean.FALSE
	/// BooleanUtils.and(Boolean.TRUE, Boolean.FALSE)                = Boolean.FALSE
	/// BooleanUtils.and(Boolean.TRUE, Boolean.TRUE, Boolean.TRUE)   = Boolean.TRUE
	/// BooleanUtils.and(Boolean.FALSE, Boolean.FALSE, Boolean.TRUE) = Boolean.FALSE
	/// BooleanUtils.and(Boolean.TRUE, Boolean.FALSE, Boolean.TRUE)  = Boolean.FALSE
	/// BooleanUtils.and(null, null)                                 = Boolean.FALSE
	/// </pre>
	/// <p>
	/// Null array elements map to false, like {@code Boolean.parseBoolean(null)} and its callers return false.
	/// </p>
	/// @param array  an array of {@link Boolean}s
	/// @return the result of the logical 'and' operation. That is {@code false}
	/// if any of the parameters is {@code false} and {@code true} otherwise.
	/// @throws NullPointerException if {@code array} is {@code null}
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.0.1
	pub fn and(array: &[java::lang::Boolean]) -> java::lang::Boolean {
		ObjectUtils::require_non_empty(array, "array")?;
		return if crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::and(&ArrayUtils::to_primitive(array))? { Boolean::TRUE } else { Boolean::FALSE };
	}

	/// Returns a new array of possible values (like an enum would).
	/// @return a new array of possible values (like an enum would).
	/// @since 3.12.0
	pub fn boolean_values() -> &[java::lang::Boolean] {
		return &[Boolean::FALSE, Boolean::TRUE];
	}

	/// Compares two {@code boolean} values. This is the same functionality as provided in Java 7.
	/// @param x the first {@code boolean} to compare
	/// @param y the second {@code boolean} to compare
	/// @return the value {@code 0} if {@code x == y};
	/// a value less than {@code 0} if {@code !x && y}; and
	/// a value greater than {@code 0} if {@code x && !y}
	/// @since 3.4
	pub fn compare(x: bool, y: bool) -> i32 {
		if x == y {
			return 0;
		}
		return if x { 1 } else { -1 };
	}

	/// Performs the given action for each Boolean {@link BooleanUtils#values()}.
	/// @param action The action to be performed for each element
	/// @since 3.13.0
	pub fn for_each(action: &java::util::function::Consumer) {
		crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::values().forEach(action);
	}

	/// Checks if a {@link Boolean} value is {@code false},
	/// handling {@code null} by returning {@code false}.
	/// <pre>
	/// BooleanUtils.isFalse(Boolean.TRUE)  = false
	/// BooleanUtils.isFalse(Boolean.FALSE) = true
	/// BooleanUtils.isFalse(null)          = false
	/// </pre>
	/// @param bool  the boolean to check, null returns {@code false}
	/// @return {@code true} only if the input is non-{@code null} and {@code false}
	/// @since 2.1
	pub fn is_false(bool: &java::lang::Boolean) -> bool {
		return Boolean::FALSE.equals(bool);
	}

	/// Checks if a {@link Boolean} value is <em>not</em> {@code false},
	/// handling {@code null} by returning {@code true}.
	/// <pre>
	/// BooleanUtils.isNotFalse(Boolean.TRUE)  = true
	/// BooleanUtils.isNotFalse(Boolean.FALSE) = false
	/// BooleanUtils.isNotFalse(null)          = true
	/// </pre>
	/// @param bool  the boolean to check, null returns {@code true}
	/// @return {@code true} if the input is {@code null} or {@code true}
	/// @since 2.3
	pub fn is_not_false(bool: &java::lang::Boolean) -> bool {
		return !crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::is_false(bool);
	}

	/// Checks if a {@link Boolean} value is <em>not</em> {@code true},
	/// handling {@code null} by returning {@code true}.
	/// <pre>
	/// BooleanUtils.isNotTrue(Boolean.TRUE)  = false
	/// BooleanUtils.isNotTrue(Boolean.FALSE) = true
	/// BooleanUtils.isNotTrue(null)          = true
	/// </pre>
	/// @param bool  the boolean to check, null returns {@code true}
	/// @return {@code true} if the input is null or false
	/// @since 2.3
	pub fn is_not_true(bool: &java::lang::Boolean) -> bool {
		return !crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::is_true(bool);
	}

	/// Checks if a {@link Boolean} value is {@code true},
	/// handling {@code null} by returning {@code false}.
	/// <pre>
	/// BooleanUtils.isTrue(Boolean.TRUE)  = true
	/// BooleanUtils.isTrue(Boolean.FALSE) = false
	/// BooleanUtils.isTrue(null)          = false
	/// </pre>
	/// @param bool the boolean to check, {@code null} returns {@code false}
	/// @return {@code true} only if the input is non-null and true
	/// @since 2.1
	pub fn is_true(bool: &java::lang::Boolean) -> bool {
		return Boolean::TRUE.equals(bool);
	}

	/// Negates the specified boolean.
	/// <p>If {@code null} is passed in, {@code null} will be returned.</p>
	/// <p>NOTE: This returns {@code null} and will throw a {@link NullPointerException}
	/// if unboxed to a boolean.</p>
	/// <pre>
	/// BooleanUtils.negate(Boolean.TRUE)  = Boolean.FALSE;
	/// BooleanUtils.negate(Boolean.FALSE) = Boolean.TRUE;
	/// BooleanUtils.negate(null)          = null;
	/// </pre>
	/// @param bool  the Boolean to negate, may be null
	/// @return the negated Boolean, or {@code null} if {@code null} input
	pub fn negate(bool: &java::lang::Boolean) -> java::lang::Boolean {
		if bool == null {
			unimplemented!();
		}
		return if bool.booleanValue() { Boolean::FALSE } else { Boolean::TRUE };
	}

	/// Performs a one-hot on an array of booleans.
	/// <p>
	/// This implementation returns true if one, and only one, of the supplied values is true.
	/// </p>
	/// <p>
	/// See also <a href="https://en.wikipedia.org/wiki/One-hot">One-hot</a>.
	/// </p>
	/// @param array  an array of {@code boolean}s
	/// @return the result of the one-hot operations
	/// @throws NullPointerException if {@code array} is {@code null}
	/// @throws IllegalArgumentException if {@code array} is empty.
	pub fn one_hot(array: &[bool]) -> bool {
		ObjectUtils::require_non_empty(array, "array")?;
		let mut result: bool = false;
		for /* final */ element in array {
			if element {
				if result {
					return false;
				}
				result = true;
			}
		}
		return result;
	}

	/// Performs a one-hot on an array of booleans.
	/// <p>
	/// This implementation returns true if one, and only one, of the supplied values is true.
	/// </p>
	/// <p>
	/// Null array elements map to false, like {@code Boolean.parseBoolean(null)} and its callers return false.
	/// </p>
	/// <p>
	/// See also <a href="https://en.wikipedia.org/wiki/One-hot">One-hot</a>.
	/// </p>
	/// @param array  an array of {@code boolean}s
	/// @return the result of the one-hot operations
	/// @throws NullPointerException if {@code array} is {@code null}
	/// @throws IllegalArgumentException if {@code array} is empty.
	pub fn one_hot(array: &[java::lang::Boolean]) -> java::lang::Boolean {
		return Boolean::valueOf(&crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::one_hot(&ArrayUtils::to_primitive(array))?);
	}

	/// Performs an 'or' operation on a set of booleans.
	/// <pre>
	/// BooleanUtils.or(true, true)          = true
	/// BooleanUtils.or(false, false)        = false
	/// BooleanUtils.or(true, false)         = true
	/// BooleanUtils.or(true, true, false)   = true
	/// BooleanUtils.or(true, true, true)    = true
	/// BooleanUtils.or(false, false, false) = false
	/// </pre>
	/// @param array  an array of {@code boolean}s
	/// @return {@code true} if any of the arguments is {@code true}, and it returns {@code false} otherwise.
	/// @throws NullPointerException if {@code array} is {@code null}
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.0.1
	pub fn or(array: &[bool]) -> bool {
		ObjectUtils::require_non_empty(array, "array")?;
		for /* final */ element in array {
			if element {
				return true;
			}
		}
		return false;
	}

	/// Performs an 'or' operation on an array of Booleans.
	/// <pre>
	/// BooleanUtils.or(Boolean.TRUE, Boolean.TRUE)                  = Boolean.TRUE
	/// BooleanUtils.or(Boolean.FALSE, Boolean.FALSE)                = Boolean.FALSE
	/// BooleanUtils.or(Boolean.TRUE, Boolean.FALSE)                 = Boolean.TRUE
	/// BooleanUtils.or(Boolean.TRUE, Boolean.TRUE, Boolean.TRUE)    = Boolean.TRUE
	/// BooleanUtils.or(Boolean.FALSE, Boolean.FALSE, Boolean.TRUE)  = Boolean.TRUE
	/// BooleanUtils.or(Boolean.TRUE, Boolean.FALSE, Boolean.TRUE)   = Boolean.TRUE
	/// BooleanUtils.or(Boolean.FALSE, Boolean.FALSE, Boolean.FALSE) = Boolean.FALSE
	/// BooleanUtils.or(Boolean.TRUE, null)                          = Boolean.TRUE
	/// BooleanUtils.or(Boolean.FALSE, null)                         = Boolean.FALSE
	/// </pre>
	/// <p>
	/// Null array elements map to false, like {@code Boolean.parseBoolean(null)} and its callers return false.
	/// </p>
	/// @param array  an array of {@link Boolean}s
	/// @return {@code true} if any of the arguments is {@code true}, and it returns {@code false} otherwise.
	/// @throws NullPointerException if {@code array} is {@code null}
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.0.1
	pub fn or(array: &[java::lang::Boolean]) -> java::lang::Boolean {
		ObjectUtils::require_non_empty(array, "array")?;
		return if crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::or(&ArrayUtils::to_primitive(array))? { Boolean::TRUE } else { Boolean::FALSE };
	}

	/// Returns a new array of possible values (like an enum would).
	/// @return a new array of possible values (like an enum would).
	/// @since 3.12.0
	pub fn primitive_values() -> &[bool] {
		return &[false, true];
	}

	/// Converts a Boolean to a boolean handling {@code null}
	/// by returning {@code false}.
	/// <pre>
	/// BooleanUtils.toBoolean(Boolean.TRUE)  = true
	/// BooleanUtils.toBoolean(Boolean.FALSE) = false
	/// BooleanUtils.toBoolean(null)          = false
	/// </pre>
	/// @param bool  the boolean to convert
	/// @return {@code true} or {@code false}, {@code null} returns {@code false}
	pub fn to_boolean(bool: &java::lang::Boolean) -> bool {
		return bool != null && bool.booleanValue();
	}

	/// Converts an int to a boolean using the convention that {@code zero}
	/// is {@code false}, everything else is {@code true}.
	/// <pre>
	/// BooleanUtils.toBoolean(0) = false
	/// BooleanUtils.toBoolean(1) = true
	/// BooleanUtils.toBoolean(2) = true
	/// </pre>
	/// @param value  the int to convert
	/// @return {@code true} if non-zero, {@code false}
	/// if zero
	pub fn to_boolean(value: i32) -> bool {
		return value != 0;
	}

	/// Converts an int to a boolean specifying the conversion values.
	/// <p>If the {@code trueValue} and {@code falseValue} are the same number then
	/// the return value will be {@code true} in case {@code value} matches it.</p>
	/// <pre>
	/// BooleanUtils.toBoolean(0, 1, 0) = false
	/// BooleanUtils.toBoolean(1, 1, 0) = true
	/// BooleanUtils.toBoolean(1, 1, 1) = true
	/// BooleanUtils.toBoolean(2, 1, 2) = false
	/// BooleanUtils.toBoolean(2, 2, 0) = true
	/// </pre>
	/// @param value  the {@link Integer} to convert
	/// @param trueValue  the value to match for {@code true}
	/// @param falseValue  the value to match for {@code false}
	/// @return {@code true} or {@code false}
	/// @throws IllegalArgumentException if {@code value} does not match neither
	/// {@code trueValue} no {@code falseValue}
	pub fn to_boolean(value: i32, true_value: i32, false_value: i32) -> bool {
		if value == true_value {
			return true;
		}
		if value == false_value {
			return false;
		}
		return Err(IllegalArgumentException::new("The Integer did not match either specified value"));
	}

	/// Converts an Integer to a boolean specifying the conversion values.
	/// <pre>
	/// BooleanUtils.toBoolean(Integer.valueOf(0), Integer.valueOf(1), Integer.valueOf(0)) = false
	/// BooleanUtils.toBoolean(Integer.valueOf(1), Integer.valueOf(1), Integer.valueOf(0)) = true
	/// BooleanUtils.toBoolean(Integer.valueOf(2), Integer.valueOf(1), Integer.valueOf(2)) = false
	/// BooleanUtils.toBoolean(Integer.valueOf(2), Integer.valueOf(2), Integer.valueOf(0)) = true
	/// BooleanUtils.toBoolean(null, null, Integer.valueOf(0))                     = true
	/// </pre>
	/// @param value  the Integer to convert
	/// @param trueValue  the value to match for {@code true}, may be {@code null}
	/// @param falseValue  the value to match for {@code false}, may be {@code null}
	/// @return {@code true} or {@code false}
	/// @throws IllegalArgumentException if no match
	pub fn to_boolean(value: &java::lang::Integer, true_value: &java::lang::Integer, false_value: &java::lang::Integer) -> bool {
		if value == null {
			if true_value == null {
				return true;
			}
			if false_value == null {
				return false;
			}
		} else if value.equals(true_value) {
			return true;
		} else if value.equals(false_value) {
			return false;
		}
		return Err(IllegalArgumentException::new("The Integer did not match either specified value"));
	}

	/// Converts a String to a boolean (optimized for performance).
	/// <p>{@code 'true'}, {@code 'on'}, {@code 'y'}, {@code 't'} or {@code 'yes'}
	/// (case insensitive) will return {@code true}. Otherwise,
	/// {@code false} is returned.</p>
	/// <p>This method performs 4 times faster (JDK1.4) than
	/// {@code Boolean.valueOf(String)}. However, this method accepts
	/// 'on' and 'yes', 't', 'y' as true values.
	/// <pre>
	/// BooleanUtils.toBoolean(null)    = false
	/// BooleanUtils.toBoolean("true")  = true
	/// BooleanUtils.toBoolean("TRUE")  = true
	/// BooleanUtils.toBoolean("tRUe")  = true
	/// BooleanUtils.toBoolean("on")    = true
	/// BooleanUtils.toBoolean("yes")   = true
	/// BooleanUtils.toBoolean("false") = false
	/// BooleanUtils.toBoolean("x gti") = false
	/// BooleanUtils.toBoolean("y") = true
	/// BooleanUtils.toBoolean("n") = false
	/// BooleanUtils.toBoolean("t") = true
	/// BooleanUtils.toBoolean("f") = false
	/// </pre>
	/// @param str  the String to check
	/// @return the boolean value of the string, {@code false} if no match or the String is null
	pub fn to_boolean(str: &java::lang::String) -> bool {
		return crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::to_boolean_object(str) == Boolean::TRUE;
	}

	/// Converts a String to a Boolean throwing an exception if no match found.
	/// <pre>
	/// BooleanUtils.toBoolean("true", "true", "false")  = true
	/// BooleanUtils.toBoolean("false", "true", "false") = false
	/// </pre>
	/// @param str  the String to check
	/// @param trueString  the String to match for {@code true} (case-sensitive), may be {@code null}
	/// @param falseString  the String to match for {@code false} (case-sensitive), may be {@code null}
	/// @return the boolean value of the string
	/// @throws IllegalArgumentException if the String doesn't match
	pub fn to_boolean(str: &java::lang::String, true_string: &java::lang::String, false_string: &java::lang::String) -> bool {
		if str == true_string {
			return true;
		}
		if str == false_string {
			return false;
		}
		if str != null {
			if str.equals(true_string) {
				return true;
			}
			if str.equals(false_string) {
				return false;
			}
		}
		return Err(IllegalArgumentException::new("The String did not match either specified value"));
	}

	/// Converts a Boolean to a boolean handling {@code null}.
	/// <pre>
	/// BooleanUtils.toBooleanDefaultIfNull(Boolean.TRUE, false)  = true
	/// BooleanUtils.toBooleanDefaultIfNull(Boolean.TRUE, true)   = true
	/// BooleanUtils.toBooleanDefaultIfNull(Boolean.FALSE, true)  = false
	/// BooleanUtils.toBooleanDefaultIfNull(Boolean.FALSE, false) = false
	/// BooleanUtils.toBooleanDefaultIfNull(null, true)           = true
	/// BooleanUtils.toBooleanDefaultIfNull(null, false)          = false
	/// </pre>
	/// @param bool  the boolean object to convert to primitive
	/// @param valueIfNull  the boolean value to return if the parameter {@code bool} is {@code null}
	/// @return {@code true} or {@code false}
	pub fn to_boolean_default_if_null(bool: &java::lang::Boolean, value_if_null: bool) -> bool {
		if bool == null {
			return value_if_null;
		}
		return bool.booleanValue();
	}

	/// Converts an int to a Boolean using the convention that {@code zero}
	/// is {@code false}, everything else is {@code true}.
	/// <pre>
	/// BooleanUtils.toBoolean(0) = Boolean.FALSE
	/// BooleanUtils.toBoolean(1) = Boolean.TRUE
	/// BooleanUtils.toBoolean(2) = Boolean.TRUE
	/// </pre>
	/// @param value  the int to convert
	/// @return Boolean.TRUE if non-zero, Boolean.FALSE if zero,
	/// {@code null} if {@code null}
	pub fn to_boolean_object(value: i32) -> java::lang::Boolean {
		return if value == 0 { Boolean::FALSE } else { Boolean::TRUE };
	}

	/// Converts an int to a Boolean specifying the conversion values.
	/// <p>NOTE: This method may return {@code null} and may throw a {@link NullPointerException}
	/// if unboxed to a {@code boolean}.</p>
	/// <p>The checks are done first for the {@code trueValue}, then for the {@code falseValue} and
	/// finally for the {@code nullValue}.</p>
	/// <pre>
	/// BooleanUtils.toBooleanObject(0, 0, 2, 3) = Boolean.TRUE
	/// BooleanUtils.toBooleanObject(0, 0, 0, 3) = Boolean.TRUE
	/// BooleanUtils.toBooleanObject(0, 0, 0, 0) = Boolean.TRUE
	/// BooleanUtils.toBooleanObject(2, 1, 2, 3) = Boolean.FALSE
	/// BooleanUtils.toBooleanObject(2, 1, 2, 2) = Boolean.FALSE
	/// BooleanUtils.toBooleanObject(3, 1, 2, 3) = null
	/// </pre>
	/// @param value  the Integer to convert
	/// @param trueValue  the value to match for {@code true}
	/// @param falseValue  the value to match for {@code false}
	/// @param nullValue  the value to match for {@code null}
	/// @return Boolean.TRUE, Boolean.FALSE, or {@code null}
	/// @throws IllegalArgumentException if no match
	pub fn to_boolean_object(value: i32, true_value: i32, false_value: i32, null_value: i32) -> java::lang::Boolean {
		if value == true_value {
			return Boolean::TRUE;
		}
		if value == false_value {
			return Boolean::FALSE;
		}
		if value == null_value {
			unimplemented!();
		}
		return Err(IllegalArgumentException::new("The Integer did not match any specified value"));
	}

	/// Converts an Integer to a Boolean using the convention that {@code zero}
	/// is {@code false}, every other numeric value is {@code true}.
	/// <p>{@code null} will be converted to {@code null}.</p>
	/// <p>NOTE: This method may return {@code null} and may throw a {@link NullPointerException}
	/// if unboxed to a {@code boolean}.</p>
	/// <pre>
	/// BooleanUtils.toBooleanObject(Integer.valueOf(0))    = Boolean.FALSE
	/// BooleanUtils.toBooleanObject(Integer.valueOf(1))    = Boolean.TRUE
	/// BooleanUtils.toBooleanObject(Integer.valueOf(null)) = null
	/// </pre>
	/// @param value  the Integer to convert
	/// @return Boolean.TRUE if non-zero, Boolean.FALSE if zero,
	/// {@code null} if {@code null} input
	pub fn to_boolean_object(value: &java::lang::Integer) -> java::lang::Boolean {
		if value == null {
			unimplemented!();
		}
		return if value.intValue() == 0 { Boolean::FALSE } else { Boolean::TRUE };
	}

	/// Converts an Integer to a Boolean specifying the conversion values.
	/// <p>NOTE: This method may return {@code null} and may throw a {@link NullPointerException}
	/// if unboxed to a {@code boolean}.</p>
	/// <p>The checks are done first for the {@code trueValue}, then for the {@code falseValue} and
	/// finally for the {@code nullValue}.</p>
	/// *
	/// <pre>
	/// BooleanUtils.toBooleanObject(Integer.valueOf(0), Integer.valueOf(0), Integer.valueOf(2), Integer.valueOf(3)) = Boolean.TRUE
	/// BooleanUtils.toBooleanObject(Integer.valueOf(0), Integer.valueOf(0), Integer.valueOf(0), Integer.valueOf(3)) = Boolean.TRUE
	/// BooleanUtils.toBooleanObject(Integer.valueOf(0), Integer.valueOf(0), Integer.valueOf(0), Integer.valueOf(0)) = Boolean.TRUE
	/// BooleanUtils.toBooleanObject(Integer.valueOf(2), Integer.valueOf(1), Integer.valueOf(2), Integer.valueOf(3)) = Boolean.FALSE
	/// BooleanUtils.toBooleanObject(Integer.valueOf(2), Integer.valueOf(1), Integer.valueOf(2), Integer.valueOf(2)) = Boolean.FALSE
	/// BooleanUtils.toBooleanObject(Integer.valueOf(3), Integer.valueOf(1), Integer.valueOf(2), Integer.valueOf(3)) = null
	/// </pre>
	/// @param value  the Integer to convert
	/// @param trueValue  the value to match for {@code true}, may be {@code null}
	/// @param falseValue  the value to match for {@code false}, may be {@code null}
	/// @param nullValue  the value to match for {@code null}, may be {@code null}
	/// @return Boolean.TRUE, Boolean.FALSE, or {@code null}
	/// @throws IllegalArgumentException if no match
	pub fn to_boolean_object(value: &java::lang::Integer, true_value: &java::lang::Integer, false_value: &java::lang::Integer, null_value: &java::lang::Integer) -> java::lang::Boolean {
		if value == null {
			if true_value == null {
				return Boolean::TRUE;
			}
			if false_value == null {
				return Boolean::FALSE;
			}
			if null_value == null {
				unimplemented!();
			}
		} else if value.equals(true_value) {
			return Boolean::TRUE;
		} else if value.equals(false_value) {
			return Boolean::FALSE;
		} else if value.equals(null_value) {
			unimplemented!();
		}
		return Err(IllegalArgumentException::new("The Integer did not match any specified value"));
	}

	/// Converts a String to a Boolean.
	/// <p>{@code 'true'}, {@code 'on'}, {@code 'y'}, {@code 't'}, {@code 'yes'}
	/// or {@code '1'} (case insensitive) will return {@code true}.
	/// {@code 'false'}, {@code 'off'}, {@code 'n'}, {@code 'f'}, {@code 'no'}
	/// or {@code '0'} (case insensitive) will return {@code false}.
	/// Otherwise, {@code null} is returned.</p>
	/// <p>NOTE: This method may return {@code null} and may throw a {@link NullPointerException}
	/// if unboxed to a {@code boolean}.</p>
	/// <pre>
	/// // Case is not significant
	/// BooleanUtils.toBooleanObject(null)    = null
	/// BooleanUtils.toBooleanObject("true")  = Boolean.TRUE
	/// BooleanUtils.toBooleanObject("T")     = Boolean.TRUE // i.e. T[RUE]
	/// BooleanUtils.toBooleanObject("false") = Boolean.FALSE
	/// BooleanUtils.toBooleanObject("f")     = Boolean.FALSE // i.e. f[alse]
	/// BooleanUtils.toBooleanObject("No")    = Boolean.FALSE
	/// BooleanUtils.toBooleanObject("n")     = Boolean.FALSE // i.e. n[o]
	/// BooleanUtils.toBooleanObject("on")    = Boolean.TRUE
	/// BooleanUtils.toBooleanObject("ON")    = Boolean.TRUE
	/// BooleanUtils.toBooleanObject("off")   = Boolean.FALSE
	/// BooleanUtils.toBooleanObject("oFf")   = Boolean.FALSE
	/// BooleanUtils.toBooleanObject("yes")   = Boolean.TRUE
	/// BooleanUtils.toBooleanObject("Y")     = Boolean.TRUE // i.e. Y[ES]
	/// BooleanUtils.toBooleanObject("1")     = Boolean.TRUE
	/// BooleanUtils.toBooleanObject("0")     = Boolean.FALSE
	/// BooleanUtils.toBooleanObject("blue")  = null
	/// BooleanUtils.toBooleanObject("true ") = null // trailing space (too long)
	/// BooleanUtils.toBooleanObject("ono")   = null // does not match on or no
	/// </pre>
	/// @param str  the String to check; upper and lower case are treated as the same
	/// @return the Boolean value of the string, {@code null} if no match or {@code null} input
	pub fn to_boolean_object(str: &java::lang::String) -> java::lang::Boolean {
		// 'true'/'TRUE' match 4 times slower, 'tRUE'/'True' 7 times slower.
		if str == crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::TRUE {
			return Boolean::TRUE;
		}
		if str == null {
			unimplemented!();
		}
		match str.length() {
			1 => {
				/* final */ let ch0: char = str.charAt(0);
				if ch0 == 'y' || ch0 == 'Y' || ch0 == 't' || ch0 == 'T' || ch0 == '1' {
					return Boolean::TRUE;
				}
				if ch0 == 'n' || ch0 == 'N' || ch0 == 'f' || ch0 == 'F' || ch0 == '0' {
					return Boolean::FALSE;
				}
			},
			2 => {
				/* final */ let ch0: char = str.charAt(0);
				/* final */ let ch1: char = str.charAt(1);
				if (ch0 == 'o' || ch0 == 'O') && (ch1 == 'n' || ch1 == 'N') {
					return Boolean::TRUE;
				}
				if (ch0 == 'n' || ch0 == 'N') && (ch1 == 'o' || ch1 == 'O') {
					return Boolean::FALSE;
				}
			},
			3 => {
				/* final */ let ch0: char = str.charAt(0);
				/* final */ let ch1: char = str.charAt(1);
				/* final */ let ch2: char = str.charAt(2);
				if (ch0 == 'y' || ch0 == 'Y') && (ch1 == 'e' || ch1 == 'E') && (ch2 == 's' || ch2 == 'S') {
					return Boolean::TRUE;
				}
				if (ch0 == 'o' || ch0 == 'O') && (ch1 == 'f' || ch1 == 'F') && (ch2 == 'f' || ch2 == 'F') {
					return Boolean::FALSE;
				}
			},
			4 => {
				/* final */ let ch0: char = str.charAt(0);
				/* final */ let ch1: char = str.charAt(1);
				/* final */ let ch2: char = str.charAt(2);
				/* final */ let ch3: char = str.charAt(3);
				if (ch0 == 't' || ch0 == 'T') && (ch1 == 'r' || ch1 == 'R') && (ch2 == 'u' || ch2 == 'U') && (ch3 == 'e' || ch3 == 'E') {
					return Boolean::TRUE;
				}
			},
			5 => {
				/* final */ let ch0: char = str.charAt(0);
				/* final */ let ch1: char = str.charAt(1);
				/* final */ let ch2: char = str.charAt(2);
				/* final */ let ch3: char = str.charAt(3);
				/* final */ let ch4: char = str.charAt(4);
				if (ch0 == 'f' || ch0 == 'F') && (ch1 == 'a' || ch1 == 'A') && (ch2 == 'l' || ch2 == 'L') && (ch3 == 's' || ch3 == 'S') && (ch4 == 'e' || ch4 == 'E') {
					return Boolean::FALSE;
				}
			},
			_ => {
			}
		}
		unimplemented!();
	}

	/// Converts a String to a Boolean throwing an exception if no match.
	/// <p>NOTE: This method may return {@code null} and may throw a {@link NullPointerException}
	/// if unboxed to a {@code boolean}.</p>
	/// <pre>
	/// BooleanUtils.toBooleanObject("true", "true", "false", "null")   = Boolean.TRUE
	/// BooleanUtils.toBooleanObject(null, null, "false", "null")       = Boolean.TRUE
	/// BooleanUtils.toBooleanObject(null, null, null, "null")          = Boolean.TRUE
	/// BooleanUtils.toBooleanObject(null, null, null, null)            = Boolean.TRUE
	/// BooleanUtils.toBooleanObject("false", "true", "false", "null")  = Boolean.FALSE
	/// BooleanUtils.toBooleanObject("false", "true", "false", "false") = Boolean.FALSE
	/// BooleanUtils.toBooleanObject(null, "true", null, "false")       = Boolean.FALSE
	/// BooleanUtils.toBooleanObject(null, "true", null, null)          = Boolean.FALSE
	/// BooleanUtils.toBooleanObject("null", "true", "false", "null")   = null
	/// </pre>
	/// @param str  the String to check
	/// @param trueString  the String to match for {@code true} (case-sensitive), may be {@code null}
	/// @param falseString  the String to match for {@code false} (case-sensitive), may be {@code null}
	/// @param nullString  the String to match for {@code null} (case-sensitive), may be {@code null}
	/// @return the Boolean value of the string, {@code null} if either the String matches {@code nullString}
	/// or if {@code null} input and {@code nullString} is {@code null}
	/// @throws IllegalArgumentException if the String doesn't match
	pub fn to_boolean_object(str: &java::lang::String, true_string: &java::lang::String, false_string: &java::lang::String, null_string: &java::lang::String) -> java::lang::Boolean {
		if str == null {
			if true_string == null {
				return Boolean::TRUE;
			}
			if false_string == null {
				return Boolean::FALSE;
			}
			if null_string == null {
				unimplemented!();
			}
		} else if str.equals(true_string) {
			return Boolean::TRUE;
		} else if str.equals(false_string) {
			return Boolean::FALSE;
		} else if str.equals(null_string) {
			unimplemented!();
		}
		// no match
		return Err(IllegalArgumentException::new("The String did not match any specified value"));
	}

	/// Converts a boolean to an int using the convention that
	/// {@code true} is {@code 1} and {@code false} is {@code 0}.
	/// <pre>
	/// BooleanUtils.toInteger(true)  = 1
	/// BooleanUtils.toInteger(false) = 0
	/// </pre>
	/// @param bool  the boolean to convert
	/// @return one if {@code true}, zero if {@code false}
	pub fn to_integer(bool: bool) -> i32 {
		return if bool { 1 } else { 0 };
	}

	/// Converts a boolean to an int specifying the conversion values.
	/// <pre>
	/// BooleanUtils.toInteger(true, 1, 0)  = 1
	/// BooleanUtils.toInteger(false, 1, 0) = 0
	/// </pre>
	/// @param bool  the to convert
	/// @param trueValue  the value to return if {@code true}
	/// @param falseValue  the value to return if {@code false}
	/// @return the appropriate value
	pub fn to_integer(bool: bool, true_value: i32, false_value: i32) -> i32 {
		return if bool { true_value } else { false_value };
	}

	/// Converts a Boolean to an int specifying the conversion values.
	/// <pre>
	/// BooleanUtils.toInteger(Boolean.TRUE, 1, 0, 2)  = 1
	/// BooleanUtils.toInteger(Boolean.FALSE, 1, 0, 2) = 0
	/// BooleanUtils.toInteger(null, 1, 0, 2)          = 2
	/// </pre>
	/// @param bool  the Boolean to convert
	/// @param trueValue  the value to return if {@code true}
	/// @param falseValue  the value to return if {@code false}
	/// @param nullValue  the value to return if {@code null}
	/// @return the appropriate value
	pub fn to_integer(bool: &java::lang::Boolean, true_value: i32, false_value: i32, null_value: i32) -> i32 {
		if bool == null {
			return null_value;
		}
		return if bool.booleanValue() { true_value } else { false_value };
	}

	/// Converts a boolean to an Integer using the convention that
	/// {@code true} is {@code 1} and {@code false} is {@code 0}.
	/// <pre>
	/// BooleanUtils.toIntegerObject(true)  = Integer.valueOf(1)
	/// BooleanUtils.toIntegerObject(false) = Integer.valueOf(0)
	/// </pre>
	/// @param bool  the boolean to convert
	/// @return one if {@code true}, zero if {@code false}
	pub fn to_integer_object(bool: bool) -> java::lang::Integer {
		return if bool { crate::org::apache::commons::lang3::math::number_utils::INTEGER_ONE } else { crate::org::apache::commons::lang3::math::number_utils::INTEGER_ZERO };
	}

	/// Converts a boolean to an Integer specifying the conversion values.
	/// <pre>
	/// BooleanUtils.toIntegerObject(true, Integer.valueOf(1), Integer.valueOf(0))  = Integer.valueOf(1)
	/// BooleanUtils.toIntegerObject(false, Integer.valueOf(1), Integer.valueOf(0)) = Integer.valueOf(0)
	/// </pre>
	/// @param bool  the to convert
	/// @param trueValue  the value to return if {@code true}, may be {@code null}
	/// @param falseValue  the value to return if {@code false}, may be {@code null}
	/// @return the appropriate value
	pub fn to_integer_object(bool: bool, true_value: &java::lang::Integer, false_value: &java::lang::Integer) -> java::lang::Integer {
		return if bool { true_value } else { false_value };
	}

	/// Converts a Boolean to an Integer using the convention that
	/// {@code zero} is {@code false}.
	/// <p>{@code null} will be converted to {@code null}.</p>
	/// <pre>
	/// BooleanUtils.toIntegerObject(Boolean.TRUE)  = Integer.valueOf(1)
	/// BooleanUtils.toIntegerObject(Boolean.FALSE) = Integer.valueOf(0)
	/// </pre>
	/// @param bool  the Boolean to convert
	/// @return one if Boolean.TRUE, zero if Boolean.FALSE, {@code null} if {@code null}
	pub fn to_integer_object(bool: &java::lang::Boolean) -> java::lang::Integer {
		if bool == null {
			unimplemented!();
		}
		return if bool.booleanValue() { crate::org::apache::commons::lang3::math::number_utils::INTEGER_ONE } else { crate::org::apache::commons::lang3::math::number_utils::INTEGER_ZERO };
	}

	/// Converts a Boolean to an Integer specifying the conversion values.
	/// <pre>
	/// BooleanUtils.toIntegerObject(Boolean.TRUE, Integer.valueOf(1), Integer.valueOf(0), Integer.valueOf(2))  = Integer.valueOf(1)
	/// BooleanUtils.toIntegerObject(Boolean.FALSE, Integer.valueOf(1), Integer.valueOf(0), Integer.valueOf(2)) = Integer.valueOf(0)
	/// BooleanUtils.toIntegerObject(null, Integer.valueOf(1), Integer.valueOf(0), Integer.valueOf(2))          = Integer.valueOf(2)
	/// </pre>
	/// @param bool  the Boolean to convert
	/// @param trueValue  the value to return if {@code true}, may be {@code null}
	/// @param falseValue  the value to return if {@code false}, may be {@code null}
	/// @param nullValue  the value to return if {@code null}, may be {@code null}
	/// @return the appropriate value
	pub fn to_integer_object(bool: &java::lang::Boolean, true_value: &java::lang::Integer, false_value: &java::lang::Integer, null_value: &java::lang::Integer) -> java::lang::Integer {
		if bool == null {
			return null_value;
		}
		return if bool.booleanValue() { true_value } else { false_value };
	}

	/// Converts a boolean to a String returning one of the input Strings.
	/// <pre>
	/// BooleanUtils.toString(true, "true", "false")   = "true"
	/// BooleanUtils.toString(false, "true", "false")  = "false"
	/// </pre>
	/// @param bool  the Boolean to check
	/// @param trueString  the String to return if {@code true}, may be {@code null}
	/// @param falseString  the String to return if {@code false}, may be {@code null}
	/// @return one of the two input Strings
	pub fn to_string(bool: bool, true_string: &java::lang::String, false_string: &java::lang::String) -> java::lang::String {
		return if bool { true_string } else { false_string };
	}

	/// Converts a Boolean to a String returning one of the input Strings.
	/// <pre>
	/// BooleanUtils.toString(Boolean.TRUE, "true", "false", null)   = "true"
	/// BooleanUtils.toString(Boolean.FALSE, "true", "false", null)  = "false"
	/// BooleanUtils.toString(null, "true", "false", null)           = null;
	/// </pre>
	/// @param bool  the Boolean to check
	/// @param trueString  the String to return if {@code true}, may be {@code null}
	/// @param falseString  the String to return if {@code false}, may be {@code null}
	/// @param nullString  the String to return if {@code null}, may be {@code null}
	/// @return one of the three input Strings
	pub fn to_string(bool: &java::lang::Boolean, true_string: &java::lang::String, false_string: &java::lang::String, null_string: &java::lang::String) -> java::lang::String {
		if bool == null {
			return null_string;
		}
		return if bool.booleanValue() { true_string } else { false_string };
	}

	/// Converts a boolean to a String returning {@code 'on'}
	/// or {@code 'off'}.
	/// <pre>
	/// BooleanUtils.toStringOnOff(true)   = "on"
	/// BooleanUtils.toStringOnOff(false)  = "off"
	/// </pre>
	/// @param bool  the Boolean to check
	/// @return {@code 'on'}, {@code 'off'}, or {@code null}
	pub fn to_string_on_off(bool: bool) -> java::lang::String {
		return crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::to_string(bool, crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::ON, crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::OFF);
	}

	/// Converts a Boolean to a String returning {@code 'on'},
	/// {@code 'off'}, or {@code null}.
	/// <pre>
	/// BooleanUtils.toStringOnOff(Boolean.TRUE)  = "on"
	/// BooleanUtils.toStringOnOff(Boolean.FALSE) = "off"
	/// BooleanUtils.toStringOnOff(null)          = null;
	/// </pre>
	/// @param bool  the Boolean to check
	/// @return {@code 'on'}, {@code 'off'}, or {@code null}
	pub fn to_string_on_off(bool: &java::lang::Boolean) -> java::lang::String {
		return crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::to_string(bool, crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::ON, crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::OFF, null);
	}

	/// Converts a boolean to a String returning {@code 'true'}
	/// or {@code 'false'}.
	/// <pre>
	/// BooleanUtils.toStringTrueFalse(true)   = "true"
	/// BooleanUtils.toStringTrueFalse(false)  = "false"
	/// </pre>
	/// @param bool  the Boolean to check
	/// @return {@code 'true'}, {@code 'false'}, or {@code null}
	pub fn to_string_true_false(bool: bool) -> java::lang::String {
		return crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::to_string(bool, crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::TRUE, crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::FALSE);
	}

	/// Converts a Boolean to a String returning {@code 'true'},
	/// {@code 'false'}, or {@code null}.
	/// <pre>
	/// BooleanUtils.toStringTrueFalse(Boolean.TRUE)  = "true"
	/// BooleanUtils.toStringTrueFalse(Boolean.FALSE) = "false"
	/// BooleanUtils.toStringTrueFalse(null)          = null;
	/// </pre>
	/// @param bool  the Boolean to check
	/// @return {@code 'true'}, {@code 'false'}, or {@code null}
	pub fn to_string_true_false(bool: &java::lang::Boolean) -> java::lang::String {
		return crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::to_string(bool, crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::TRUE, crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::FALSE, null);
	}

	/// Converts a boolean to a String returning {@code 'yes'}
	/// or {@code 'no'}.
	/// <pre>
	/// BooleanUtils.toStringYesNo(true)   = "yes"
	/// BooleanUtils.toStringYesNo(false)  = "no"
	/// </pre>
	/// @param bool  the Boolean to check
	/// @return {@code 'yes'}, {@code 'no'}, or {@code null}
	pub fn to_string_yes_no(bool: bool) -> java::lang::String {
		return crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::to_string(bool, crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::YES, crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::NO);
	}

	/// Converts a Boolean to a String returning {@code 'yes'},
	/// {@code 'no'}, or {@code null}.
	/// <pre>
	/// BooleanUtils.toStringYesNo(Boolean.TRUE)  = "yes"
	/// BooleanUtils.toStringYesNo(Boolean.FALSE) = "no"
	/// BooleanUtils.toStringYesNo(null)          = null;
	/// </pre>
	/// @param bool  the Boolean to check
	/// @return {@code 'yes'}, {@code 'no'}, or {@code null}
	pub fn to_string_yes_no(bool: &java::lang::Boolean) -> java::lang::String {
		return crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::to_string(bool, crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::YES, crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::NO, null);
	}

	/// Returns an unmodifiable list of Booleans {@code [false, true]}.
	/// @return an unmodifiable list of Booleans {@code [false, true]}.
	/// @since 3.13.0
	pub fn values() -> java::util::List {
		return crate::org::apache::commons::lang3::boolean_utils::BOOLEAN_LIST;
	}

	/// Performs an xor on a set of booleans.
	/// <p>
	/// This behaves like an XOR gate;
	/// it returns true if the number of true values is odd,
	/// and false if the number of true values is zero or even.
	/// </p>
	/// <pre>
	/// BooleanUtils.xor(true, true)             = false
	/// BooleanUtils.xor(false, false)           = false
	/// BooleanUtils.xor(true, false)            = true
	/// BooleanUtils.xor(true, false, false)     = true
	/// BooleanUtils.xor(true, true, true)       = true
	/// BooleanUtils.xor(true, true, true, true) = false
	/// </pre>
	/// @param array  an array of {@code boolean}s
	/// @return true if the number of true values in the array is odd; otherwise returns false.
	/// @throws NullPointerException if {@code array} is {@code null}
	/// @throws IllegalArgumentException if {@code array} is empty.
	pub fn xor(array: &[bool]) -> bool {
		ObjectUtils::require_non_empty(array, "array")?;
		// false if the neutral element of the xor operator
		let mut result: bool = false;
		for /* final */ element in array {
			result ^= element;
		}
		return result;
	}

	/// Performs an xor on an array of Booleans.
	/// <pre>
	/// BooleanUtils.xor(Boolean.TRUE, Boolean.TRUE)                 = Boolean.FALSE
	/// BooleanUtils.xor(Boolean.FALSE, Boolean.FALSE)               = Boolean.FALSE
	/// BooleanUtils.xor(Boolean.TRUE, Boolean.FALSE)                = Boolean.TRUE
	/// BooleanUtils.xor(Boolean.TRUE, Boolean.FALSE, Boolean.FALSE) = Boolean.TRUE
	/// BooleanUtils.xor(Boolean.FALSE, null)                        = Boolean.FALSE
	/// BooleanUtils.xor(Boolean.TRUE, null)                         = Boolean.TRUE
	/// </pre>
	/// <p>
	/// Null array elements map to false, like {@code Boolean.parseBoolean(null)} and its callers return false.
	/// </p>
	/// @param array  an array of {@link Boolean}s
	/// @return the result of the xor operations
	/// @throws NullPointerException if {@code array} is {@code null}
	/// @throws IllegalArgumentException if {@code array} is empty.
	pub fn xor(array: &[java::lang::Boolean]) -> java::lang::Boolean {
		ObjectUtils::require_non_empty(array, "array")?;
		return if crate::org::apache::commons::lang3::boolean_utils::BooleanUtils::xor(&ArrayUtils::to_primitive(array))? { Boolean::TRUE } else { Boolean::FALSE };
	}

	pub fn new() -> crate::org::apache::commons::lang3::boolean_utils::BooleanUtils {
		let mut self_ = BooleanUtils;
	// empty
		self_
	}
}

static BOOLEAN_LIST: java::util::List = Collections::unmodifiableList(&Arrays::asList(Boolean::FALSE, Boolean::TRUE));