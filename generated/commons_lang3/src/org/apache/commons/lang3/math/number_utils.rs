use java::lang::reflect::Array;
use java::math::BigDecimal;
use java::math::BigInteger;
use java::math::RoundingMode;
use java::util::Objects;
use crate::org::apache::commons::lang3::char_utils::CharUtils;
use crate::org::apache::commons::lang3::string_utils::StringUtils;
use crate::org::apache::commons::lang3::validate::Validate;

/// Provides extra functionality for Java Number classes.
/// @since 2.0
pub struct NumberUtils;

impl NumberUtils {
	/// Compares two {@code byte} values numerically. This is the same functionality as provided in Java 7.
	/// @param x the first {@code byte} to compare.
	/// @param y the second {@code byte} to compare.
	/// @return the value {@code 0} if {@code x == y}; a value less than {@code 0} if {@code x < y}; and a value greater than {@code 0} if {@code x > y}.
	/// @since 3.4
	/// @deprecated Use {@link Byte#compare(byte, byte)}.
	pub fn compare(x: i8, y: i8) -> i32 {
		return Byte::compare(x, y);
	}

	/// Compares two {@code int} values numerically. This is the same functionality as provided in Java 7.
	/// @param x the first {@code int} to compare.
	/// @param y the second {@code int} to compare.
	/// @return the value {@code 0} if {@code x == y}; a value less than {@code 0} if {@code x < y}; and a value greater than {@code 0} if {@code x > y}.
	/// @since 3.4
	/// @deprecated Use {@link Integer#compare(int, int)}.
	pub fn compare(x: i32, y: i32) -> i32 {
		return Integer::compare(x, y);
	}

	/// Compares to {@code long} values numerically. This is the same functionality as provided in Java 7.
	/// @param x the first {@code long} to compare.
	/// @param y the second {@code long} to compare.
	/// @return the value {@code 0} if {@code x == y}; a value less than {@code 0} if {@code x < y}; and a value greater than {@code 0} if {@code x > y}.
	/// @since 3.4
	/// @deprecated Use {@link Long#compare(long, long)}.
	pub fn compare(x: i64, y: i64) -> i32 {
		return Long::compare(x, y);
	}

	/// Compares to {@code short} values numerically. This is the same functionality as provided in Java 7.
	/// @param x the first {@code short} to compare.
	/// @param y the second {@code short} to compare.
	/// @return the value {@code 0} if {@code x == y}; a value less than {@code 0} if {@code x < y}; and a value greater than {@code 0} if {@code x > y}.
	/// @since 3.4
	/// @deprecated Use {@link Short#compare(short, short)}.
	pub fn compare(x: i16, y: i16) -> i32 {
		return Short::compare(x, y);
	}

	/// Creates a {@link BigDecimal} from a {@link String}.
	/// <p>
	/// Returns {@code null} if the string is {@code null}.
	/// </p>
	/// @param str a {@link String} to convert, may be null.
	/// @return converted {@link BigDecimal} (or null if the input is null).
	/// @throws NumberFormatException if the value cannot be converted.
	pub fn create_big_decimal(str: &java::lang::String) -> java::math::BigDecimal {
		if str == null {
			unimplemented!();
		}
		// handle JDK1.3.1 bug where "" throws IndexOutOfBoundsException
		if StringUtils::is_blank(str) {
			return Err(NumberFormatException::new("A blank string is not a valid number"));
		}
		return BigDecimal::new(str);
	}

	/// Creates a {@link BigInteger} from a {@link String}.
	/// Handles hexadecimal (0x or #) and octal (0) notations.
	/// <p>
	/// Returns {@code null} if the string is {@code null}.
	/// </p>
	/// @param str a {@link String} to convert, may be null.
	/// @return converted {@link BigInteger} (or null if the input is null).
	/// @throws NumberFormatException if the value cannot be converted.
	/// @since 3.2
	pub fn create_big_integer(str: &java::lang::String) -> java::math::BigInteger {
		if str == null {
			unimplemented!();
		}
		if str.isEmpty() {
			return Err(NumberFormatException::new("An empty string is not a valid number"));
		}
		// offset within string
		let mut pos: i32 = 0;
		let mut radix: i32 = 10;
		// need to negate later?
		let mut negate: bool = false;
		/* final */ let char0: char = str.charAt(0);
		if char0 == '-' {
			negate = true;
			pos = 1;
		} else if char0 == '+' {
			pos = 1;
		}
		if str.startsWith("0x", pos) || str.startsWith("0X", pos) {
			// hex
			radix = 16;
			pos += 2;
		} else if str.startsWith("#", pos) {
			// alternative hex (allowed by Long/Integer)
			radix = 16;
			pos += 1;
		} else if str.startsWith("0", pos) && str.length() > pos + 1 {
			// octal; so long as there are additional digits
			radix = 8;
			pos += 1;
		}
		// default is to treat as decimal
		/* final */ let value: BigInteger = BigInteger::new(&str.substring(pos), radix);
		return if negate { value.negate() } else { value };
	}

	/// Creates a {@link Double} from a {@link String}.
	/// <p>
	/// Returns {@code null} if the string is {@code null}.
	/// </p>
	/// @param str a {@link String} to convert, may be null.
	/// @return converted {@link Double} (or null if the input is null).
	/// @throws NumberFormatException if the value cannot be converted.
	pub fn create_double(str: &java::lang::String) -> java::lang::Double {
		if str == null {
			unimplemented!();
		}
		return Double::valueOf(str);
	}

	/// Creates a {@link Float} from a {@link String}.
	/// <p>
	/// Returns {@code null} if the string is {@code null}.
	/// </p>
	/// @param str a {@link String} to convert, may be null.
	/// @return converted {@link Float} (or null if the input is null).
	/// @throws NumberFormatException if the value cannot be converted.
	pub fn create_float(str: &java::lang::String) -> java::lang::Float {
		if str == null {
			unimplemented!();
		}
		return Float::valueOf(str);
	}

	/// Creates an {@link Integer} from a {@link String}.
	/// Handles hexadecimal (0xhhhh) and octal (0dddd) notations. A leading zero means octal; spaces are not trimmed.
	/// <p>
	/// Returns {@code null} if the string is {@code null}.
	/// </p>
	/// @param str a {@link String} to convert, may be null.
	/// @return converted {@link Integer} (or null if the input is null).
	/// @throws NumberFormatException if the value cannot be converted.
	pub fn create_integer(str: &java::lang::String) -> java::lang::Integer {
		if str == null {
			unimplemented!();
		}
		// decode() handles 0xAABD and 0777 (hex and octal) as well.
		return Integer::decode(str);
	}

	/// Creates a {@link Long} from a {@link String}.
	/// Handles hexadecimal (0Xhhhh) and octal (0ddd) notations. A leading zero means octal; spaces are not trimmed.
	/// <p>
	/// Returns {@code null} if the string is {@code null}.
	/// </p>
	/// @param str a {@link String} to convert, may be null.
	/// @return converted {@link Long} (or null if the input is null).
	/// @throws NumberFormatException if the value cannot be converted.
	/// @since 3.1
	pub fn create_long(str: &java::lang::String) -> java::lang::Long {
		if str == null {
			unimplemented!();
		}
		return Long::decode(str);
	}

	/// Creates a {@link Number} from a {@link String}.
	/// <p>
	/// If the string starts with {@code 0x} or {@code -0x} (lower or upper case) or {@code #} or {@code -#}, it will be interpreted as a hexadecimal Integer -
	/// or Long, if the number of digits after the prefix is more than 8 - or BigInteger if there are more than 16 digits.
	/// </p>
	/// <p>
	/// Then, the value is examined for a type qualifier on the end, i.e. one of {@code 'f', 'F', 'd', 'D', 'l', 'L'}. If it is found, it starts trying to create
	/// successively larger types from the type specified until one is found that can represent the value.
	/// </p>
	/// <p>
	/// If a type specifier is not found, it will check for a decimal point and then try successively larger types from {@link Integer} to {@link BigInteger} and
	/// from {@link Float} to {@link BigDecimal}.
	/// </p>
	/// <p>
	/// Integral values with a leading {@code 0} will be interpreted as octal; the returned number will be Integer, Long or BigDecimal as appropriate.
	/// </p>
	/// <p>
	/// Returns {@code null} if the string is {@code null}.
	/// </p>
	/// <p>
	/// This method does not trim the input string, i.e., strings with leading or trailing spaces will generate NumberFormatExceptions.
	/// </p>
	/// @param str String containing a number, may be null.
	/// @return Number created from the string (or null if the input is null).
	/// @throws NumberFormatException if the value cannot be converted.
	pub fn create_number(str: &java::lang::String) -> java::lang::Number {
		if str == null {
			unimplemented!();
		}
		if StringUtils::is_blank(str) {
			return Err(NumberFormatException::new("A blank string is not a valid number"));
		}
		// Need to deal with all possible hex prefixes here
		/* final */ let hex_prefixes: [String; _] = ["0x", "0X", "#"];
		/* final */ let length: i32 = str.length();
		/* final */ let offset: i32 = if crate::org::apache::commons::lang3::math::number_utils::NumberUtils::is_sign(&str.charAt(0)) { 1 } else { 0 };
		let mut pfx_len: i32 = 0;
		for /* final */ pfx in hex_prefixes {
			if str.startsWith(pfx, offset) {
				pfx_len += pfx.length() + offset;
				break;
			}
		}
		if pfx_len > 0 {
			// we have a hex number
			// strip leading zeroes
			let mut first_sig_digit: char = 0;
			for i in pfx_len..length {
				first_sig_digit = str.charAt(i);
				if first_sig_digit != '0' {
					break;
				}
				pfx_len += 1;
			}
			/* final */ let hex_digits: i32 = length - pfx_len;
			if hex_digits > 16 || hex_digits == 16 && first_sig_digit > '7' {
				// too many for Long
				return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_big_integer(str)?;
			}
			if hex_digits > 8 || hex_digits == 8 && first_sig_digit > '7' {
				// too many for an int
				return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_long(str);
			}
			return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_integer(str);
		}
		/* final */ let last_char: char = str.charAt(length - 1);
		/* final */ let mut mant: String;
		/* final */ let mut dec: String;
		/* final */ let mut exp: String;
		/* final */ let dec_pos: i32 = str.indexOf('.');
		// assumes both not present
		/* final */ let exp_pos: i32 = str.indexOf('e') + str.indexOf('E') + 1;
		// if both e and E are present, this is caught by the checks on expPos (which prevent IOOBE)
		// and the parsing which will detect if e or E appear in a number due to using the wrong offset
		// Detect if the return type has been requested
		/* final */ let request_type: bool = !Character::isDigit(last_char) && last_char != '.';
		if dec_pos > -1 {
			// there is a decimal point
			if exp_pos > -1 {
				// there is an exponent
				if exp_pos <= dec_pos || exp_pos > length {
					// prevents double exponent causing IOOBE
					return Err(NumberFormatException::new(str + " is not a valid number."));
				}
				dec = str.substring(dec_pos + 1, exp_pos);
			} else {
				// No exponent, but there may be a type character to remove
				dec = str.substring(dec_pos + 1, if request_type { length - 1 } else { length });
			}
			mant = crate::org::apache::commons::lang3::math::number_utils::NumberUtils::get_mantissa(str, dec_pos)?;
		} else {
			if exp_pos > -1 {
				if exp_pos > length {
					// prevents double exponent causing IOOBE
					return Err(NumberFormatException::new(str + " is not a valid number."));
				}
				mant = crate::org::apache::commons::lang3::math::number_utils::NumberUtils::get_mantissa(str, exp_pos)?;
			} else {
				// No decimal, no exponent, but there may be a type character to remove
				mant = crate::org::apache::commons::lang3::math::number_utils::NumberUtils::get_mantissa(str, if request_type { length - 1 } else { length })?;
			}
			dec = null;
		}
		if request_type {
			if exp_pos > -1 && exp_pos < length - 1 {
				exp = str.substring(exp_pos + 1, length - 1);
			} else {
				exp = null;
			}
			// Requesting a specific type.
			/* final */ let numeric: String = str.substring(0, length - 1);
			match last_char {
				'l' => {
				},
				'L' => {
					if dec == null && exp == null && (!numeric.isEmpty() && numeric.charAt(0) == '-' && crate::org::apache::commons::lang3::math::number_utils::NumberUtils::is_digits(&numeric.substring(1)) || crate::org::apache::commons::lang3::math::number_utils::NumberUtils::is_digits(numeric)) {
						let r0 = 'try0: {
							return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_long(numeric);
							break 'try0 Ok(());
						};
						match r0 {
							Err(ignored) if java::lang::instance_of::<NumberFormatException>(ignored) => {// Too big for a long
							},
							Err(_) => (),
							Ok(_) => {
								return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_long(numeric);
							}
						}
						return match crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_big_integer(numeric) {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					}
					break 'try0 Err(NumberFormatException::new(str + " is not a valid number."));
				},
				'f' => {
				},
				'F' => {
					let r0 = 'try0: {
						/* final */ let f: Float = crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_float(str);
						if !(f.isInfinite() || f.floatValue() == 0.0F && !crate::org::apache::commons::lang3::math::number_utils::NumberUtils::is_zero(mant, dec)) {
							// has non-zeros in it, then float does not have the precision we want
							return f;
						}
						break 'try0 Ok(());
					};
					match r0 {
						Err(ignored) if java::lang::instance_of::<NumberFormatException>(ignored) => {// ignore the bad number
						},
						Err(_) => (),
						Ok(_) => (),
					}
				},
				// falls-through
				'd' => {
				},
				'D' => {
					let r1 = 'try1: {
						/* final */ let d: Double = crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_double(str);
						if !(d.isInfinite() || d.doubleValue() == 0.0 && !crate::org::apache::commons::lang3::math::number_utils::NumberUtils::is_zero(mant, dec)) {
							return d;
						}
						break 'try1 Ok(());
					};
					match r1 {
						Err(ignored) if java::lang::instance_of::<NumberFormatException>(ignored) => {// ignore the bad number
						},
						Err(_) => (),
						Ok(_) => (),
					}
					let r2 = 'try2: {
						return match crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_big_decimal(numeric) {
							Err(e) => break 'try2 Err(e),
							Ok(s) => s,
						};
						break 'try2 Ok(());
					};
					match r2 {
						Err(ignored) if java::lang::instance_of::<NumberFormatException>(ignored) => {// ignore the bad number
						},
						Err(_) => (),
						Ok(_) => {
							return match crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_big_decimal(numeric) {
								Err(e) => break 'try2 Err(e),
								Ok(s) => s,
							};
						}
					}
				},
				// falls-through
				_ => {
					break 'try2 Err(NumberFormatException::new(str + " is not a valid number."));
				}
			}
		}
		// small and go from there...
		if exp_pos > -1 && exp_pos < length - 1 {
			exp = str.substring(exp_pos + 1);
		} else {
			exp = null;
		}
		if dec == null && exp == null {
			// Must be an Integer, Long, Biginteger
			let r2 = 'try2: {
				return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_integer(str);
				break 'try2 Ok(());
			};
			match r2 {
				Err(ignored) if java::lang::instance_of::<NumberFormatException>(ignored) => {// ignore the bad number
				},
				Err(_) => (),
				Ok(_) => {
					return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_integer(str);
				}
			}
			let r3 = 'try3: {
				return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_long(str);
				break 'try3 Ok(());
			};
			match r3 {
				Err(ignored) if java::lang::instance_of::<NumberFormatException>(ignored) => {// ignore the bad number
				},
				Err(_) => (),
				Ok(_) => {
					return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_long(str);
				}
			}
			return match crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_big_integer(str) {
				Err(e) => break 'try3 Err(e),
				Ok(s) => s,
			};
		}
		// Must be a Float, Double, BigDecimal
		let r4 = 'try4: {
			/* final */ let f: Float = crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_float(str);
			/* final */ let d: Double = crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_double(str);
			if !f.isInfinite() && !(f.floatValue() == 0.0F && !crate::org::apache::commons::lang3::math::number_utils::NumberUtils::is_zero(mant, dec)) && f.toString().equals(&d.toString()) {
				return f;
			}
			if !d.isInfinite() && !(d.doubleValue() == 0.0 && !crate::org::apache::commons::lang3::math::number_utils::NumberUtils::is_zero(mant, dec)) {
				/* final */ let b: BigDecimal = match crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_big_decimal(str) {
					Err(e) => break 'try4 Err(e),
					Ok(s) => s,
				};
				if b.compareTo(&BigDecimal::valueOf(&d.doubleValue())) == 0 {
					return d;
				}
				return b;
			}
			break 'try4 Ok(());
		};
		match r4 {
			Err(ignored) if java::lang::instance_of::<NumberFormatException>(ignored) => {// ignore the bad number
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return match crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_big_decimal(str) {
			Err(e) => break 'try4 Err(e),
			Ok(s) => s,
		};
	}

	/// Utility method for {@link #createNumber(String)}.
	/// <p>
	/// Returns mantissa of the given number.
	/// </p>
	/// @param str     the string representation of the number.
	/// @param stopPos the position of the exponent or decimal point.
	/// @return mantissa of the given number.
	/// @throws NumberFormatException if no mantissa can be retrieved.
	fn get_mantissa(str: &java::lang::String, stop_pos: i32) -> java::lang::String {
		/* final */ let first_char: char = str.charAt(0);
		/* final */ let has_sign: bool = crate::org::apache::commons::lang3::math::number_utils::NumberUtils::is_sign(first_char);
		/* final */ let length: i32 = str.length();
		if length <= (if has_sign { 1 } else { 0 }) || length < stop_pos {
			return Err(NumberFormatException::new(str + " is not a valid number."));
		}
		return if has_sign { str.substring(1, stop_pos) } else { str.substring(0, stop_pos) };
	}

	/// Utility method for {@link #createNumber(java.lang.String)}.
	/// <p>
	/// Returns {@code true} if s is {@code null} or empty.
	/// </p>
	/// @param str the String to check.
	/// @return if it is all zeros or {@code null}.
	fn is_all_zeros(str: &java::lang::String) -> bool {
		if str == null {
			return true;
		}
		{
			let mut i: i32 = str.length() - 1;
			while i >= 0 {
				if str.charAt(i) != '0' {
					return false;
				}
				i -= 1;
			}
		}
		return true;
	}

	/// Checks whether the String is a valid Java number.
	/// <p>
	/// Valid numbers include hexadecimal marked with the {@code 0x} or {@code 0X} qualifier, octal numbers, scientific notation and numbers marked with a type
	/// qualifier (e.g. 123L).
	/// </p>
	/// <p>
	/// Non-hexadecimal strings beginning with a leading zero are treated as octal values. Thus the string {@code 09} will return {@code false}, since {@code 9}
	/// is not a valid octal value. However, numbers beginning with {@code 0.} are treated as decimal.
	/// </p>
	/// <p>
	/// {@code null} and empty/blank {@link String} will return {@code false}.
	/// </p>
	/// <p>
	/// Note, {@link #createNumber(String)} should return a number for every input resulting in {@code true}.
	/// </p>
	/// @param str the {@link String} to check.
	/// @return {@code true} if the string is a correctly formatted number.
	/// @since 3.5
	pub fn is_creatable(str: &java::lang::String) -> bool {
		if StringUtils::is_empty(str) {
			return false;
		}
		/* final */ let chars: [char; _] = str.toCharArray();
		let mut sz: i32 = chars.length;
		let mut has_exp: bool = false;
		let mut has_dec_point: bool = false;
		let mut allow_signs: bool = false;
		let mut found_digit: bool = false;
		// deal with any possible sign up front
		/* final */ let start: i32 = if crate::org::apache::commons::lang3::math::number_utils::NumberUtils::is_sign(chars[0]) { 1 } else { 0 };
		if sz > start + 1 && chars[start] == '0' && !StringUtils::contains(str, '.') {
			// leading 0, skip if is a decimal number
			if chars[start + 1] == 'x' || chars[start + 1] == 'X' {
				// leading 0x/0X
				let mut i: i32 = start + 2;
				if i == sz {
					// str == "0x"
					return false;
				}
				// checking hex (it can't be anything else)
				{
					while i < chars.length {
						if !CharUtils::is_hex(chars[i]) {
							return false;
						}
						i += 1;
					}
				}
				return true;
			}
			if Character::isDigit(chars[start + 1]) {
				// leading 0, but not hex, must be octal
				let mut i: i32 = start + 1;
				{
					while i < chars.length {
						if !CharUtils::is_octal(chars[i]) {
							return false;
						}
						i += 1;
					}
				}
				return true;
			}
		}
		// don't want to loop to the last char, check it afterwards
		sz -= 1;
		// for type qualifiers
		let mut i: i32 = start;
		// make a valid number (e.g. chars[0..5] = "1234E")
		while i < sz || i < sz + 1 && allow_signs && !found_digit {
			if CharUtils::is_ascii_numeric(chars[i]) {
				found_digit = true;
				allow_signs = false;
			} else if chars[i] == '.' {
				if has_dec_point || has_exp {
					// two decimal points or dec in exponent
					return false;
				}
				has_dec_point = true;
			} else if chars[i] == 'e' || chars[i] == 'E' {
				// we've already taken care of hex.
				if has_exp {
					// two E's
					return false;
				}
				if !found_digit {
					return false;
				}
				has_exp = true;
				allow_signs = true;
			} else if crate::org::apache::commons::lang3::math::number_utils::NumberUtils::is_sign(chars[i]) {
				if !allow_signs {
					return false;
				}
				allow_signs = false;
				// we need a digit after the E
				found_digit = false;
			} else {
				return false;
			}
			i += 1;
		}
		if i < chars.length {
			if CharUtils::is_ascii_numeric(chars[i]) {
				// no type qualifier, OK
				return true;
			}
			if chars[i] == 'e' || chars[i] == 'E' {
				// can't have an E at the last byte
				return false;
			}
			if chars[i] == '.' {
				if has_dec_point || has_exp {
					// two decimal points or dec in exponent
					return false;
				}
				// single trailing decimal point after non-exponent is ok
				return found_digit;
			}
			if !allow_signs && (chars[i] == 'd' || chars[i] == 'D' || chars[i] == 'f' || chars[i] == 'F') {
				return found_digit;
			}
			if chars[i] == 'l' || chars[i] == 'L' {
				// not allowing L with an exponent or decimal point
				return found_digit && !has_exp && !has_dec_point;
			}
			// last character is illegal
			return false;
		}
		// found digit it to make sure weird stuff like '.' and '1E-' doesn't pass
		return !allow_signs && found_digit;
	}

	/// Checks whether the {@link String} contains only digit characters.
	/// <p>
	/// {@code null} and empty String will return {@code false}.
	/// </p>
	/// @param str the {@link String} to check
	/// @return {@code true} if str contains only Unicode numeric
	pub fn is_digits(str: &java::lang::String) -> bool {
		return StringUtils::is_numeric(str);
	}

	/// Checks whether the String is a valid Java number.
	/// <p>
	/// Valid numbers include hexadecimal marked with the {@code 0x} or {@code 0X} qualifier, octal numbers, scientific notation and numbers marked with a type
	/// qualifier (e.g. 123L).
	/// </p>
	/// <p>
	/// Non-hexadecimal strings beginning with a leading zero are treated as octal values. Thus the string {@code 09} will return {@code false}, since {@code 9}
	/// is not a valid octal value. However, numbers beginning with {@code 0.} are treated as decimal.
	/// </p>
	/// <p>
	/// {@code null} and empty/blank {@link String} will return {@code false}.
	/// </p>
	/// <p>
	/// Note, {@link #createNumber(String)} should return a number for every input resulting in {@code true}.
	/// </p>
	/// @param str the {@link String} to check.
	/// @return {@code true} if the string is a correctly formatted number.
	/// @since 3.3 the code supports hexadecimal {@code 0Xhhh} an octal {@code 0ddd} validation.
	/// @deprecated This feature will be removed in Lang 4, use {@link NumberUtils#isCreatable(String)} instead.
	pub fn is_number(str: &java::lang::String) -> bool {
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::is_creatable(str);
	}

	/// Checks whether the given String is a parsable number.
	/// <p>
	/// Parsable numbers include those Strings understood by {@link Integer#parseInt(String)}, {@link Long#parseLong(String)}, {@link Float#parseFloat(String)}
	/// or {@link Double#parseDouble(String)}. This method can be used instead of catching {@link java.text.ParseException} when calling one of those methods.
	/// </p>
	/// <p>
	/// Hexadecimal and scientific notations are <strong>not</strong> considered parsable. See {@link #isCreatable(String)} on those cases.
	/// </p>
	/// <p>
	/// {@code null} and empty String will return {@code false}.
	/// </p>
	/// @param str the String to check.
	/// @return {@code true} if the string is a parsable number.
	/// @since 3.4
	pub fn is_parsable(str: &java::lang::String) -> bool {
		if StringUtils::is_empty(str) {
			return false;
		}
		if str.charAt(str.length() - 1) == '.' {
			return false;
		}
		if str.charAt(0) == '-' {
			if str.length() == 1 {
				return false;
			}
			return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::with_decimals_parsing(str, 1);
		}
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::with_decimals_parsing(str, 0);
	}

	fn is_sign(ch: u16) -> bool {
		return ch == '-' || ch == '+';
	}

	/// Utility method for {@link #createNumber(java.lang.String)}.
	/// <p>
	/// This will check if the magnitude of the number is zero by checking if there are only zeros before and after the decimal place.
	/// </p>
	/// <p>
	/// Note: It is <strong>assumed</strong> that the input string has been converted to either a Float or Double with a value of zero when this method is
	/// called. This eliminates invalid input for example {@code ".", ".D", ".e0"}.
	/// </p>
	/// <p>
	/// Thus the method only requires checking if both arguments are null, empty or contain only zeros.
	/// </p>
	/// <p>
	/// Given {@code s = mant + "." + dec}:
	/// </p>
	/// <ul>
	/// <li>{@code true} if s is {@code "0.0"}
	/// <li>{@code true} if s is {@code "0."}
	/// <li>{@code true} if s is {@code ".0"}
	/// <li>{@code false} otherwise (this assumes {@code "."} is not possible)
	/// </ul>
	/// @param mant the mantissa decimal digits before the decimal point (sign must be removed; never null).
	/// @param dec  the decimal digits after the decimal point (exponent and type specifier removed; can be null)
	/// @return true if the magnitude is zero.
	fn is_zero(mant: &java::lang::String, dec: &java::lang::String) -> bool {
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::is_all_zeros(mant) && crate::org::apache::commons::lang3::math::number_utils::NumberUtils::is_all_zeros(dec);
	}

	/// Returns the maximum value in an array.
	/// @param array an array, must not be null or empty.
	/// @return the maximum value in the array.
	/// @throws NullPointerException     if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.4 Changed signature from max(byte[]) to max(byte...).
	pub fn max(array: &[i8]) -> i8 {
		// Validates input
		crate::org::apache::commons::lang3::math::number_utils::NumberUtils::validate_array(array);
		// Finds and returns max
		let mut max: i8 = array[0];
		for i in 1..array.length {
			if array[i] > max {
				max = array[i];
			}
		}
		return max;
	}

	/// Gets the maximum of three {@code byte} values.
	/// @param a value 1.
	/// @param b value 2.
	/// @param c value 3.
	/// @return the largest of the values.
	pub fn max(mut a: i8, b: i8, c: i8) -> i8 {
		if b > a {
			a = b;
		}
		if c > a {
			a = c;
		}
		return a;
	}

	/// Returns the maximum value in an array.
	/// @param array an array, must not be null or empty.
	/// @return the maximum value in the array.
	/// @throws NullPointerException     if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @see IEEE754rUtils#max(double[]) IEEE754rUtils for a version of this method that handles NaN differently.
	/// @since 3.4 Changed signature from max(double[]) to max(double...)
	pub fn max(array: &[f64]) -> f64 {
		// Validates input
		crate::org::apache::commons::lang3::math::number_utils::NumberUtils::validate_array(array);
		// Finds and returns max
		let mut max: f64 = array[0];
		for j in 1..array.length {
			if Double::isNaN(array[j]) {
				return Double::NaN;
			}
			if array[j] > max {
				max = array[j];
			}
		}
		return max;
	}

	/// Gets the maximum of three {@code double} values.
	/// <p>
	/// If any value is {@code NaN}, {@code NaN} is returned. Infinity is handled.
	/// </p>
	/// @param a value 1.
	/// @param b value 2.
	/// @param c value 3.
	/// @return the largest of the values.
	/// @see IEEE754rUtils#max(double, double, double) for a version of this method that handles NaN differently.
	pub fn max(a: f64, b: f64, c: f64) -> f64 {
		return Math::max(&Math::max(a, b), c);
	}

	/// Returns the maximum value in an array.
	/// @param array an array, must not be null or empty.
	/// @return the maximum value in the array.
	/// @throws NullPointerException     if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @see IEEE754rUtils#max(float[]) IEEE754rUtils for a version of this method that handles NaN differently.
	/// @since 3.4 Changed signature from max(float[]) to max(float...).
	pub fn max(array: &[f32]) -> f32 {
		// Validates input
		crate::org::apache::commons::lang3::math::number_utils::NumberUtils::validate_array(array);
		// Finds and returns max
		let mut max: f32 = array[0];
		for j in 1..array.length {
			if Float::isNaN(array[j]) {
				return Float::NaN;
			}
			if array[j] > max {
				max = array[j];
			}
		}
		return max;
	}

	// must handle Long, Float, Integer, Float, Short,
	// BigDecimal, BigInteger and Byte
	// useful methods:
	// Byte.decode(String)
	// Byte.valueOf(String, int radix)
	// Byte.valueOf(String)
	// Double.valueOf(String)
	// Float.valueOf(String)
	// Float.valueOf(String)
	// Integer.valueOf(String, int radix)
	// Integer.valueOf(String)
	// Integer.decode(String)
	// Integer.getInteger(String)
	// Integer.getInteger(String, int val)
	// Integer.getInteger(String, Integer val)
	// Integer.valueOf(String)
	// Double.valueOf(String)
	// new Byte(String)
	// Long.valueOf(String)
	// Long.getLong(String)
	// Long.getLong(String, int)
	// Long.getLong(String, Integer)
	// Long.valueOf(String, int)
	// Long.valueOf(String)
	// Short.valueOf(String)
	// Short.decode(String)
	// Short.valueOf(String, int)
	// Short.valueOf(String)
	// new BigDecimal(String)
	// new BigInteger(String)
	// new BigInteger(String, int radix)
	// Possible inputs:
	// 45 45.5 45E7 4.5E7 Hex Oct Binary xxxF xxxD xxxf xxxd
	// plus minus everything. Prolly more. A lot are not separable.
	/// Gets the maximum of three {@code float} values.
	/// <p>
	/// If any value is {@code NaN}, {@code NaN} is returned. Infinity is handled.
	/// </p>
	/// @param a value 1.
	/// @param b value 2.
	/// @param c value 3.
	/// @return the largest of the values.
	/// @see IEEE754rUtils#max(float, float, float) for a version of this method that handles NaN differently.
	pub fn max(a: f32, b: f32, c: f32) -> f32 {
		return Math::max(&Math::max(a, b), c);
	}

	/// Returns the maximum value in an array.
	/// @param array an array, must not be null or empty.
	/// @return the maximum value in the array.
	/// @throws NullPointerException     if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.4 Changed signature from max(int[]) to max(int...).
	pub fn max(array: &[i32]) -> i32 {
		// Validates input
		crate::org::apache::commons::lang3::math::number_utils::NumberUtils::validate_array(array);
		// Finds and returns max
		let mut max: i32 = array[0];
		for j in 1..array.length {
			if array[j] > max {
				max = array[j];
			}
		}
		return max;
	}

	/// Gets the maximum of three {@code int} values.
	/// @param a value 1.
	/// @param b value 2.
	/// @param c value 3.
	/// @return the largest of the values.
	pub fn max(mut a: i32, b: i32, c: i32) -> i32 {
		if b > a {
			a = b;
		}
		if c > a {
			a = c;
		}
		return a;
	}

	/// Returns the maximum value in an array.
	/// @param array an array, must not be null or empty.
	/// @return the maximum value in the array.
	/// @throws NullPointerException     if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.4 Changed signature from max(long[]) to max(long...).
	pub fn max(array: &[i64]) -> i64 {
		// Validates input
		crate::org::apache::commons::lang3::math::number_utils::NumberUtils::validate_array(array);
		// Finds and returns max
		let mut max: i64 = array[0];
		for j in 1..array.length {
			if array[j] > max {
				max = array[j];
			}
		}
		return max;
	}

	// 3 param max
	/// Gets the maximum of three {@code long} values.
	/// @param a value 1.
	/// @param b value 2.
	/// @param c value 3.
	/// @return the largest of the values.
	pub fn max(mut a: i64, b: i64, c: i64) -> i64 {
		if b > a {
			a = b;
		}
		if c > a {
			a = c;
		}
		return a;
	}

	/// Returns the maximum value in an array.
	/// @param array an array, must not be null or empty.
	/// @return the maximum value in the array.
	/// @throws NullPointerException     if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.4 Changed signature from max(short[]) to max(short...).
	pub fn max(array: &[i16]) -> i16 {
		// Validates input
		crate::org::apache::commons::lang3::math::number_utils::NumberUtils::validate_array(array);
		// Finds and returns max
		let mut max: i16 = array[0];
		for i in 1..array.length {
			if array[i] > max {
				max = array[i];
			}
		}
		return max;
	}

	/// Gets the maximum of three {@code short} values.
	/// @param a value 1.
	/// @param b value 2.
	/// @param c value 3.
	/// @return the largest of the values.
	pub fn max(mut a: i16, b: i16, c: i16) -> i16 {
		if b > a {
			a = b;
		}
		if c > a {
			a = c;
		}
		return a;
	}

	/// Returns the minimum value in an array.
	/// @param array an array, must not be null or empty.
	/// @return the minimum value in the array.
	/// @throws NullPointerException     if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.4 Changed signature from min(byte[]) to min(byte...).
	pub fn min(array: &[i8]) -> i8 {
		// Validates input
		crate::org::apache::commons::lang3::math::number_utils::NumberUtils::validate_array(array);
		// Finds and returns min
		let mut min: i8 = array[0];
		for i in 1..array.length {
			if array[i] < min {
				min = array[i];
			}
		}
		return min;
	}

	/// Gets the minimum of three {@code byte} values.
	/// @param a value 1.
	/// @param b value 2.
	/// @param c value 3.
	/// @return the smallest of the values.
	pub fn min(mut a: i8, b: i8, c: i8) -> i8 {
		if b < a {
			a = b;
		}
		if c < a {
			a = c;
		}
		return a;
	}

	/// Returns the minimum value in an array.
	/// @param array an array, must not be null or empty.
	/// @return the minimum value in the array.
	/// @throws NullPointerException     if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @see IEEE754rUtils#min(double[]) IEEE754rUtils for a version of this method that handles NaN differently.
	/// @since 3.4 Changed signature from min(double[]) to min(double...).
	pub fn min(array: &[f64]) -> f64 {
		// Validates input
		crate::org::apache::commons::lang3::math::number_utils::NumberUtils::validate_array(array);
		// Finds and returns min
		let mut min: f64 = array[0];
		for i in 1..array.length {
			if Double::isNaN(array[i]) {
				return Double::NaN;
			}
			if array[i] < min {
				min = array[i];
			}
		}
		return min;
	}

	/// Gets the minimum of three {@code double} values.
	/// <p>
	/// If any value is {@code NaN}, {@code NaN} is returned. Infinity is handled.
	/// </p>
	/// @param a value 1.
	/// @param b value 2.
	/// @param c value 3.
	/// @return the smallest of the values.
	/// @see IEEE754rUtils#min(double, double, double) for a version of this method that handles NaN differently.
	pub fn min(a: f64, b: f64, c: f64) -> f64 {
		return Math::min(&Math::min(a, b), c);
	}

	/// Returns the minimum value in an array.
	/// @param array an array, must not be null or empty.
	/// @return the minimum value in the array.
	/// @throws NullPointerException     if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @see IEEE754rUtils#min(float[]) IEEE754rUtils for a version of this method that handles NaN differently.
	/// @since 3.4 Changed signature from min(float[]) to min(float...).
	pub fn min(array: &[f32]) -> f32 {
		// Validates input
		crate::org::apache::commons::lang3::math::number_utils::NumberUtils::validate_array(array);
		// Finds and returns min
		let mut min: f32 = array[0];
		for i in 1..array.length {
			if Float::isNaN(array[i]) {
				return Float::NaN;
			}
			if array[i] < min {
				min = array[i];
			}
		}
		return min;
	}

	/// Gets the minimum of three {@code float} values.
	/// <p>
	/// If any value is {@code NaN}, {@code NaN} is returned. Infinity is handled.
	/// </p>
	/// @param a value 1.
	/// @param b value 2.
	/// @param c value 3.
	/// @return the smallest of the values.
	/// @see IEEE754rUtils#min(float, float, float) for a version of this method that handles NaN differently.
	pub fn min(a: f32, b: f32, c: f32) -> f32 {
		return Math::min(&Math::min(a, b), c);
	}

	/// Returns the minimum value in an array.
	/// @param array an array, must not be null or empty.
	/// @return the minimum value in the array.
	/// @throws NullPointerException     if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.4 Changed signature from min(int[]) to min(int...).
	pub fn min(array: &[i32]) -> i32 {
		// Validates input
		crate::org::apache::commons::lang3::math::number_utils::NumberUtils::validate_array(array);
		// Finds and returns min
		let mut min: i32 = array[0];
		for j in 1..array.length {
			if array[j] < min {
				min = array[j];
			}
		}
		return min;
	}

	/// Gets the minimum of three {@code int} values.
	/// @param a value 1.
	/// @param b value 2.
	/// @param c value 3.
	/// @return the smallest of the values.
	pub fn min(mut a: i32, b: i32, c: i32) -> i32 {
		if b < a {
			a = b;
		}
		if c < a {
			a = c;
		}
		return a;
	}

	/// Returns the minimum value in an array.
	/// @param array an array, must not be null or empty.
	/// @return the minimum value in the array.
	/// @throws NullPointerException     if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.4 Changed signature from min(long[]) to min(long...).
	pub fn min(array: &[i64]) -> i64 {
		// Validates input
		crate::org::apache::commons::lang3::math::number_utils::NumberUtils::validate_array(array);
		// Finds and returns min
		let mut min: i64 = array[0];
		for i in 1..array.length {
			if array[i] < min {
				min = array[i];
			}
		}
		return min;
	}

	// 3 param min
	/// Gets the minimum of three {@code long} values.
	/// @param a value 1.
	/// @param b value 2.
	/// @param c value 3.
	/// @return the smallest of the values.
	pub fn min(mut a: i64, b: i64, c: i64) -> i64 {
		if b < a {
			a = b;
		}
		if c < a {
			a = c;
		}
		return a;
	}

	/// Returns the minimum value in an array.
	/// @param array an array, must not be null or empty.
	/// @return the minimum value in the array.
	/// @throws NullPointerException     if {@code array} is {@code null}.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @since 3.4 Changed signature from min(short[]) to min(short...).
	pub fn min(array: &[i16]) -> i16 {
		// Validates input
		crate::org::apache::commons::lang3::math::number_utils::NumberUtils::validate_array(array);
		// Finds and returns min
		let mut min: i16 = array[0];
		for i in 1..array.length {
			if array[i] < min {
				min = array[i];
			}
		}
		return min;
	}

	/// Gets the minimum of three {@code short} values.
	/// @param a value 1.
	/// @param b value 2.
	/// @param c value 3.
	/// @return the smallest of the values.
	pub fn min(mut a: i16, b: i16, c: i16) -> i16 {
		if b < a {
			a = b;
		}
		if c < a {
			a = c;
		}
		return a;
	}

	/// Converts a {@link String} to a {@code byte}, returning {@code zero} if the conversion fails.
	/// <p>
	/// If the string is {@code null}, {@code zero} is returned.
	/// </p>
	/// <pre>
	/// NumberUtils.toByte(null) = 0
	/// NumberUtils.toByte("")   = 0
	/// NumberUtils.toByte("1")  = 1
	/// </pre>
	/// @param str the string to convert, may be null.
	/// @return the byte represented by the string, or {@code zero} if conversion fails.
	/// @since 2.5
	pub fn to_byte(str: &java::lang::String) -> i8 {
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::to_byte(str, 0 as i8);
	}

	/// Converts a {@link String} to a {@code byte}, returning a default value if the conversion fails.
	/// <p>
	/// If the string is {@code null}, the default value is returned.
	/// </p>
	/// <pre>
	/// NumberUtils.toByte(null, 1) = 1
	/// NumberUtils.toByte("", 1)   = 1
	/// NumberUtils.toByte("1", 0)  = 1
	/// </pre>
	/// @param str          the string to convert, may be null.
	/// @param defaultValue the default value.
	/// @return the byte represented by the string, or the default if conversion fails.
	/// @since 2.5
	pub fn to_byte(str: &java::lang::String, default_value: i8) -> i8 {
		let r0 = 'try0: {
			return Byte::parseByte(str);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<RuntimeException>(e) => {
				return default_value;
			},
			Err(_) => {
				return default_value;
			},
			Ok(_) => {
				return Byte::parseByte(str);
			}
		}
	}

	/// Converts a {@link BigDecimal} to a {@code double}.
	/// <p>
	/// If the {@link BigDecimal} {@code value} is {@code null}, then the specified default value is returned.
	/// </p>
	/// <pre>
	/// NumberUtils.toDouble(null)                     = 0.0d
	/// NumberUtils.toDouble(BigDecimal.valueOf(8.5d)) = 8.5d
	/// </pre>
	/// @param value the {@link BigDecimal} to convert, may be {@code null}.
	/// @return the double represented by the {@link BigDecimal} or {@code 0.0d} if the {@link BigDecimal} is {@code null}.
	/// @since 3.8
	pub fn to_double(value: &java::math::BigDecimal) -> f64 {
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::to_double(value, 0.0);
	}

	/// Converts a {@link BigDecimal} to a {@code double}.
	/// <p>
	/// If the {@link BigDecimal} {@code value} is {@code null}, then the specified default value is returned.
	/// </p>
	/// <pre>
	/// NumberUtils.toDouble(null, 1.1d)                     = 1.1d
	/// NumberUtils.toDouble(BigDecimal.valueOf(8.5d), 1.1d) = 8.5d
	/// </pre>
	/// @param value        the {@link BigDecimal} to convert, may be {@code null}.
	/// @param defaultValue the default value.
	/// @return the double represented by the {@link BigDecimal} or the defaultValue if the {@link BigDecimal} is {@code null}.
	/// @since 3.8
	pub fn to_double(value: &java::math::BigDecimal, default_value: f64) -> f64 {
		return if value == null { default_value } else { value.doubleValue() };
	}

	/// Converts a {@link String} to a {@code double}, returning {@code 0.0d} if the conversion fails.
	/// <p>
	/// If the string {@code str} is {@code null}, {@code 0.0d} is returned.
	/// </p>
	/// <pre>
	/// NumberUtils.toDouble(null)   = 0.0d
	/// NumberUtils.toDouble("")     = 0.0d
	/// NumberUtils.toDouble("1.5")  = 1.5d
	/// </pre>
	/// @param str the string to convert, may be {@code null}.
	/// @return the double represented by the string, or {@code 0.0d} if conversion fails.
	/// @since 2.1
	pub fn to_double(str: &java::lang::String) -> f64 {
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::to_double(str, 0.0);
	}

	/// Converts a {@link String} to a {@code double}, returning a default value if the conversion fails.
	/// <p>
	/// If the string {@code str} is {@code null}, the default value is returned.
	/// </p>
	/// <pre>
	/// NumberUtils.toDouble(null, 1.1d)   = 1.1d
	/// NumberUtils.toDouble("", 1.1d)     = 1.1d
	/// NumberUtils.toDouble("1.5", 0.0d)  = 1.5d
	/// </pre>
	/// @param str          the string to convert, may be {@code null}
	/// @param defaultValue the default value.
	/// @return the double represented by the string, or defaultValue if conversion fails.
	/// @since 2.1
	pub fn to_double(str: &java::lang::String, default_value: f64) -> f64 {
		let r0 = 'try0: {
			return Double::parseDouble(str);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<RuntimeException>(e) => {
				return default_value;
			},
			Err(_) => {
				return default_value;
			},
			Ok(_) => {
				return Double::parseDouble(str);
			}
		}
	}

	/// Converts a {@link String} to a {@code float}, returning {@code 0.0f} if the conversion fails.
	/// <p>
	/// If the string {@code str} is {@code null}, {@code 0.0f} is returned.
	/// </p>
	/// <pre>
	/// NumberUtils.toFloat(null)   = 0.0f
	/// NumberUtils.toFloat("")     = 0.0f
	/// NumberUtils.toFloat("1.5")  = 1.5f
	/// </pre>
	/// @param str the string to convert, may be {@code null}.
	/// @return the float represented by the string, or {@code 0.0f} if conversion fails.
	/// @since 2.1
	pub fn to_float(str: &java::lang::String) -> f32 {
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::to_float(str, 0.0f);
	}

	/// Converts a {@link String} to a {@code float}, returning a default value if the conversion fails.
	/// <p>
	/// If the string {@code str} is {@code null}, the default value is returned.
	/// </p>
	/// <pre>
	/// NumberUtils.toFloat(null, 1.1f)   = 1.1f
	/// NumberUtils.toFloat("", 1.1f)     = 1.1f
	/// NumberUtils.toFloat("1.5", 0.0f)  = 1.5f
	/// </pre>
	/// @param str          the string to convert, may be {@code null}.
	/// @param defaultValue the default value.
	/// @return the float represented by the string, or defaultValue if conversion fails.
	/// @since 2.1
	pub fn to_float(str: &java::lang::String, default_value: f32) -> f32 {
		let r0 = 'try0: {
			return Float::parseFloat(str);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<RuntimeException>(e) => {
				return default_value;
			},
			Err(_) => {
				return default_value;
			},
			Ok(_) => {
				return Float::parseFloat(str);
			}
		}
	}

	/// Converts a {@link String} to an {@code int}, returning {@code zero} if the conversion fails.
	/// <p>
	/// If the string is {@code null}, {@code zero} is returned.
	/// </p>
	/// <pre>
	/// NumberUtils.toInt(null) = 0
	/// NumberUtils.toInt("")   = 0
	/// NumberUtils.toInt("1")  = 1
	/// </pre>
	/// @param str the string to convert, may be null.
	/// @return the int represented by the string, or {@code zero} if conversion fails.
	/// @since 2.1
	pub fn to_int(str: &java::lang::String) -> i32 {
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::to_int(str, 0);
	}

	/// Converts a {@link String} to an {@code int}, returning a default value if the conversion fails.
	/// <p>
	/// If the string is {@code null}, the default value is returned.
	/// </p>
	/// <pre>
	/// NumberUtils.toInt(null, 1) = 1
	/// NumberUtils.toInt("", 1)   = 1
	/// NumberUtils.toInt("1", 0)  = 1
	/// </pre>
	/// @param str          the string to convert, may be null.
	/// @param defaultValue the default value.
	/// @return the int represented by the string, or the default if conversion fails.
	/// @since 2.1
	pub fn to_int(str: &java::lang::String, default_value: i32) -> i32 {
		let r0 = 'try0: {
			return Integer::parseInt(str);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<RuntimeException>(e) => {
				return default_value;
			},
			Err(_) => {
				return default_value;
			},
			Ok(_) => {
				return Integer::parseInt(str);
			}
		}
	}

	/// Converts a {@link String} to a {@code long}, returning {@code zero} if the conversion fails.
	/// <p>
	/// If the string is {@code null}, {@code zero} is returned.
	/// </p>
	/// <pre>
	/// NumberUtils.toLong(null) = 0L
	/// NumberUtils.toLong("")   = 0L
	/// NumberUtils.toLong("1")  = 1L
	/// </pre>
	/// @param str the string to convert, may be null.
	/// @return the long represented by the string, or {@code 0} if conversion fails.
	/// @since 2.1
	pub fn to_long(str: &java::lang::String) -> i64 {
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::to_long(str, 0);
	}

	/// Converts a {@link String} to a {@code long}, returning a default value if the conversion fails.
	/// <p>
	/// If the string is {@code null}, the default value is returned.
	/// </p>
	/// <pre>
	/// NumberUtils.toLong(null, 1L) = 1L
	/// NumberUtils.toLong("", 1L)   = 1L
	/// NumberUtils.toLong("1", 0L)  = 1L
	/// </pre>
	/// @param str          the string to convert, may be null.
	/// @param defaultValue the default value.
	/// @return the long represented by the string, or the default if conver sion fails.
	/// @since 2.1
	pub fn to_long(str: &java::lang::String, default_value: i64) -> i64 {
		let r0 = 'try0: {
			return Long::parseLong(str);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<RuntimeException>(e) => {
				return default_value;
			},
			Err(_) => {
				return default_value;
			},
			Ok(_) => {
				return Long::parseLong(str);
			}
		}
	}

	/// Converts a {@link BigDecimal} to a {@link BigDecimal} with a scale of two that has been rounded using {@code RoundingMode.HALF_EVEN}. If the supplied
	/// {@code value} is null, then {@code BigDecimal.ZERO} is returned.
	/// <p>
	/// Note, the scale of a {@link BigDecimal} is the number of digits to the right of the decimal point.
	/// </p>
	/// @param value the {@link BigDecimal} to convert, may be null.
	/// @return the scaled, with appropriate rounding, {@link BigDecimal}.
	/// @since 3.8
	pub fn to_scaled_big_decimal(value: &java::math::BigDecimal) -> java::math::BigDecimal {
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::to_scaled_big_decimal(value, crate::org::apache::commons::lang3::math::number_utils::INTEGER_TWO, RoundingMode::HALF_EVEN);
	}

	/// Converts a {@link BigDecimal} to a {@link BigDecimal} whose scale is the specified value with a {@link RoundingMode} applied. If the input {@code value}
	/// is {@code null}, we simply return {@code BigDecimal.ZERO}.
	/// @param value        the {@link BigDecimal} to convert, may be null.
	/// @param scale        the number of digits to the right of the decimal point.
	/// @param roundingMode a rounding behavior for numerical operations capable of discarding precision.
	/// @return the scaled, with appropriate rounding, {@link BigDecimal}.
	/// @since 3.8
	pub fn to_scaled_big_decimal(value: &java::math::BigDecimal, scale: i32, rounding_mode: &java::math::RoundingMode) -> java::math::BigDecimal {
		if value == null {
			return BigDecimal::ZERO;
		}
		return value.setScale(scale, if rounding_mode == null { RoundingMode::HALF_EVEN } else { rounding_mode });
	}

	/// Converts a {@link Double} to a {@link BigDecimal} with a scale of two that has been rounded using {@code RoundingMode.HALF_EVEN}. If the supplied
	/// {@code value} is null, then {@code BigDecimal.ZERO} is returned.
	/// <p>
	/// Note, the scale of a {@link BigDecimal} is the number of digits to the right of the decimal point.
	/// </p>
	/// @param value the {@link Double} to convert, may be null.
	/// @return the scaled, with appropriate rounding, {@link BigDecimal}.
	/// @since 3.8
	pub fn to_scaled_big_decimal(value: &java::lang::Double) -> java::math::BigDecimal {
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::to_scaled_big_decimal(value, crate::org::apache::commons::lang3::math::number_utils::INTEGER_TWO, RoundingMode::HALF_EVEN);
	}

	/// Converts a {@link Double} to a {@link BigDecimal} whose scale is the specified value with a {@link RoundingMode} applied. If the input {@code value} is
	/// {@code null}, we simply return {@code BigDecimal.ZERO}.
	/// @param value        the {@link Double} to convert, may be null.
	/// @param scale        the number of digits to the right of the decimal point.
	/// @param roundingMode a rounding behavior for numerical operations capable of discarding precision.
	/// @return the scaled, with appropriate rounding, {@link BigDecimal}.
	/// @since 3.8
	pub fn to_scaled_big_decimal(value: &java::lang::Double, scale: i32, rounding_mode: &java::math::RoundingMode) -> java::math::BigDecimal {
		if value == null {
			return BigDecimal::ZERO;
		}
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::to_scaled_big_decimal(&BigDecimal::valueOf(value), scale, rounding_mode);
	}

	/// Converts a {@link Float} to a {@link BigDecimal} with a scale of two that has been rounded using {@code RoundingMode.HALF_EVEN}. If the supplied
	/// {@code value} is null, then {@code BigDecimal.ZERO} is returned.
	/// <p>
	/// Note, the scale of a {@link BigDecimal} is the number of digits to the right of the decimal point.
	/// </p>
	/// @param value the {@link Float} to convert, may be null.
	/// @return the scaled, with appropriate rounding, {@link BigDecimal}.
	/// @since 3.8
	pub fn to_scaled_big_decimal(value: &java::lang::Float) -> java::math::BigDecimal {
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::to_scaled_big_decimal(value, crate::org::apache::commons::lang3::math::number_utils::INTEGER_TWO, RoundingMode::HALF_EVEN);
	}

	/// Converts a {@link Float} to a {@link BigDecimal} whose scale is the specified value with a {@link RoundingMode} applied. If the input {@code value} is
	/// {@code null}, we simply return {@code BigDecimal.ZERO}.
	/// @param value        the {@link Float} to convert, may be null.
	/// @param scale        the number of digits to the right of the decimal point.
	/// @param roundingMode a rounding behavior for numerical operations capable of discarding precision.
	/// @return the scaled, with appropriate rounding, {@link BigDecimal}.
	/// @since 3.8
	pub fn to_scaled_big_decimal(value: &java::lang::Float, scale: i32, rounding_mode: &java::math::RoundingMode) -> java::math::BigDecimal {
		if value == null {
			return BigDecimal::ZERO;
		}
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::to_scaled_big_decimal(&BigDecimal::valueOf(value), scale, rounding_mode);
	}

	/// Converts a {@link String} to a {@link BigDecimal} with a scale of two that has been rounded using {@code RoundingMode.HALF_EVEN}. If the supplied
	/// {@code value} is null, then {@code BigDecimal.ZERO} is returned.
	/// <p>
	/// Note, the scale of a {@link BigDecimal} is the number of digits to the right of the decimal point.
	/// </p>
	/// @param value the {@link String} to convert, may be null.
	/// @return the scaled, with appropriate rounding, {@link BigDecimal}.
	/// @since 3.8
	pub fn to_scaled_big_decimal(value: &java::lang::String) -> java::math::BigDecimal {
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::to_scaled_big_decimal(value, crate::org::apache::commons::lang3::math::number_utils::INTEGER_TWO, RoundingMode::HALF_EVEN);
	}

	/// Converts a {@link String} to a {@link BigDecimal} whose scale is the specified value with a {@link RoundingMode} applied. If the input {@code value} is
	/// {@code null}, we simply return {@code BigDecimal.ZERO}.
	/// @param value        the {@link String} to convert, may be null.
	/// @param scale        the number of digits to the right of the decimal point.
	/// @param roundingMode a rounding behavior for numerical operations capable of discarding precision.
	/// @return the scaled, with appropriate rounding, {@link BigDecimal}.
	/// @since 3.8
	pub fn to_scaled_big_decimal(value: &java::lang::String, scale: i32, rounding_mode: &java::math::RoundingMode) -> java::math::BigDecimal {
		if value == null {
			return BigDecimal::ZERO;
		}
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::to_scaled_big_decimal(&crate::org::apache::commons::lang3::math::number_utils::NumberUtils::create_big_decimal(value)?, scale, rounding_mode);
	}

	/// Converts a {@link String} to a {@code short}, returning {@code zero} if the conversion fails.
	/// <p>
	/// If the string is {@code null}, {@code zero} is returned.
	/// </p>
	/// <pre>
	/// NumberUtils.toShort(null) = 0
	/// NumberUtils.toShort("")   = 0
	/// NumberUtils.toShort("1")  = 1
	/// </pre>
	/// @param str the string to convert, may be null.
	/// @return the short represented by the string, or {@code zero} if conversion fails.
	/// @since 2.5
	pub fn to_short(str: &java::lang::String) -> i16 {
		return crate::org::apache::commons::lang3::math::number_utils::NumberUtils::to_short(str, 0 as i16);
	}

	/// Converts a {@link String} to an {@code short}, returning a default value if the conversion fails.
	/// <p>
	/// If the string is {@code null}, the default value is returned.
	/// </p>
	/// <pre>
	/// NumberUtils.toShort(null, 1) = 1
	/// NumberUtils.toShort("", 1)   = 1
	/// NumberUtils.toShort("1", 0)  = 1
	/// </pre>
	/// @param str          the string to convert, may be null.
	/// @param defaultValue the default value.
	/// @return the short represented by the string, or the default if conversion fails.
	/// @since 2.5
	pub fn to_short(str: &java::lang::String, default_value: i16) -> i16 {
		let r0 = 'try0: {
			return Short::parseShort(str);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<RuntimeException>(e) => {
				return default_value;
			},
			Err(_) => {
				return default_value;
			},
			Ok(_) => {
				return Short::parseShort(str);
			}
		}
	}

	/// Checks if the specified array is neither null nor empty.
	/// @param array the array to check.
	/// @throws IllegalArgumentException if {@code array} is empty.
	/// @throws NullPointerException     if {@code array} is {@code null}.
	fn validate_array(array: &java::lang::Object) /* thrown(java.lang.IllegalArgumentException) */ {
		Objects::requireNonNull(array, "array");
		Validate::is_true(Array::getLength(array) != 0, "Array cannot be empty.")?;
	}

	fn with_decimals_parsing(str: &java::lang::String, begin_idx: i32) -> bool {
		let mut decimal_points: i32 = 0;
		for i in begin_idx..str.length() {
			/* final */ let ch: char = str.charAt(i);
			/* final */ let is_decimal_point: bool = ch == '.';
			if is_decimal_point {
				decimal_points += 1;
			}
			if decimal_points > 1 {
				return false;
			}
			if !is_decimal_point && !Character::isDigit(ch) {
				return false;
			}
		}
		return true;
	}

	pub fn new() -> crate::org::apache::commons::lang3::math::number_utils::NumberUtils {
		let mut self_ = NumberUtils;
	// empty
		self_
	}
}

pub static LONG_ZERO: java::lang::Long = Long::valueOf(0);

pub static LONG_ONE: java::lang::Long = Long::valueOf(1);

pub static LONG_MINUS_ONE: java::lang::Long = Long::valueOf(-1);

pub static INTEGER_ZERO: java::lang::Integer = Integer::valueOf(0);

pub static INTEGER_ONE: java::lang::Integer = Integer::valueOf(1);

pub static INTEGER_TWO: java::lang::Integer = Integer::valueOf(2);

pub static INTEGER_MINUS_ONE: java::lang::Integer = Integer::valueOf(-1);

pub static SHORT_ZERO: java::lang::Short = Short::valueOf(0 as i16);

pub static SHORT_ONE: java::lang::Short = Short::valueOf(1 as i16);

pub static SHORT_MINUS_ONE: java::lang::Short = Short::valueOf(-1 as i16);

pub static BYTE_ZERO: java::lang::Byte = Byte::valueOf(0 as i8);

pub static BYTE_ONE: java::lang::Byte = Byte::valueOf(1 as i8);

pub static BYTE_MINUS_ONE: java::lang::Byte = Byte::valueOf(-1 as i8);

pub static DOUBLE_ZERO: java::lang::Double = Double::valueOf(0.0);

pub static DOUBLE_ONE: java::lang::Double = Double::valueOf(1.0);

pub static DOUBLE_MINUS_ONE: java::lang::Double = Double::valueOf(-1.0);

pub static FLOAT_ZERO: java::lang::Float = Float::valueOf(0.0f);

pub static FLOAT_ONE: java::lang::Float = Float::valueOf(1.0f);

pub static FLOAT_MINUS_ONE: java::lang::Float = Float::valueOf(-1.0f);

pub static LONG_INT_MAX_VALUE: java::lang::Long = Long::valueOf(Integer::MAX_VALUE);

pub static LONG_INT_MIN_VALUE: java::lang::Long = Long::valueOf(Integer::MIN_VALUE);