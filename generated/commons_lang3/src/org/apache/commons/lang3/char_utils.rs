use java::util::Objects;

/// Operations on char primitives and Character objects.
/// <p>This class tries to handle {@code null} input gracefully.
/// An exception will not be thrown for a {@code null} input.
/// Each method documents its behavior in more detail.</p>
/// <p>#ThreadSafe#</p>
/// @since 2.1
pub struct CharUtils;

impl CharUtils {
	pub const LF: u16 = '\n';

	pub const CR: u16 = '\r';

	pub const NUL: u16 = '\0';

	/// Compares two {@code char} values numerically. This is the same functionality as provided in Java 7.
	/// @param x the first {@code char} to compare
	/// @param y the second {@code char} to compare
	/// @return the value {@code 0} if {@code x == y};
	/// a value less than {@code 0} if {@code x < y}; and
	/// a value greater than {@code 0} if {@code x > y}
	/// @since 3.4
	pub fn compare(x: u16, y: u16) -> i32 {
		return x - y;
	}

	/// Tests whether the character is ASCII 7 bit.
	/// <pre>
	/// CharUtils.isAscii('a')  = true
	/// CharUtils.isAscii('A')  = true
	/// CharUtils.isAscii('3')  = true
	/// CharUtils.isAscii('-')  = true
	/// CharUtils.isAscii('\n') = true
	/// CharUtils.isAscii('&copy;') = false
	/// </pre>
	/// @param ch  the character to check
	/// @return true if less than 128
	pub fn is_ascii(ch: u16) -> bool {
		return ch < 128;
	}

	/// Tests whether the character is ASCII 7 bit alphabetic.
	/// <pre>
	/// CharUtils.isAsciiAlpha('a')  = true
	/// CharUtils.isAsciiAlpha('A')  = true
	/// CharUtils.isAsciiAlpha('3')  = false
	/// CharUtils.isAsciiAlpha('-')  = false
	/// CharUtils.isAsciiAlpha('\n') = false
	/// CharUtils.isAsciiAlpha('&copy;') = false
	/// </pre>
	/// @param ch  the character to check
	/// @return true if between 65 and 90 or 97 and 122 inclusive
	pub fn is_ascii_alpha(ch: u16) -> bool {
		return crate::org::apache::commons::lang3::char_utils::CharUtils::is_ascii_alpha_upper(ch) || crate::org::apache::commons::lang3::char_utils::CharUtils::is_ascii_alpha_lower(ch);
	}

	/// Tests whether the character is ASCII 7 bit alphabetic lower case.
	/// <pre>
	/// CharUtils.isAsciiAlphaLower('a')  = true
	/// CharUtils.isAsciiAlphaLower('A')  = false
	/// CharUtils.isAsciiAlphaLower('3')  = false
	/// CharUtils.isAsciiAlphaLower('-')  = false
	/// CharUtils.isAsciiAlphaLower('\n') = false
	/// CharUtils.isAsciiAlphaLower('&copy;') = false
	/// </pre>
	/// @param ch  the character to check
	/// @return true if between 97 and 122 inclusive
	pub fn is_ascii_alpha_lower(ch: u16) -> bool {
		return ch >= 'a' && ch <= 'z';
	}

	/// Tests whether the character is ASCII 7 bit numeric.
	/// <pre>
	/// CharUtils.isAsciiAlphanumeric('a')  = true
	/// CharUtils.isAsciiAlphanumeric('A')  = true
	/// CharUtils.isAsciiAlphanumeric('3')  = true
	/// CharUtils.isAsciiAlphanumeric('-')  = false
	/// CharUtils.isAsciiAlphanumeric('\n') = false
	/// CharUtils.isAsciiAlphanumeric('&copy;') = false
	/// </pre>
	/// @param ch  the character to check
	/// @return true if between 48 and 57 or 65 and 90 or 97 and 122 inclusive
	pub fn is_ascii_alphanumeric(ch: u16) -> bool {
		return crate::org::apache::commons::lang3::char_utils::CharUtils::is_ascii_alpha(ch) || crate::org::apache::commons::lang3::char_utils::CharUtils::is_ascii_numeric(ch);
	}

	/// Tests whether the character is ASCII 7 bit alphabetic upper case.
	/// <pre>
	/// CharUtils.isAsciiAlphaUpper('a')  = false
	/// CharUtils.isAsciiAlphaUpper('A')  = true
	/// CharUtils.isAsciiAlphaUpper('3')  = false
	/// CharUtils.isAsciiAlphaUpper('-')  = false
	/// CharUtils.isAsciiAlphaUpper('\n') = false
	/// CharUtils.isAsciiAlphaUpper('&copy;') = false
	/// </pre>
	/// @param ch  the character to check
	/// @return true if between 65 and 90 inclusive
	pub fn is_ascii_alpha_upper(ch: u16) -> bool {
		return ch >= 'A' && ch <= 'Z';
	}

	/// Tests whether the character is ASCII 7 bit control.
	/// <pre>
	/// CharUtils.isAsciiControl('a')  = false
	/// CharUtils.isAsciiControl('A')  = false
	/// CharUtils.isAsciiControl('3')  = false
	/// CharUtils.isAsciiControl('-')  = false
	/// CharUtils.isAsciiControl('\n') = true
	/// CharUtils.isAsciiControl('&copy;') = false
	/// </pre>
	/// @param ch  the character to check
	/// @return true if less than 32 or equals 127
	pub fn is_ascii_control(ch: u16) -> bool {
		return ch < 32 || ch == 127;
	}

	/// Tests whether the character is ASCII 7 bit numeric.
	/// <pre>
	/// CharUtils.isAsciiNumeric('a')  = false
	/// CharUtils.isAsciiNumeric('A')  = false
	/// CharUtils.isAsciiNumeric('3')  = true
	/// CharUtils.isAsciiNumeric('-')  = false
	/// CharUtils.isAsciiNumeric('\n') = false
	/// CharUtils.isAsciiNumeric('&copy;') = false
	/// </pre>
	/// @param ch  the character to check
	/// @return true if between 48 and 57 inclusive
	pub fn is_ascii_numeric(ch: u16) -> bool {
		return ch >= '0' && ch <= '9';
	}

	/// Tests whether the character is ASCII 7 bit printable.
	/// <pre>
	/// CharUtils.isAsciiPrintable('a')  = true
	/// CharUtils.isAsciiPrintable('A')  = true
	/// CharUtils.isAsciiPrintable('3')  = true
	/// CharUtils.isAsciiPrintable('-')  = true
	/// CharUtils.isAsciiPrintable('\n') = false
	/// CharUtils.isAsciiPrintable('&copy;') = false
	/// </pre>
	/// @param ch  the character to check
	/// @return true if between 32 and 126 inclusive
	pub fn is_ascii_printable(ch: u16) -> bool {
		return ch >= 32 && ch < 127;
	}

	/// Tests whether a character is a hexadecimal character.
	/// <pre>
	/// CharUtils.isHex('0')  = true
	/// CharUtils.isHex('3')  = true
	/// CharUtils.isHex('9')  = true
	/// CharUtils.isHex('a')  = true
	/// CharUtils.isHex('f')  = true
	/// CharUtils.isHex('g')  = false
	/// CharUtils.isHex('A')  = true
	/// CharUtils.isHex('F')  = true
	/// CharUtils.isHex('G')  = false
	/// CharUtils.isHex('#')  = false
	/// CharUtils.isHex('-')  = false
	/// CharUtils.isHex('\n') = false
	/// CharUtils.isHex('&copy;') = false
	/// </pre>
	/// @param ch  the character to test.
	/// @return true if character is a hexadecimal character.
	/// @since 3.18.0
	pub fn is_hex(ch: u16) -> bool {
		return crate::org::apache::commons::lang3::char_utils::CharUtils::is_ascii_numeric(ch) || ch >= 'a' && ch <= 'f' || ch >= 'A' && ch <= 'F';
	}

	/// Tests if the given char is an octal digit. Octal digits are the character representations of the digits 0 to 7.
	/// @param ch the char to check
	/// @return true if the given char is the character representation of one of the digits from 0 to 7
	/// @since 3.18.0
	pub fn is_octal(ch: u16) -> bool {
		return ch >= '0' && ch <= '7';
	}

	/// Converts the Character to a char throwing an exception for {@code null}.
	/// <pre>
	/// CharUtils.toChar(' ')  = ' '
	/// CharUtils.toChar('A')  = 'A'
	/// CharUtils.toChar(null) throws IllegalArgumentException
	/// </pre>
	/// @param ch  the character to convert
	/// @return the char value of the Character
	/// @throws NullPointerException if the Character is null
	pub fn to_char(ch: &java::lang::Character) -> u16 {
		return Objects::requireNonNull(ch, "ch").charValue();
	}

	/// Converts the Character to a char handling {@code null}.
	/// <pre>
	/// CharUtils.toChar(null, 'X') = 'X'
	/// CharUtils.toChar(' ', 'X')  = ' '
	/// CharUtils.toChar('A', 'X')  = 'A'
	/// </pre>
	/// @param ch  the character to convert
	/// @param defaultValue  the value to use if the  Character is null
	/// @return the char value of the Character or the default if null
	pub fn to_char(ch: &java::lang::Character, default_value: u16) -> u16 {
		return if ch != null { ch.charValue() } else { default_value };
	}

	/// Converts the String to a char using the first character, throwing
	/// an exception on empty Strings.
	/// <pre>
	/// CharUtils.toChar("A")  = 'A'
	/// CharUtils.toChar("BA") = 'B'
	/// CharUtils.toChar(null) throws IllegalArgumentException
	/// CharUtils.toChar("")   throws IllegalArgumentException
	/// </pre>
	/// @param str  the character to convert
	/// @return the char value of the first letter of the String
	/// @throws NullPointerException if the string is null
	/// @throws IllegalArgumentException if the String is empty
	pub fn to_char(str: &java::lang::String) -> u16 {
		Validate::not_empty(str, "The String must not be empty")?;
		return str.charAt(0);
	}

	/// Converts the String to a char using the first character, defaulting
	/// the value on empty Strings.
	/// <pre>
	/// CharUtils.toChar(null, 'X') = 'X'
	/// CharUtils.toChar("", 'X')   = 'X'
	/// CharUtils.toChar("A", 'X')  = 'A'
	/// CharUtils.toChar("BA", 'X') = 'B'
	/// </pre>
	/// @param str  the character to convert
	/// @param defaultValue  the value to use if the  Character is null
	/// @return the char value of the first letter of the String or the default if null
	pub fn to_char(str: &java::lang::String, default_value: u16) -> u16 {
		return if StringUtils::is_empty(str) { default_value } else { str.charAt(0) };
	}

	/// Delegates to {@link Character#valueOf(char)}.
	/// @param c the character to convert
	/// @return a {@code Character} representing {@code c}.
	/// @deprecated Use {@link Character#valueOf(char)}.
	pub fn to_character_object(c: u16) -> java::lang::Character {
		return Character::valueOf(c);
	}

	/// Converts the String to a Character using the first character, returning
	/// null for empty Strings.
	/// <p>For ASCII 7 bit characters, this uses a cache that will return the
	/// same Character object each time.</p>
	/// <pre>
	/// CharUtils.toCharacterObject(null) = null
	/// CharUtils.toCharacterObject("")   = null
	/// CharUtils.toCharacterObject("A")  = 'A'
	/// CharUtils.toCharacterObject("BA") = 'B'
	/// </pre>
	/// @param str  the character to convert
	/// @return the Character value of the first letter of the String
	pub fn to_character_object(str: &java::lang::String) -> java::lang::Character {
		return if StringUtils::is_empty(str) { null } else { Character::valueOf(&str.charAt(0)) };
	}

	/// Converts the character to the Integer it represents, throwing an
	/// exception if the character is not numeric.
	/// <p>This method converts the char '1' to the int 1 and so on.</p>
	/// <pre>
	/// CharUtils.toIntValue('3')  = 3
	/// CharUtils.toIntValue('A')  throws IllegalArgumentException
	/// </pre>
	/// @param ch  the character to convert
	/// @return the int value of the character
	/// @throws IllegalArgumentException if the character is not ASCII numeric
	pub fn to_int_value(ch: u16) -> i32 {
		if !crate::org::apache::commons::lang3::char_utils::CharUtils::is_ascii_numeric(ch) {
			return Err(IllegalArgumentException::new("The character " + ch + " is not in the range '0' - '9'"));
		}
		return ch - 48;
	}

	/// Converts the character to the Integer it represents, throwing an
	/// exception if the character is not numeric.
	/// <p>This method converts the char '1' to the int 1 and so on.</p>
	/// <pre>
	/// CharUtils.toIntValue('3', -1)  = 3
	/// CharUtils.toIntValue('A', -1)  = -1
	/// </pre>
	/// @param ch  the character to convert
	/// @param defaultValue  the default value to use if the character is not numeric
	/// @return the int value of the character
	pub fn to_int_value(ch: u16, default_value: i32) -> i32 {
		return if crate::org::apache::commons::lang3::char_utils::CharUtils::is_ascii_numeric(ch) { ch - 48 } else { default_value };
	}

	/// Converts the character to the Integer it represents, throwing an
	/// exception if the character is not numeric.
	/// <p>This method converts the char '1' to the int 1 and so on.</p>
	/// <pre>
	/// CharUtils.toIntValue('3')  = 3
	/// CharUtils.toIntValue(null) throws IllegalArgumentException
	/// CharUtils.toIntValue('A')  throws IllegalArgumentException
	/// </pre>
	/// @param ch  the character to convert, not null
	/// @return the int value of the character
	/// @throws NullPointerException if the Character is null
	/// @throws IllegalArgumentException if the Character is not ASCII numeric
	pub fn to_int_value(ch: &java::lang::Character) -> i32 {
		return crate::org::apache::commons::lang3::char_utils::CharUtils::to_int_value(&crate::org::apache::commons::lang3::char_utils::CharUtils::to_char(ch))?;
	}

	/// Converts the character to the Integer it represents, throwing an
	/// exception if the character is not numeric.
	/// <p>This method converts the char '1' to the int 1 and so on.</p>
	/// <pre>
	/// CharUtils.toIntValue(null, -1) = -1
	/// CharUtils.toIntValue('3', -1)  = 3
	/// CharUtils.toIntValue('A', -1)  = -1
	/// </pre>
	/// @param ch  the character to convert
	/// @param defaultValue  the default value to use if the character is not numeric
	/// @return the int value of the character
	pub fn to_int_value(ch: &java::lang::Character, default_value: i32) -> i32 {
		return if ch != null { crate::org::apache::commons::lang3::char_utils::CharUtils::to_int_value(&ch.charValue(), default_value) } else { default_value };
	}

	/// Converts the character to a String that contains the one character.
	/// <p>For ASCII 7 bit characters, this uses a cache that will return the
	/// same String object each time.</p>
	/// <pre>
	/// CharUtils.toString(' ')  = " "
	/// CharUtils.toString('A')  = "A"
	/// </pre>
	/// @param ch  the character to convert
	/// @return a String containing the one specified character
	pub fn to_string(ch: u16) -> java::lang::String {
		if ch < crate::org::apache::commons::lang3::char_utils::CHAR_STRING_ARRAY.length {
			return crate::org::apache::commons::lang3::char_utils::CHAR_STRING_ARRAY[ch];
		}
		return String::valueOf(ch);
	}

	/// Converts the character to a String that contains the one character.
	/// <p>For ASCII 7 bit characters, this uses a cache that will return the
	/// same String object each time.</p>
	/// <p>If {@code null} is passed in, {@code null} will be returned.</p>
	/// <pre>
	/// CharUtils.toString(null) = null
	/// CharUtils.toString(' ')  = " "
	/// CharUtils.toString('A')  = "A"
	/// </pre>
	/// @param ch  the character to convert
	/// @return a String containing the one specified character
	pub fn to_string(ch: &java::lang::Character) -> java::lang::String {
		return if ch != null { crate::org::apache::commons::lang3::char_utils::CharUtils::to_string(&ch.charValue()) } else { null };
	}

	/// Converts the string to the Unicode format '\u0020'.
	/// <p>This format is the Java source code format.</p>
	/// <pre>
	/// CharUtils.unicodeEscaped(' ') = "\u0020"
	/// CharUtils.unicodeEscaped('A') = "\u0041"
	/// </pre>
	/// @param ch  the character to convert
	/// @return the escaped Unicode string
	pub fn unicode_escaped(ch: u16) -> java::lang::String {
		return "\\u" + crate::org::apache::commons::lang3::char_utils::HEX_DIGITS[ch /* signed */ >> 12 & 15] + crate::org::apache::commons::lang3::char_utils::HEX_DIGITS[ch /* signed */ >> 8 & 15] + crate::org::apache::commons::lang3::char_utils::HEX_DIGITS[ch /* signed */ >> 4 & 15] + crate::org::apache::commons::lang3::char_utils::HEX_DIGITS[ch & 15];
	}

	/// Converts the string to the Unicode format '\u0020'.
	/// <p>This format is the Java source code format.</p>
	/// <p>If {@code null} is passed in, {@code null} will be returned.</p>
	/// <pre>
	/// CharUtils.unicodeEscaped(null) = null
	/// CharUtils.unicodeEscaped(' ')  = "\u0020"
	/// CharUtils.unicodeEscaped('A')  = "\u0041"
	/// </pre>
	/// @param ch  the character to convert, may be null
	/// @return the escaped Unicode string, null if null input
	pub fn unicode_escaped(ch: &java::lang::Character) -> java::lang::String {
		return if ch != null { crate::org::apache::commons::lang3::char_utils::CharUtils::unicode_escaped(&ch.charValue()) } else { null };
	}

	pub fn new() -> crate::org::apache::commons::lang3::char_utils::CharUtils {
		let mut self_ = CharUtils;
	// empty
		self_
	}
}

static CHAR_STRING_ARRAY: &[java::lang::String] = ArrayUtils::set_all(&[None; 128], |i| String::valueOf(i as char));

static HEX_DIGITS: &[u16] = &['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f'];