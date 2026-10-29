use java::util::ArrayList;
use java::util::Arrays;
use java::util::Collections;
use java::util::EnumSet;
use java::util::List;
use java::util::Map;
use java::util::Objects;
use java::util::function::Function;
use java::util::function::ToIntFunction;
use java::util::stream::Collectors;
use java::util::stream::Stream;
use crate::org::apache::commons::lang3::stream::Streams;

/// Provides methods for Java enums.
/// <p>#ThreadSafe#</p>
/// @since 3.0
pub struct EnumUtils;

impl EnumUtils {
	static CANNOT_STORE_S_S_VALUES_IN_S_BITS: String = "Cannot store %s %s values in %s bits";

	static ENUM_CLASS_MUST_BE_DEFINED: String = "EnumClass must be defined.";

	static NULL_ELEMENTS_NOT_PERMITTED: String = "null elements not permitted";

	static S_DOES_NOT_SEEM_TO_BE_AN_ENUM_TYPE: String = "%s does not seem to be an Enum type";

	/// Validate {@code enumClass}.
	/// @param <E> the type of the enumeration.
	/// @param enumClass to check.
	/// @return {@code enumClass}.
	/// @throws NullPointerException if {@code enumClass} is {@code null}.
	/// @throws IllegalArgumentException if {@code enumClass} is not an enum class.
	/// @since 3.2
	fn as_enum<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/) -> /* Java */ java::lang::Class /**/ {
		Objects::requireNonNull(enum_class, self.ENUM_CLASS_MUST_BE_DEFINED);
		Validate::is_true(&enum_class.isEnum(), self.S_DOES_NOT_SEEM_TO_BE_AN_ENUM_TYPE, enum_class)?;
		return enum_class;
	}

	/// Validate that {@code enumClass} is compatible with representation in a {@code long}.
	/// @param <E> the type of the enumeration.
	/// @param enumClass to check.
	/// @return {@code enumClass}.
	/// @throws NullPointerException if {@code enumClass} is {@code null}.
	/// @throws IllegalArgumentException if {@code enumClass} is not an enum class or has more than 64 values.
	/// @since 3.0.1
	fn check_bit_vectorable<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/) -> /* Java */ java::lang::Class /**/ {
		/* final */ let constants: [E; _] = org::apache::commons::lang3::enum_utils::EnumUtils::as_enum(enum_class)?.getEnumConstants();
		Validate::is_true(constants.length <= Long::SIZE, self.CANNOT_STORE_S_S_VALUES_IN_S_BITS, &Integer::valueOf(constants.length), &enum_class.getSimpleName(), &Integer::valueOf(Long::SIZE))?;
		return enum_class;
	}

	/// Creates a long bit vector representation of the given array of Enum values.
	/// <p>This generates a value that is usable by {@link EnumUtils#processBitVector}.</p>
	/// <p>Do not use this method if you have more than 64 values in your Enum, as this
	/// would create a value greater than a long can hold.</p>
	/// @param enumClass the class of the enum we are working with, not {@code null}.
	/// @param values    the values we want to convert, not {@code null}.
	/// @param <E>       the type of the enumeration.
	/// @return a long whose value provides a binary representation of the given set of enum values.
	/// @throws NullPointerException if {@code enumClass} or {@code values} is {@code null}.
	/// @throws IllegalArgumentException if {@code enumClass} is not an enum class or has more than 64 values.
	/// @since 3.0.1
	/// @see #generateBitVectors(Class, Iterable)
	pub fn generate_bit_vector<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, values: &[E]) -> i64 {
		Validate::no_null_elements(values);
		return org::apache::commons::lang3::enum_utils::EnumUtils::generate_bit_vector(enum_class, &Arrays::asList(values));
	}

	/// Creates a long bit vector representation of the given subset of an Enum.
	/// <p>This generates a value that is usable by {@link EnumUtils#processBitVector}.</p>
	/// <p>Do not use this method if you have more than 64 values in your Enum, as this
	/// would create a value greater than a long can hold.</p>
	/// @param enumClass the class of the enum we are working with, not {@code null}.
	/// @param values    the values we want to convert, not {@code null}, neither containing {@code null}.
	/// @param <E>       the type of the enumeration.
	/// @return a long whose value provides a binary representation of the given set of enum values.
	/// @throws NullPointerException if {@code enumClass} or {@code values} is {@code null}.
	/// @throws IllegalArgumentException if {@code enumClass} is not an enum class or has more than 64 values,
	/// or if any {@code values} {@code null}.
	/// @since 3.0.1
	/// @see #generateBitVectors(Class, Iterable)
	pub fn generate_bit_vector<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, values: &/* Java */ java::lang::Iterable /**/) -> i64 {
		org::apache::commons::lang3::enum_utils::EnumUtils::check_bit_vectorable(enum_class)?;
		Objects::requireNonNull(values, "values");
		let mut total: i64 = 0;
		for /* final */ constant in values {
			Objects::requireNonNull(constant, self.NULL_ELEMENTS_NOT_PERMITTED);
			total |= 1 << constant.ordinal();
		}
		return total;
	}

	/// Creates a bit vector representation of the given subset of an Enum using as many {@code long}s as needed.
	/// <p>This generates a value that is usable by {@link EnumUtils#processBitVectors}.</p>
	/// <p>Use this method if you have more than 64 values in your Enum.</p>
	/// @param enumClass the class of the enum we are working with, not {@code null}.
	/// @param values    the values we want to convert, not {@code null}, neither containing {@code null}.
	/// @param <E>       the type of the enumeration.
	/// @return a long[] whose values provide a binary representation of the given set of enum values
	/// with the least significant digits rightmost.
	/// @throws NullPointerException if {@code enumClass} or {@code values} is {@code null}.
	/// @throws IllegalArgumentException if {@code enumClass} is not an enum class, or if any {@code values} {@code null}.
	/// @since 3.2
	pub fn generate_bit_vectors<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, values: &[E]) -> &[i64] {
		org::apache::commons::lang3::enum_utils::EnumUtils::as_enum(enum_class)?;
		Validate::no_null_elements(values);
		/* final */ let condensed: EnumSet<E> = EnumSet::noneOf(enum_class);
		Collections::addAll(condensed, values);
		/* final */ let result: [i64; (enum_class.getEnumConstants().length - 1) / Long::SIZE + 1] = [0; (enum_class.getEnumConstants().length - 1) / Long::SIZE + 1];
		for /* final */ value in condensed {
			result[value.ordinal() / Long::SIZE] |= 1 << value.ordinal() % Long::SIZE;
		}
		ArrayUtils::reverse(result);
		return result;
	}

	/// Creates a bit vector representation of the given subset of an Enum using as many {@code long}s as needed.
	/// <p>This generates a value that is usable by {@link EnumUtils#processBitVectors}.</p>
	/// <p>Use this method if you have more than 64 values in your Enum.</p>
	/// @param enumClass the class of the enum we are working with, not {@code null}.
	/// @param values    the values we want to convert, not {@code null}, neither containing {@code null}.
	/// @param <E>       the type of the enumeration.
	/// @return a long[] whose values provide a binary representation of the given set of enum values
	/// with the least significant digits rightmost.
	/// @throws NullPointerException if {@code enumClass} or {@code values} is {@code null}.
	/// @throws IllegalArgumentException if {@code enumClass} is not an enum class, or if any {@code values} {@code null}.
	/// @since 3.2
	pub fn generate_bit_vectors<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, values: &/* Java */ java::lang::Iterable /**/) -> &[i64] {
		org::apache::commons::lang3::enum_utils::EnumUtils::as_enum(enum_class)?;
		Objects::requireNonNull(values, "values");
		/* final */ let condensed: EnumSet<E> = EnumSet::noneOf(enum_class);
		values.forEach(|constant| condensed.add(&Objects::requireNonNull(constant, self.NULL_ELEMENTS_NOT_PERMITTED)));
		/* final */ let result: [i64; (enum_class.getEnumConstants().length - 1) / Long::SIZE + 1] = [0; (enum_class.getEnumConstants().length - 1) / Long::SIZE + 1];
		for /* final */ value in condensed {
			result[value.ordinal() / Long::SIZE] |= 1 << value.ordinal() % Long::SIZE;
		}
		ArrayUtils.reverse(result);
		return result;
	}

	/// Gets the enum for the class, returning {@code null} if not found.
	/// <p>This method differs from {@link Enum#valueOf} in that it does not throw an exception
	/// for an invalid enum name.</p>
	/// @param <E> the type of the enumeration.
	/// @param enumClass  the class of the enum to query, not null.
	/// @param enumName   the enum name, null returns null.
	/// @return the enum, null if not found.
	pub fn get_enum<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, enum_name: String) -> E {
		return org::apache::commons::lang3::enum_utils::EnumUtils::get_enum(enum_class, enum_name, null);
	}

	/// Gets the enum for the class, returning {@code defaultEnum} if not found.
	/// <p>This method differs from {@link Enum#valueOf} in that it does not throw an exception
	/// for an invalid enum name.</p>
	/// @param <E> the type of the enumeration.
	/// @param enumClass   the class of the enum to query, null returns default enum.
	/// @param enumName    the enum name, null returns default enum.
	/// @param defaultEnum the default enum.
	/// @return the enum, default enum if not found.
	/// @since 3.10
	pub fn get_enum<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, enum_name: String, default_enum: E) -> E {
		if enum_class == null || enum_name == null {
			return default_enum;
		}
		let r0 = 'try0: {
			return Enum::valueOf(enum_class, enum_name);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ IllegalArgumentException) => {
				return default_enum;
			},
			Err(_) => {
				return default_enum;
			},
			Ok(_) => {
				return Enum::valueOf(enum_class, enum_name);
			}
		}
	}

	/// Gets the enum for the class, returning {@code null} if not found.
	/// <p>This method differs from {@link Enum#valueOf} in that it does not throw an exception
	/// for an invalid enum name and performs case insensitive matching of the name.</p>
	/// @param <E>         the type of the enumeration.
	/// @param enumClass   the class of the enum to query, may be null.
	/// @param enumName    the enum name, null returns null.
	/// @return the enum, null if not found.
	/// @since 3.8
	pub fn get_enum_ignore_case<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, enum_name: String) -> E {
		return org::apache::commons::lang3::enum_utils::EnumUtils::get_enum_ignore_case(enum_class, enum_name, null);
	}

	/// Gets the enum for the class, returning {@code defaultEnum} if not found.
	/// <p>This method differs from {@link Enum#valueOf} in that it does not throw an exception
	/// for an invalid enum name and performs case insensitive matching of the name.</p>
	/// @param <E>         the type of the enumeration.
	/// @param enumClass   the class of the enum to query, null returns default enum.
	/// @param enumName    the enum name, null returns default enum.
	/// @param defaultEnum the default enum.
	/// @return the enum, default enum if not found.
	/// @since 3.10
	pub fn get_enum_ignore_case<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, enum_name: String, default_enum: E) -> E {
		return org::apache::commons::lang3::enum_utils::EnumUtils::get_first_enum_ignore_case(enum_class, enum_name, Enum::name, default_enum);
	}

	/// Gets the {@link List} of enums.
	/// <p>This method is useful when you need a list of enums rather than an array.</p>
	/// @param <E> the type of the enumeration.
	/// @param enumClass  the class of the enum to query, not null.
	/// @return the modifiable list of enums, never null.
	pub fn get_enum_list<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/) -> Vec<E> {
		return ArrayList::new(&Arrays::asList(&enum_class.getEnumConstants()));
	}

	/// Gets the {@link Map} of enums by name.
	/// <p>This method is useful when you need a map of enums by name.</p>
	/// @param <E> the type of the enumeration.
	/// @param enumClass  the class of the enum to query, not null.
	/// @return the modifiable map of enum names to enums, never null.
	pub fn get_enum_map<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/) -> HashMap<String, E> {
		return org::apache::commons::lang3::enum_utils::EnumUtils::get_enum_map(enum_class, E::name);
	}

	/// Gets the {@link Map} of enums by name.
	/// <p>
	/// This method is useful when you need a map of enums by name.
	/// </p>
	/// @param <E>         the type of enumeration.
	/// @param <K>         the type of the map key.
	/// @param enumClass   the class of the enum to query, not null.
	/// @param keyFunction the function to query for the key, not null.
	/// @return the modifiable map of enums, never null.
	/// @since 3.13.0
	pub fn get_enum_map<E: /* Java */ java::lang::Enum /**/, K>(enum_class: &/* Java */ java::lang::Class /**/, key_function: &/* Java */ java::util::function::Function /**/) -> HashMap<K, E> {
		return org::apache::commons::lang3::enum_utils::EnumUtils::stream(enum_class).collect(&Collectors::toMap(keyFunction::apply, &Function::identity()));
	}

	/// Gets the enum for the class in a system property, returning {@code defaultEnum} if not found.
	/// <p>
	/// This method differs from {@link Enum#valueOf} in that it does not throw an exception for an invalid enum name.
	/// </p>
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param <E>         the type of the enumeration.
	/// @param enumClass   the class of the enum to query, not null.
	/// @param propName    the system property key for the enum name, null returns default enum.
	/// @param defaultEnum the default enum.
	/// @return the enum, default enum if not found.
	/// @since 3.13.0
	pub fn get_enum_system_property<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, prop_name: String, default_enum: E) -> E {
		return org::apache::commons::lang3::enum_utils::EnumUtils::get_enum(enum_class, &SystemProperties::get_property(prop_name), default_enum);
	}

	/// Gets the enum for the class and value, returning {@code defaultEnum} if not found.
	/// <p>
	/// This method differs from {@link Enum#valueOf} in that it does not throw an exception for an invalid enum name and performs case insensitive matching of
	/// the name.
	/// </p>
	/// @param <E>           the type of the enumeration.
	/// @param enumClass     the class of the enum to query, not null.
	/// @param value         the enum name, null returns default enum.
	/// @param toIntFunction the function that gets an int for an enum for comparison to {@code value}.
	/// @param defaultEnum   the default enum.
	/// @return an enum, default enum if not found.
	/// @since 3.18.0
	pub fn get_first_enum<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, value: i32, to_int_function: &/* Java */ java::util::function::ToIntFunction /**/, default_enum: E) -> E {
		if !org::apache::commons::lang3::enum_utils::EnumUtils::is_enum(enum_class) {
			return default_enum;
		}
		return org::apache::commons::lang3::enum_utils::EnumUtils::stream(enum_class).filter(|e| value == to_int_function.applyAsInt(e)).findFirst().orElse(default_enum);
	}

	/// Gets the enum for the class, returning {@code defaultEnum} if not found.
	/// <p>This method differs from {@link Enum#valueOf} in that it does not throw an exception
	/// for an invalid enum name and performs case insensitive matching of the name.</p>
	/// @param <E>         the type of the enumeration.
	/// @param enumClass   the class of the enum to query, null returns default enum.
	/// @param enumName    the enum name, null returns default enum.
	/// @param stringFunction the function that gets the string for an enum for comparison to {@code enumName}.
	/// @param defaultEnum the default enum.
	/// @return an enum, default enum if not found.
	/// @since 3.13.0
	pub fn get_first_enum_ignore_case<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, enum_name: String, string_function: &/* Java */ java::util::function::Function /**/, default_enum: E) -> E {
		if enum_name == null {
			return default_enum;
		}
		return org::apache::commons::lang3::enum_utils::EnumUtils::stream(enum_class).filter(|e| enum_name.equalsIgnoreCase(&string_function.apply(e))).findFirst().orElse(default_enum);
	}

	fn is_enum<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/) -> bool {
		return enum_class != null && enum_class.isEnum();
	}

	/// Checks if the specified name is a valid enum for the class.
	/// <p>
	/// This method differs from {@link Enum#valueOf} in that it checks if the name is a valid enum without needing to catch the exception.
	/// </p>
	/// @param <E>       the type of the enumeration.
	/// @param enumClass the class of the enum to query, null returns false.
	/// @param enumName  the enum name, null returns false.
	/// @return true if the enum name is valid, otherwise false.
	pub fn is_valid_enum<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, enum_name: String) -> bool {
		return org::apache::commons::lang3::enum_utils::EnumUtils::get_enum(enum_class, enum_name) != null;
	}

	/// Checks if the specified name is a valid enum for the class.
	/// <p>
	/// This method differs from {@link Enum#valueOf} in that it checks if the name is a valid enum without needing to catch the exception and performs case
	/// insensitive matching of the name.
	/// </p>
	/// @param <E>       the type of the enumeration.
	/// @param enumClass the class of the enum to query, null returns false.
	/// @param enumName  the enum name, null returns false.
	/// @return true if the enum name is valid, otherwise false.
	/// @since 3.8
	pub fn is_valid_enum_ignore_case<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, enum_name: String) -> bool {
		return org::apache::commons::lang3::enum_utils::EnumUtils::get_enum_ignore_case(enum_class, enum_name) != null;
	}

	/// Convert a long value created by {@link EnumUtils#generateBitVector} into the set of
	/// enum values that it represents.
	/// <p>If you store this value, beware any changes to the enum that would affect ordinal values.</p>
	/// @param enumClass the class of the enum we are working with, not {@code null}.
	/// @param value     the long value representation of a set of enum values.
	/// @param <E>       the type of the enumeration.
	/// @return a set of enum values.
	/// @throws NullPointerException if {@code enumClass} is {@code null}.
	/// @throws IllegalArgumentException if {@code enumClass} is not an enum class or has more than 64 values.
	/// @since 3.0.1
	pub fn process_bit_vector<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, value: i64) -> /* Java */ java::util::EnumSet /**/ {
		return org::apache::commons::lang3::enum_utils::EnumUtils::process_bit_vectors(&org::apache::commons::lang3::enum_utils::EnumUtils::check_bit_vectorable(enum_class)?, value);
	}

	/// Convert a {@code long[]} created by {@link EnumUtils#generateBitVectors} into the set of
	/// enum values that it represents.
	/// <p>If you store this value, beware any changes to the enum that would affect ordinal values.</p>
	/// @param enumClass the class of the enum we are working with, not {@code null}.
	/// @param values     the long[] bearing the representation of a set of enum values, the least significant digits rightmost, not {@code null}.
	/// @param <E>       the type of the enumeration.
	/// @return a set of enum values.
	/// @throws NullPointerException if {@code enumClass} is {@code null}.
	/// @throws IllegalArgumentException if {@code enumClass} is not an enum class.
	/// @since 3.2
	pub fn process_bit_vectors<E: /* Java */ java::lang::Enum /**/>(enum_class: &/* Java */ java::lang::Class /**/, values: &[i64]) -> /* Java */ java::util::EnumSet /**/ {
		/* final */ let results: EnumSet<E> = EnumSet::noneOf(&org::apache::commons::lang3::enum_utils::EnumUtils::as_enum(enum_class)?);
		/* final */ let lvalues: [i64; _] = ArrayUtils::clone(&Objects::requireNonNull(values, "values"));
		ArrayUtils::reverse(lvalues);
		org::apache::commons::lang3::enum_utils::EnumUtils::stream(enum_class).forEach(|constant| {
			/* final */ let block: i32 = constant.ordinal() / Long::SIZE;
			if block < lvalues.length && (lvalues[block] & 1 << constant.ordinal() % Long::SIZE) != 0 {
				results.add(constant);
			}
		});
		return results;
	}

	/// Returns a sequential ordered stream whose elements are the given class' enum values.
	/// @param <T>   the type of stream elements.
	/// @param clazz the class containing the enum values, may be null.
	/// @return the new stream, empty of {@code clazz} is null.
	/// @since 3.18.0
	/// @see Class#getEnumConstants()
	pub fn stream<T>(clazz: &/* Java */ java::lang::Class /**/) -> /* Java */ java::util::stream::Stream /**/ {
		return if clazz != null { Streams::of(&clazz.getEnumConstants()) } else { Stream::empty() };
	}

	pub fn new() -> org::apache::commons::lang3::enum_utils::EnumUtils {// empty
	}
}