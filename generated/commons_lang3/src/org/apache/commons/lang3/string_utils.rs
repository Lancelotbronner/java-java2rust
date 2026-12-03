use java::io::UnsupportedEncodingException;
use java::nio::CharBuffer;
use java::nio::charset::Charset;
use java::text::Normalizer;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::Iterator;
use java::util::List;
use java::util::Locale;
use java::util::Objects;
use java::util::Set;
use java::util::function::Supplier;
use java::util::regex::Pattern;
use java::util::stream::Collectors;
use crate::org::apache::commons::lang3::function::suppliers::Suppliers;
use crate::org::apache::commons::lang3::stream::lang_collectors::LangCollectors;
use crate::org::apache::commons::lang3::stream::streams::Streams;

//@Immutable
pub struct StringUtils;

impl StringUtils {
	const ELLIPSIS3: java::lang::String = "...";

	pub const SPACE: java::lang::String = " ";

	pub const EMPTY: java::lang::String = "";

	const NULL: java::lang::String = null;

	pub const LF: java::lang::String = "\n";

	pub const CR: java::lang::String = "\r";

	pub const INDEX_NOT_FOUND: i32 = -1;

	const PAD_LIMIT: i32 = 8192;

	const DEFAULT_TTL: i32 = 5;

	// Performance testing notes (JDK 1.4, Jul03, scolebourne)
	// Whitespace:
	// Character.isWhitespace() is faster than WHITESPACE.indexOf()
	// where WHITESPACE is a string of all whitespace characters
	//
	// Character access:
	// String.charAt(n) versus toCharArray(), then array[n]
	// String.charAt(n) is about 15% worse for a 10K string
	// They are about equal for a length 50 string
	// String.charAt(n) is about 4 times better for a length 3 string
	// String.charAt(n) is best bet overall
	//
	// Append:
	// String.concat about twice as fast as StringBuffer.append
	// (not sure who tested this)
	/// Pattern used in {@link #stripAccents(String)}.
	/// Abbreviates a String using ellipses. This will turn
	/// "Now is the time for all good men" into "Now is the time for..."
	/// <p>Specifically:</p>
	/// <ul>
	/// <li>If the number of characters in {@code str} is less than or equal to
	/// {@code maxWidth}, return {@code str}.</li>
	/// <li>Else abbreviate it to {@code (substring(str, 0, max-3) + "...")}.</li>
	/// <li>If {@code maxWidth} is less than {@code 4}, throw an
	/// {@link IllegalArgumentException}.</li>
	/// <li>In no case will it return a String of length greater than
	/// {@code maxWidth}.</li>
	/// </ul>
	/// <pre>
	/// StringUtils.abbreviate(null, *)      = null
	/// StringUtils.abbreviate("", 4)        = ""
	/// StringUtils.abbreviate("abcdefg", 6) = "abc..."
	/// StringUtils.abbreviate("abcdefg", 7) = "abcdefg"
	/// StringUtils.abbreviate("abcdefg", 8) = "abcdefg"
	/// StringUtils.abbreviate("abcdefg", 4) = "a..."
	/// StringUtils.abbreviate("abcdefg", 3) = IllegalArgumentException
	/// </pre>
	/// @param str  the String to check, may be null.
	/// @param maxWidth  maximum length of result String, must be at least 4.
	/// @return abbreviated String, {@code null} if null String input.
	/// @throws IllegalArgumentException if the width is too small.
	/// @since 2.0
	pub fn abbreviate(str: &java::lang::String, max_width: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::abbreviate(str, crate::org::apache::commons::lang3::string_utils::StringUtils::ELLIPSIS3, 0, max_width)?;
	}

	/// Abbreviates a String using ellipses. This will turn "Now is the time for all good men" into "...is the time for..."
	/// <p>
	/// Works like {@code abbreviate(String, int)}, but allows you to specify a "left edge" offset. Note that this left edge is not necessarily going to be the
	/// leftmost character in the result, or the first character following the ellipses, but it will appear somewhere in the result.
	/// <p>
	/// In no case will it return a String of length greater than {@code maxWidth}.
	/// </p>
	/// <pre>
	/// StringUtils.abbreviate(null, *, *)                = null
	/// StringUtils.abbreviate("", 0, 4)                  = ""
	/// StringUtils.abbreviate("abcdefghijklmno", -1, 10) = "abcdefg..."
	/// StringUtils.abbreviate("abcdefghijklmno", 0, 10)  = "abcdefg..."
	/// StringUtils.abbreviate("abcdefghijklmno", 1, 10)  = "abcdefg..."
	/// StringUtils.abbreviate("abcdefghijklmno", 4, 10)  = "abcdefg..."
	/// StringUtils.abbreviate("abcdefghijklmno", 5, 10)  = "...fghi..."
	/// StringUtils.abbreviate("abcdefghijklmno", 6, 10)  = "...ghij..."
	/// StringUtils.abbreviate("abcdefghijklmno", 8, 10)  = "...ijklmno"
	/// StringUtils.abbreviate("abcdefghijklmno", 10, 10) = "...ijklmno"
	/// StringUtils.abbreviate("abcdefghijklmno", 12, 10) = "...ijklmno"
	/// StringUtils.abbreviate("abcdefghij", 0, 3)        = IllegalArgumentException
	/// StringUtils.abbreviate("abcdefghij", 5, 6)        = IllegalArgumentException
	/// </pre>
	/// @param str      the String to check, may be null.
	/// @param offset   left edge of source String.
	/// @param maxWidth maximum length of result String, must be at least 4.
	/// @return abbreviated String, {@code null} if null String input.
	/// @throws IllegalArgumentException if the width is too small.
	/// @since 2.0
	pub fn abbreviate(str: &java::lang::String, offset: i32, max_width: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::abbreviate(str, crate::org::apache::commons::lang3::string_utils::StringUtils::ELLIPSIS3, offset, max_width)?;
	}

	/// Abbreviates a String using another given String as replacement marker. This will turn "Now is the time for all good men" into "Now is the time for..." if
	/// "..." was defined as the replacement marker.
	/// <p>
	/// Specifically:
	/// </p>
	/// <ul>
	/// <li>If the number of characters in {@code str} is less than or equal to {@code maxWidth}, return {@code str}.</li>
	/// <li>Else abbreviate it to {@code (substring(str, 0, max-abbrevMarker.length) + abbrevMarker)}.</li>
	/// <li>If {@code maxWidth} is less than {@code abbrevMarker.length + 1}, throw an {@link IllegalArgumentException}.</li>
	/// <li>In no case will it return a String of length greater than {@code maxWidth}.</li>
	/// </ul>
	/// <pre>
	/// StringUtils.abbreviate(null, "...", *)      = null
	/// StringUtils.abbreviate("abcdefg", null, *)  = "abcdefg"
	/// StringUtils.abbreviate("", "...", 4)        = ""
	/// StringUtils.abbreviate("abcdefg", ".", 5)   = "abcd."
	/// StringUtils.abbreviate("abcdefg", ".", 7)   = "abcdefg"
	/// StringUtils.abbreviate("abcdefg", ".", 8)   = "abcdefg"
	/// StringUtils.abbreviate("abcdefg", "..", 4)  = "ab.."
	/// StringUtils.abbreviate("abcdefg", "..", 3)  = "a.."
	/// StringUtils.abbreviate("abcdefg", "..", 2)  = IllegalArgumentException
	/// StringUtils.abbreviate("abcdefg", "...", 3) = IllegalArgumentException
	/// </pre>
	/// @param str          the String to check, may be null.
	/// @param abbrevMarker the String used as replacement marker.
	/// @param maxWidth     maximum length of result String, must be at least {@code abbrevMarker.length + 1}.
	/// @return abbreviated String, {@code null} if null String input.
	/// @throws IllegalArgumentException if the width is too small.
	/// @since 3.6
	pub fn abbreviate(str: &java::lang::String, abbrev_marker: &java::lang::String, max_width: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::abbreviate(str, abbrev_marker, 0, max_width)?;
	}

	/// Abbreviates a String using a given replacement marker. This will turn "Now is the time for all good men" into "...is the time for..." if "..." was
	/// defined as the replacement marker.
	/// <p>
	/// Works like {@code abbreviate(String, String, int)}, but allows you to specify a "left edge" offset. Note that this left edge is not necessarily going to
	/// be the leftmost character in the result, or the first character following the replacement marker, but it will appear somewhere in the result.
	/// <p>
	/// In no case will it return a String of length greater than {@code maxWidth}.
	/// </p>
	/// <pre>
	/// StringUtils.abbreviate(null, null, *, *)                 = null
	/// StringUtils.abbreviate("abcdefghijklmno", null, *, *)    = "abcdefghijklmno"
	/// StringUtils.abbreviate("", "...", 0, 4)                  = ""
	/// StringUtils.abbreviate("abcdefghijklmno", "---", -1, 10) = "abcdefg---"
	/// StringUtils.abbreviate("abcdefghijklmno", ",", 0, 10)    = "abcdefghi,"
	/// StringUtils.abbreviate("abcdefghijklmno", ",", 1, 10)    = "abcdefghi,"
	/// StringUtils.abbreviate("abcdefghijklmno", ",", 2, 10)    = "abcdefghi,"
	/// StringUtils.abbreviate("abcdefghijklmno", "::", 4, 10)   = "::efghij::"
	/// StringUtils.abbreviate("abcdefghijklmno", "...", 6, 10)  = "...ghij..."
	/// StringUtils.abbreviate("abcdefghijklmno", "*", 9, 10)    = "*ghijklmno"
	/// StringUtils.abbreviate("abcdefghijklmno", "'", 10, 10)   = "'ghijklmno"
	/// StringUtils.abbreviate("abcdefghijklmno", "!", 12, 10)   = "!ghijklmno"
	/// StringUtils.abbreviate("abcdefghij", "abra", 0, 4)       = IllegalArgumentException
	/// StringUtils.abbreviate("abcdefghij", "...", 5, 6)        = IllegalArgumentException
	/// </pre>
	/// @param str          the String to check, may be null.
	/// @param abbrevMarker the String used as replacement marker.
	/// @param offset       left edge of source String.
	/// @param maxWidth     maximum length of result String, must be at least 4.
	/// @return abbreviated String, {@code null} if null String input.
	/// @throws IllegalArgumentException if the width is too small.
	/// @since 3.6
	pub fn abbreviate(str: &java::lang::String, abbrev_marker: &java::lang::String, mut offset: i32, max_width: i32) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_not_empty(str) && crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY.equals(abbrev_marker) && max_width > 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::substring(str, 0, max_width);
		}
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_any_empty(str, abbrev_marker) {
			return str;
		}
		/* final */ let abbrev_marker_length: i32 = abbrev_marker.length();
		/* final */ let min_abbrev_width: i32 = abbrev_marker_length + 1;
		/* final */ let min_abbrev_width_offset: i32 = abbrev_marker_length + abbrev_marker_length + 1;
		if max_width < min_abbrev_width {
			return Err(IllegalArgumentException::new(&String::format("Minimum abbreviation width is %d", min_abbrev_width)));
		}
		/* final */ let str_len: i32 = str.length();
		if str_len <= max_width {
			return str;
		}
		if offset > str_len {
			offset = str_len;
		}
		if str_len - offset < max_width - abbrev_marker_length {
			offset = str_len - (max_width - abbrev_marker_length);
		}
		if offset <= abbrev_marker_length + 1 {
			return str.substring(0, max_width - abbrev_marker_length) + abbrev_marker;
		}
		if max_width < min_abbrev_width_offset {
			return Err(IllegalArgumentException::new(&String::format("Minimum abbreviation width with offset is %d", min_abbrev_width_offset)));
		}
		if offset + max_width - abbrev_marker_length < str_len {
			return abbrev_marker + crate::org::apache::commons::lang3::string_utils::StringUtils::abbreviate(&str.substring(offset), abbrev_marker, max_width - abbrev_marker_length)?;
		}
		return abbrev_marker + str.substring(str_len - (max_width - abbrev_marker_length));
	}

	/// Abbreviates a String to the length passed, replacing the middle characters with the supplied replacement String.
	/// <p>
	/// This abbreviation only occurs if the following criteria is met:
	/// </p>
	/// <ul>
	/// <li>Neither the String for abbreviation nor the replacement String are null or empty</li>
	/// <li>The length to truncate to is less than the length of the supplied String</li>
	/// <li>The length to truncate to is greater than 0</li>
	/// <li>The abbreviated String will have enough room for the length supplied replacement String and the first and last characters of the supplied String for
	/// abbreviation</li>
	/// </ul>
	/// <p>
	/// Otherwise, the returned String will be the same as the supplied String for abbreviation.
	/// </p>
	/// <pre>
	/// StringUtils.abbreviateMiddle(null, null, 0)    = null
	/// StringUtils.abbreviateMiddle("abc", null, 0)   = "abc"
	/// StringUtils.abbreviateMiddle("abc", ".", 0)    = "abc"
	/// StringUtils.abbreviateMiddle("abc", ".", 3)    = "abc"
	/// StringUtils.abbreviateMiddle("abcdef", ".", 4) = "ab.f"
	/// </pre>
	/// @param str    the String to abbreviate, may be null.
	/// @param middle the String to replace the middle characters with, may be null.
	/// @param length the length to abbreviate {@code str} to.
	/// @return the abbreviated String if the above criteria is met, or the original String supplied for abbreviation.
	/// @since 2.5
	pub fn abbreviate_middle(str: &java::lang::String, middle: &java::lang::String, length: i32) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_any_empty(str, middle) || length >= str.length() || length < middle.length() + 2 {
			return str;
		}
		/* final */ let target_sting: i32 = length - middle.length();
		/* final */ let start_offset: i32 = target_sting / 2 + target_sting % 2;
		/* final */ let end_offset: i32 = str.length() - target_sting / 2;
		return str.substring(0, start_offset) + middle + str.substring(end_offset);
	}

	/// Appends the suffix to the end of the string if the string does not already end with any of the suffixes.
	/// <pre>
	/// StringUtils.appendIfMissing(null, null)      = null
	/// StringUtils.appendIfMissing("abc", null)     = "abc"
	/// StringUtils.appendIfMissing("", "xyz"        = "xyz"
	/// StringUtils.appendIfMissing("abc", "xyz")    = "abcxyz"
	/// StringUtils.appendIfMissing("abcxyz", "xyz") = "abcxyz"
	/// StringUtils.appendIfMissing("abcXYZ", "xyz") = "abcXYZxyz"
	/// </pre>
	/// <p>
	/// With additional suffixes,
	/// </p>
	/// <pre>
	/// StringUtils.appendIfMissing(null, null, null)       = null
	/// StringUtils.appendIfMissing("abc", null, null)      = "abc"
	/// StringUtils.appendIfMissing("", "xyz", null)        = "xyz"
	/// StringUtils.appendIfMissing("abc", "xyz", new CharSequence[]{null}) = "abcxyz"
	/// StringUtils.appendIfMissing("abc", "xyz", "")       = "abc"
	/// StringUtils.appendIfMissing("abc", "xyz", "mno")    = "abcxyz"
	/// StringUtils.appendIfMissing("abcxyz", "xyz", "mno") = "abcxyz"
	/// StringUtils.appendIfMissing("abcmno", "xyz", "mno") = "abcmno"
	/// StringUtils.appendIfMissing("abcXYZ", "xyz", "mno") = "abcXYZxyz"
	/// StringUtils.appendIfMissing("abcMNO", "xyz", "mno") = "abcMNOxyz"
	/// </pre>
	/// @param str      The string.
	/// @param suffix   The suffix to append to the end of the string.
	/// @param suffixes Additional suffixes that are valid terminators.
	/// @return A new String if suffix was appended, the same string otherwise.
	/// @since 3.2
	/// @deprecated Use {@link Strings#appendIfMissing(String, CharSequence, CharSequence...) Strings.CS.appendIfMissing(String, CharSequence, CharSequence...)}.
	pub fn append_if_missing(str: &java::lang::String, suffix: &java::lang::CharSequence, suffixes: &[java::lang::CharSequence]) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CS.append_if_missing(str, suffix, suffixes);
	}

	/// Appends the suffix to the end of the string if the string does not
	/// already end, case-insensitive, with any of the suffixes.
	/// <pre>
	/// StringUtils.appendIfMissingIgnoreCase(null, null)      = null
	/// StringUtils.appendIfMissingIgnoreCase("abc", null)     = "abc"
	/// StringUtils.appendIfMissingIgnoreCase("", "xyz")       = "xyz"
	/// StringUtils.appendIfMissingIgnoreCase("abc", "xyz")    = "abcxyz"
	/// StringUtils.appendIfMissingIgnoreCase("abcxyz", "xyz") = "abcxyz"
	/// StringUtils.appendIfMissingIgnoreCase("abcXYZ", "xyz") = "abcXYZ"
	/// </pre>
	/// <p>With additional suffixes,</p>
	/// <pre>
	/// StringUtils.appendIfMissingIgnoreCase(null, null, null)       = null
	/// StringUtils.appendIfMissingIgnoreCase("abc", null, null)      = "abc"
	/// StringUtils.appendIfMissingIgnoreCase("", "xyz", null)        = "xyz"
	/// StringUtils.appendIfMissingIgnoreCase("abc", "xyz", new CharSequence[]{null}) = "abcxyz"
	/// StringUtils.appendIfMissingIgnoreCase("abc", "xyz", "")       = "abc"
	/// StringUtils.appendIfMissingIgnoreCase("abc", "xyz", "mno")    = "abcxyz"
	/// StringUtils.appendIfMissingIgnoreCase("abcxyz", "xyz", "mno") = "abcxyz"
	/// StringUtils.appendIfMissingIgnoreCase("abcmno", "xyz", "mno") = "abcmno"
	/// StringUtils.appendIfMissingIgnoreCase("abcXYZ", "xyz", "mno") = "abcXYZ"
	/// StringUtils.appendIfMissingIgnoreCase("abcMNO", "xyz", "mno") = "abcMNO"
	/// </pre>
	/// @param str The string.
	/// @param suffix The suffix to append to the end of the string.
	/// @param suffixes Additional suffixes that are valid terminators.
	/// @return A new String if suffix was appended, the same string otherwise.
	/// @since 3.2
	/// @deprecated Use {@link Strings#appendIfMissing(String, CharSequence, CharSequence...) Strings.CI.appendIfMissing(String, CharSequence, CharSequence...)}.
	pub fn append_if_missing_ignore_case(str: &java::lang::String, suffix: &java::lang::CharSequence, suffixes: &[java::lang::CharSequence]) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CI.append_if_missing(str, suffix, suffixes);
	}

	/// Capitalizes a String changing the first character to title case as per {@link Character#toTitleCase(int)}. No other characters are changed.
	/// <p>
	/// For a word based algorithm, see {@link org.apache.commons.text.WordUtils#capitalize(String)}. A {@code null} input String returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.capitalize(null)    = null
	/// StringUtils.capitalize("")      = ""
	/// StringUtils.capitalize("cat")   = "Cat"
	/// StringUtils.capitalize("cAt")   = "CAt"
	/// StringUtils.capitalize("'cat'") = "'cat'"
	/// </pre>
	/// @param str the String to capitalize, may be null.
	/// @return the capitalized String, {@code null} if null String input.
	/// @see org.apache.commons.text.WordUtils#capitalize(String)
	/// @see #uncapitalize(String)
	/// @since 2.0
	pub fn capitalize(str: &java::lang::String) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) {
			return str;
		}
		/* final */ let first_codepoint: i32 = str.codePointAt(0);
		/* final */ let new_code_point: i32 = Character::toTitleCase(first_codepoint);
		if first_codepoint == new_code_point {
			// already capitalized
			return str;
		}
		/* final */ let new_code_points: [i32; _] = str.codePoints().toArray();
		// copy the first code point
		new_code_points[0] = new_code_point;
		return String::new(new_code_points, 0, new_code_points.length);
	}

	/// Centers a String in a larger String of size {@code size} using the space character (' ').
	/// <p>
	/// If the size is less than the String length, the original String is returned. A {@code null} String returns {@code null}. A negative size is treated as
	/// zero.
	/// </p>
	/// <p>
	/// Equivalent to {@code center(str, size, " ")}.
	/// </p>
	/// <pre>
	/// StringUtils.center(null, *)   = null
	/// StringUtils.center("", 4)     = "    "
	/// StringUtils.center("ab", -1)  = "ab"
	/// StringUtils.center("ab", 4)   = " ab "
	/// StringUtils.center("abcd", 2) = "abcd"
	/// StringUtils.center("a", 4)    = " a  "
	/// </pre>
	/// @param str  the String to center, may be null.
	/// @param size the int size of new String, negative treated as zero.
	/// @return centered String, {@code null} if null String input.
	pub fn center(str: &java::lang::String, size: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::center(str, size, ' ');
	}

	/// Centers a String in a larger String of size {@code size}. Uses a supplied character as the value to pad the String with.
	/// <p>
	/// If the size is less than the String length, the String is returned. A {@code null} String returns {@code null}. A negative size is treated as zero.
	/// </p>
	/// <pre>
	/// StringUtils.center(null, *, *)     = null
	/// StringUtils.center("", 4, ' ')     = "    "
	/// StringUtils.center("ab", -1, ' ')  = "ab"
	/// StringUtils.center("ab", 4, ' ')   = " ab "
	/// StringUtils.center("abcd", 2, ' ') = "abcd"
	/// StringUtils.center("a", 4, ' ')    = " a  "
	/// StringUtils.center("a", 4, 'y')    = "yayy"
	/// </pre>
	/// @param str     the String to center, may be null.
	/// @param size    the int size of new String, negative treated as zero.
	/// @param padChar the character to pad the new String with.
	/// @return centered String, {@code null} if null String input.
	/// @since 2.0
	pub fn center(str: &mut java::lang::String, size: i32, pad_char: u16) -> java::lang::String {
		if str == null || size <= 0 {
			return str;
		}
		/* final */ let str_len: i32 = str.length();
		/* final */ let pads: i32 = size - str_len;
		if pads <= 0 {
			return str;
		}
		str = crate::org::apache::commons::lang3::string_utils::StringUtils::left_pad(str, str_len + pads / 2, pad_char);
		return crate::org::apache::commons::lang3::string_utils::StringUtils::right_pad(str, size, pad_char);
	}

	/// Centers a String in a larger String of size {@code size}. Uses a supplied String as the value to pad the String with.
	/// <p>
	/// If the size is less than the String length, the String is returned. A {@code null} String returns {@code null}. A negative size is treated as zero.
	/// </p>
	/// <pre>
	/// StringUtils.center(null, *, *)     = null
	/// StringUtils.center("", 4, " ")     = "    "
	/// StringUtils.center("ab", -1, " ")  = "ab"
	/// StringUtils.center("ab", 4, " ")   = " ab "
	/// StringUtils.center("abcd", 2, " ") = "abcd"
	/// StringUtils.center("a", 4, " ")    = " a  "
	/// StringUtils.center("a", 4, "yz")   = "yayz"
	/// StringUtils.center("abc", 7, null) = "  abc  "
	/// StringUtils.center("abc", 7, "")   = "  abc  "
	/// </pre>
	/// @param str    the String to center, may be null.
	/// @param size   the int size of new String, negative treated as zero.
	/// @param padStr the String to pad the new String with, must not be null or empty.
	/// @return centered String, {@code null} if null String input.
	/// @throws IllegalArgumentException if padStr is {@code null} or empty.
	pub fn center(str: &mut java::lang::String, size: i32, pad_str: &mut java::lang::String) -> java::lang::String {
		if str == null || size <= 0 {
			return str;
		}
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(pad_str) {
			pad_str = crate::org::apache::commons::lang3::string_utils::StringUtils::SPACE;
		}
		/* final */ let str_len: i32 = str.length();
		/* final */ let pads: i32 = size - str_len;
		if pads <= 0 {
			return str;
		}
		str = crate::org::apache::commons::lang3::string_utils::StringUtils::left_pad(str, str_len + pads / 2, pad_str);
		return crate::org::apache::commons::lang3::string_utils::StringUtils::right_pad(str, size, pad_str);
	}

	/// Removes one newline from end of a String if it's there, otherwise leave it alone. A newline is &quot;{@code \n}&quot;, &quot;{@code \r}&quot;, or
	/// &quot;{@code \r\n}&quot;.
	/// <p>
	/// NOTE: This method changed in 2.0. It now more closely matches Perl chomp.
	/// </p>
	/// <pre>
	/// StringUtils.chomp(null)          = null
	/// StringUtils.chomp("")            = ""
	/// StringUtils.chomp("abc \r")      = "abc "
	/// StringUtils.chomp("abc\n")       = "abc"
	/// StringUtils.chomp("abc\r\n")     = "abc"
	/// StringUtils.chomp("abc\r\n\r\n") = "abc\r\n"
	/// StringUtils.chomp("abc\n\r")     = "abc\n"
	/// StringUtils.chomp("abc\n\rabc")  = "abc\n\rabc"
	/// StringUtils.chomp("\r")          = ""
	/// StringUtils.chomp("\n")          = ""
	/// StringUtils.chomp("\r\n")        = ""
	/// </pre>
	/// @param str the String to chomp a newline from, may be null.
	/// @return String without newline, {@code null} if null String input.
	pub fn chomp(str: &java::lang::String) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) {
			return str;
		}
		if str.length() == 1 {
			/* final */ let ch: char = str.charAt(0);
			if ch == crate::org::apache::commons::lang3::char_utils::CharUtils::CR || ch == crate::org::apache::commons::lang3::char_utils::CharUtils::LF {
				return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
			}
			return str;
		}
		let mut last_idx: i32 = str.length() - 1;
		/* final */ let last: char = str.charAt(last_idx);
		if last == crate::org::apache::commons::lang3::char_utils::CharUtils::LF {
			if str.charAt(last_idx - 1) == crate::org::apache::commons::lang3::char_utils::CharUtils::CR {
				last_idx -= 1;
			}
		} else if last != crate::org::apache::commons::lang3::char_utils::CharUtils::CR {
			last_idx += 1;
		}
		return str.substring(0, last_idx);
	}

	/// Removes {@code separator} from the end of {@code str} if it's there, otherwise leave it alone.
	/// <p>
	/// NOTE: This method changed in version 2.0. It now more closely matches Perl chomp. For the previous behavior, use
	/// {@link #substringBeforeLast(String, String)}. This method uses {@link String#endsWith(String)}.
	/// </p>
	/// <pre>
	/// StringUtils.chomp(null, *)         = null
	/// StringUtils.chomp("", *)           = ""
	/// StringUtils.chomp("foobar", "bar") = "foo"
	/// StringUtils.chomp("foobar", "baz") = "foobar"
	/// StringUtils.chomp("foo", "foo")    = ""
	/// StringUtils.chomp("foo ", "foo")   = "foo "
	/// StringUtils.chomp(" foo", "foo")   = " "
	/// StringUtils.chomp("foo", "foooo")  = "foo"
	/// StringUtils.chomp("foo", "")       = "foo"
	/// StringUtils.chomp("foo", null)     = "foo"
	/// </pre>
	/// @param str       the String to chomp from, may be null.
	/// @param separator separator String, may be null.
	/// @return String without trailing separator, {@code null} if null String input.
	/// @deprecated This feature will be removed in Lang 4, use {@link StringUtils#removeEnd(String, String)} instead.
	pub fn chomp(str: &java::lang::String, separator: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CS.remove_end(str, separator);
	}

	/// Removes the last character from a String.
	/// <p>
	/// If the String ends in {@code \r\n}, then remove both of them.
	/// </p>
	/// <pre>
	/// StringUtils.chop(null)          = null
	/// StringUtils.chop("")            = ""
	/// StringUtils.chop("abc \r")      = "abc "
	/// StringUtils.chop("abc\n")       = "abc"
	/// StringUtils.chop("abc\r\n")     = "abc"
	/// StringUtils.chop("abc")         = "ab"
	/// StringUtils.chop("abc\nabc")    = "abc\nab"
	/// StringUtils.chop("a")           = ""
	/// StringUtils.chop("\r")          = ""
	/// StringUtils.chop("\n")          = ""
	/// StringUtils.chop("\r\n")        = ""
	/// </pre>
	/// @param str the String to chop last character from, may be null.
	/// @return String without last character, {@code null} if null String input.
	pub fn chop(str: &java::lang::String) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		/* final */ let str_len: i32 = str.length();
		if str_len < 2 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let last_idx: i32 = str_len - 1;
		/* final */ let ret: String = str.substring(0, last_idx);
		/* final */ let last: char = str.charAt(last_idx);
		if last == crate::org::apache::commons::lang3::char_utils::CharUtils::LF && ret.charAt(last_idx - 1) == crate::org::apache::commons::lang3::char_utils::CharUtils::CR {
			return ret.substring(0, last_idx - 1);
		}
		return ret;
	}

	/// Compares two Strings lexicographically, as per {@link String#compareTo(String)}, returning :
	/// <ul>
	/// <li>{@code int = 0}, if {@code str1} is equal to {@code str2} (or both {@code null})</li>
	/// <li>{@code int < 0}, if {@code str1} is less than {@code str2}</li>
	/// <li>{@code int > 0}, if {@code str1} is greater than {@code str2}</li>
	/// </ul>
	/// <p>
	/// This is a {@code null} safe version of:
	/// </p>
	/// <pre>
	/// str1.compareTo(str2)
	/// </pre>
	/// <p>
	/// {@code null} value is considered less than non-{@code null} value. Two {@code null} references are considered equal.
	/// </p>
	/// <pre>{@code
	/// StringUtils.compare(null, null)   = 0
	/// StringUtils.compare(null , "a")   < 0
	/// StringUtils.compare("a", null)   > 0
	/// StringUtils.compare("abc", "abc") = 0
	/// StringUtils.compare("a", "b")     < 0
	/// StringUtils.compare("b", "a")     > 0
	/// StringUtils.compare("a", "B")     > 0
	/// StringUtils.compare("ab", "abc")  < 0
	/// }</pre>
	/// @param str1 the String to compare from.
	/// @param str2 the String to compare to.
	/// @return &lt; 0, 0, &gt; 0, if {@code str1} is respectively less, equal or greater than {@code str2}.
	/// @see #compare(String, String, boolean)
	/// @see String#compareTo(String)
	/// @since 3.5
	/// @deprecated Use {@link Strings#compare(String, String) Strings.CS.compare(String, String)}.
	pub fn compare(str1: &java::lang::String, str2: &java::lang::String) -> i32 {
		return crate::org::apache::commons::lang3::strings::CS.compare(str1, str2);
	}

	/// Compares two Strings lexicographically, as per {@link String#compareTo(String)}, returning :
	/// <ul>
	/// <li>{@code int = 0}, if {@code str1} is equal to {@code str2} (or both {@code null})</li>
	/// <li>{@code int < 0}, if {@code str1} is less than {@code str2}</li>
	/// <li>{@code int > 0}, if {@code str1} is greater than {@code str2}</li>
	/// </ul>
	/// <p>
	/// This is a {@code null} safe version of :
	/// </p>
	/// <pre>
	/// str1.compareTo(str2)
	/// </pre>
	/// <p>
	/// {@code null} inputs are handled according to the {@code nullIsLess} parameter. Two {@code null} references are considered equal.
	/// </p>
	/// <pre>{@code
	/// StringUtils.compare(null, null, *)     = 0
	/// StringUtils.compare(null , "a", true)  < 0
	/// StringUtils.compare(null , "a", false) > 0
	/// StringUtils.compare("a", null, true)   > 0
	/// StringUtils.compare("a", null, false)  < 0
	/// StringUtils.compare("abc", "abc", *)   = 0
	/// StringUtils.compare("a", "b", *)       < 0
	/// StringUtils.compare("b", "a", *)       > 0
	/// StringUtils.compare("a", "B", *)       > 0
	/// StringUtils.compare("ab", "abc", *)    < 0
	/// }</pre>
	/// @param str1       the String to compare from.
	/// @param str2       the String to compare to.
	/// @param nullIsLess whether consider {@code null} value less than non-{@code null} value.
	/// @return &lt; 0, 0, &gt; 0, if {@code str1} is respectively less, equal ou greater than {@code str2}.
	/// @see String#compareTo(String)
	/// @since 3.5
	pub fn compare(str1: &java::lang::String, str2: &java::lang::String, null_is_less: bool) -> i32 {
		if str1 == str2 {
			// NOSONARLINT this intentionally uses == to allow for both null
			return 0;
		}
		if str1 == null {
			return if null_is_less { -1 } else { 1 };
		}
		if str2 == null {
			return if null_is_less { 1 } else { -1 };
		}
		return str1.compareTo(str2);
	}

	/// Compares two Strings lexicographically, ignoring case differences, as per {@link String#compareToIgnoreCase(String)}, returning :
	/// <ul>
	/// <li>{@code int = 0}, if {@code str1} is equal to {@code str2} (or both {@code null})</li>
	/// <li>{@code int < 0}, if {@code str1} is less than {@code str2}</li>
	/// <li>{@code int > 0}, if {@code str1} is greater than {@code str2}</li>
	/// </ul>
	/// <p>
	/// This is a {@code null} safe version of:
	/// </p>
	/// <pre>
	/// str1.compareToIgnoreCase(str2)
	/// </pre>
	/// <p>
	/// {@code null} value is considered less than non-{@code null} value. Two {@code null} references are considered equal. Comparison is case insensitive.
	/// </p>
	/// <pre>{@code
	/// StringUtils.compareIgnoreCase(null, null)   = 0
	/// StringUtils.compareIgnoreCase(null , "a")   < 0
	/// StringUtils.compareIgnoreCase("a", null)    > 0
	/// StringUtils.compareIgnoreCase("abc", "abc") = 0
	/// StringUtils.compareIgnoreCase("abc", "ABC") = 0
	/// StringUtils.compareIgnoreCase("a", "b")     < 0
	/// StringUtils.compareIgnoreCase("b", "a")     > 0
	/// StringUtils.compareIgnoreCase("a", "B")     < 0
	/// StringUtils.compareIgnoreCase("A", "b")     < 0
	/// StringUtils.compareIgnoreCase("ab", "ABC")  < 0
	/// }</pre>
	/// @param str1 the String to compare from.
	/// @param str2 the String to compare to.
	/// @return &lt; 0, 0, &gt; 0, if {@code str1} is respectively less, equal ou greater than {@code str2}, ignoring case differences.
	/// @see #compareIgnoreCase(String, String, boolean)
	/// @see String#compareToIgnoreCase(String)
	/// @since 3.5
	/// @deprecated Use {@link Strings#compare(String, String) Strings.CI.compare(String, String)}.
	pub fn compare_ignore_case(str1: &java::lang::String, str2: &java::lang::String) -> i32 {
		return crate::org::apache::commons::lang3::strings::CI.compare(str1, str2);
	}

	/// Compares two Strings lexicographically, ignoring case differences, as per {@link String#compareToIgnoreCase(String)}, returning :
	/// <ul>
	/// <li>{@code int = 0}, if {@code str1} is equal to {@code str2} (or both {@code null})</li>
	/// <li>{@code int < 0}, if {@code str1} is less than {@code str2}</li>
	/// <li>{@code int > 0}, if {@code str1} is greater than {@code str2}</li>
	/// </ul>
	/// <p>
	/// This is a {@code null} safe version of :
	/// </p>
	/// <pre>
	/// str1.compareToIgnoreCase(str2)
	/// </pre>
	/// <p>
	/// {@code null} inputs are handled according to the {@code nullIsLess} parameter. Two {@code null} references are considered equal. Comparison is case
	/// insensitive.
	/// </p>
	/// <pre>{@code
	/// StringUtils.compareIgnoreCase(null, null, *)     = 0
	/// StringUtils.compareIgnoreCase(null , "a", true)  < 0
	/// StringUtils.compareIgnoreCase(null , "a", false) > 0
	/// StringUtils.compareIgnoreCase("a", null, true)   > 0
	/// StringUtils.compareIgnoreCase("a", null, false)  < 0
	/// StringUtils.compareIgnoreCase("abc", "abc", *)   = 0
	/// StringUtils.compareIgnoreCase("abc", "ABC", *)   = 0
	/// StringUtils.compareIgnoreCase("a", "b", *)       < 0
	/// StringUtils.compareIgnoreCase("b", "a", *)       > 0
	/// StringUtils.compareIgnoreCase("a", "B", *)       < 0
	/// StringUtils.compareIgnoreCase("A", "b", *)       < 0
	/// StringUtils.compareIgnoreCase("ab", "abc", *)    < 0
	/// }</pre>
	/// @param str1       the String to compare from.
	/// @param str2       the String to compare to.
	/// @param nullIsLess whether consider {@code null} value less than non-{@code null} value.
	/// @return &lt; 0, 0, &gt; 0, if {@code str1} is respectively less, equal ou greater than {@code str2}, ignoring case differences.
	/// @see String#compareToIgnoreCase(String)
	/// @since 3.5
	pub fn compare_ignore_case(str1: &java::lang::String, str2: &java::lang::String, null_is_less: bool) -> i32 {
		if str1 == str2 {
			// NOSONARLINT this intentionally uses == to allow for both null
			return 0;
		}
		if str1 == null {
			return if null_is_less { -1 } else { 1 };
		}
		if str2 == null {
			return if null_is_less { 1 } else { -1 };
		}
		return str1.compareToIgnoreCase(str2);
	}

	/// Tests if CharSequence contains a search CharSequence, handling {@code null}.
	/// This method uses {@link String#indexOf(String)} if possible.
	/// <p>A {@code null} CharSequence will return {@code false}.</p>
	/// <pre>
	/// StringUtils.contains(null, *)     = false
	/// StringUtils.contains(*, null)     = false
	/// StringUtils.contains("", "")      = true
	/// StringUtils.contains("abc", "")   = true
	/// StringUtils.contains("abc", "a")  = true
	/// StringUtils.contains("abc", "z")  = false
	/// </pre>
	/// @param seq  the CharSequence to check, may be null
	/// @param searchSeq  the CharSequence to find, may be null
	/// @return true if the CharSequence contains the search CharSequence,
	/// false if not or {@code null} string input
	/// @since 2.0
	/// @since 3.0 Changed signature from contains(String, String) to contains(CharSequence, CharSequence)
	/// @deprecated Use {@link Strings#contains(CharSequence, CharSequence) Strings.CS.contains(CharSequence, CharSequence)}.
	pub fn contains(seq: &java::lang::CharSequence, search_seq: &java::lang::CharSequence) -> bool {
		return crate::org::apache::commons::lang3::strings::CS.contains(seq, search_seq);
	}

	/// Tests if CharSequence contains a search character, handling {@code null}. This method uses {@link String#indexOf(int)} if possible.
	/// <p>
	/// A {@code null} or empty ("") CharSequence will return {@code false}.
	/// </p>
	/// <pre>
	/// StringUtils.contains(null, *)    = false
	/// StringUtils.contains("", *)      = false
	/// StringUtils.contains("abc", 'a') = true
	/// StringUtils.contains("abc", 'z') = false
	/// </pre>
	/// @param seq        the CharSequence to check, may be null
	/// @param searchChar the character to find
	/// @return true if the CharSequence contains the search character, false if not or {@code null} string input
	/// @since 2.0
	/// @since 3.0 Changed signature from contains(String, int) to contains(CharSequence, int)
	pub fn contains(seq: &java::lang::CharSequence, search_char: i32) -> bool {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(seq) {
			return false;
		}
		return CharSequenceUtils::index_of(seq, search_char, 0) >= 0;
	}

	/// Tests if the CharSequence contains any character in the given set of characters.
	/// <p>
	/// A {@code null} CharSequence will return {@code false}. A {@code null} or zero length search array will return {@code false}.
	/// </p>
	/// <pre>
	/// StringUtils.containsAny(null, *)                  = false
	/// StringUtils.containsAny("", *)                    = false
	/// StringUtils.containsAny(*, null)                  = false
	/// StringUtils.containsAny(*, [])                    = false
	/// StringUtils.containsAny("zzabyycdxx", ['z', 'a']) = true
	/// StringUtils.containsAny("zzabyycdxx", ['b', 'y']) = true
	/// StringUtils.containsAny("zzabyycdxx", ['z', 'y']) = true
	/// StringUtils.containsAny("aba", ['z'])             = false
	/// </pre>
	/// @param cs          the CharSequence to check, may be null.
	/// @param searchChars the chars to search for, may be null.
	/// @return the {@code true} if any of the chars are found, {@code false} if no match or null input.
	/// @since 2.4
	/// @since 3.0 Changed signature from containsAny(String, char[]) to containsAny(CharSequence, char...)
	pub fn contains_any(cs: &java::lang::CharSequence, search_chars: &[u16]) -> bool {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(cs) || ArrayUtils::is_empty(search_chars) {
			return false;
		}
		/* final */ let cs_length: i32 = cs.length();
		/* final */ let search_length: i32 = search_chars.length;
		/* final */ let cs_last: i32 = cs_length - 1;
		/* final */ let search_last: i32 = search_length - 1;
		for i in 0..cs_length {
			/* final */ let ch: char = cs.charAt(i);
			for j in 0..search_length {
				if search_chars[j] == ch {
					if !Character::isHighSurrogate(ch) || j == search_last || i < cs_last && search_chars[j + 1] == cs.charAt(i + 1) {
						return true;
					}
				}
			}
		}
		return false;
	}

	/// Tests if the CharSequence contains any character in the given set of characters.
	/// <p>
	/// A {@code null} CharSequence will return {@code false}. A {@code null} search CharSequence will return {@code false}.
	/// </p>
	/// <pre>
	/// StringUtils.containsAny(null, *)               = false
	/// StringUtils.containsAny("", *)                 = false
	/// StringUtils.containsAny(*, null)               = false
	/// StringUtils.containsAny(*, "")                 = false
	/// StringUtils.containsAny("zzabyycdxx", "za")    = true
	/// StringUtils.containsAny("zzabyycdxx", "by")    = true
	/// StringUtils.containsAny("zzabyycdxx", "zy")    = true
	/// StringUtils.containsAny("zzabyycdxx", "\tx")   = true
	/// StringUtils.containsAny("zzabyycdxx", "$.#yF") = true
	/// StringUtils.containsAny("aba", "z")            = false
	/// </pre>
	/// @param cs          the CharSequence to check, may be null.
	/// @param searchChars the chars to search for, may be null.
	/// @return the {@code true} if any of the chars are found, {@code false} if no match or null input.
	/// @since 2.4
	/// @since 3.0 Changed signature from containsAny(String, String) to containsAny(CharSequence, CharSequence)
	pub fn contains_any(cs: &java::lang::CharSequence, search_chars: &java::lang::CharSequence) -> bool {
		if search_chars == null {
			return false;
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::contains_any(cs, &CharSequenceUtils::to_char_array(search_chars));
	}

	/// Tests if the CharSequence contains any of the CharSequences in the given array.
	/// <p>
	/// A {@code null} {@code cs} CharSequence will return {@code false}. A {@code null} or zero length search array will
	/// return {@code false}.
	/// </p>
	/// <pre>
	/// StringUtils.containsAny(null, *)            = false
	/// StringUtils.containsAny("", *)              = false
	/// StringUtils.containsAny(*, null)            = false
	/// StringUtils.containsAny(*, [])              = false
	/// StringUtils.containsAny("abcd", "ab", null) = true
	/// StringUtils.containsAny("abcd", "ab", "cd") = true
	/// StringUtils.containsAny("abc", "d", "abc")  = true
	/// </pre>
	/// @param cs The CharSequence to check, may be null.
	/// @param searchCharSequences The array of CharSequences to search for, may be null. Individual CharSequences may be
	/// null as well.
	/// @return {@code true} if any of the search CharSequences are found, {@code false} otherwise.
	/// @since 3.4
	/// @deprecated Use {@link Strings#containsAny(CharSequence, CharSequence...) Strings.CS.containsAny(CharSequence, CharSequence...)}.
	pub fn contains_any(cs: &java::lang::CharSequence, search_char_sequences: &[java::lang::CharSequence]) -> bool {
		return crate::org::apache::commons::lang3::strings::CS.contains_any(cs, search_char_sequences);
	}

	/// Tests if the CharSequence contains any of the CharSequences in the given array, ignoring case.
	/// <p>
	/// A {@code null} {@code cs} CharSequence will return {@code false}. A {@code null} or zero length search array will
	/// return {@code false}.
	/// </p>
	/// <pre>
	/// StringUtils.containsAny(null, *)            = false
	/// StringUtils.containsAny("", *)              = false
	/// StringUtils.containsAny(*, null)            = false
	/// StringUtils.containsAny(*, [])              = false
	/// StringUtils.containsAny("abcd", "ab", null) = true
	/// StringUtils.containsAny("abcd", "ab", "cd") = true
	/// StringUtils.containsAny("abc", "d", "abc")  = true
	/// StringUtils.containsAny("abc", "D", "ABC")  = true
	/// StringUtils.containsAny("ABC", "d", "abc")  = true
	/// </pre>
	/// @param cs The CharSequence to check, may be null.
	/// @param searchCharSequences The array of CharSequences to search for, may be null. Individual CharSequences may be
	/// null as well.
	/// @return {@code true} if any of the search CharSequences are found, {@code false} otherwise
	/// @since 3.12.0
	/// @deprecated Use {@link Strings#containsAny(CharSequence, CharSequence...) Strings.CI.containsAny(CharSequence, CharSequence...)}.
	pub fn contains_any_ignore_case(cs: &java::lang::CharSequence, search_char_sequences: &[java::lang::CharSequence]) -> bool {
		return crate::org::apache::commons::lang3::strings::CI.contains_any(cs, search_char_sequences);
	}

	/// Tests if CharSequence contains a search CharSequence irrespective of case, handling {@code null}. Case-insensitivity is defined as by
	/// {@link String#equalsIgnoreCase(String)}.
	/// <p>
	/// A {@code null} CharSequence will return {@code false}.
	/// <pre>
	/// StringUtils.containsIgnoreCase(null, *)    = false
	/// StringUtils.containsIgnoreCase(*, null)    = false
	/// StringUtils.containsIgnoreCase("", "")     = true
	/// StringUtils.containsIgnoreCase("abc", "")  = true
	/// StringUtils.containsIgnoreCase("abc", "a") = true
	/// StringUtils.containsIgnoreCase("abc", "z") = false
	/// StringUtils.containsIgnoreCase("abc", "A") = true
	/// StringUtils.containsIgnoreCase("abc", "Z") = false
	/// </pre>
	/// @param str       the CharSequence to check, may be null.
	/// @param searchStr the CharSequence to find, may be null.
	/// @return true if the CharSequence contains the search CharSequence irrespective of case or false if not or {@code null} string input.
	/// @since 3.0 Changed signature from containsIgnoreCase(String, String) to containsIgnoreCase(CharSequence, CharSequence).
	/// @deprecated Use {@link Strings#contains(CharSequence, CharSequence) Strings.CI.contains(CharSequence, CharSequence)}.
	pub fn contains_ignore_case(str: &java::lang::CharSequence, search_str: &java::lang::CharSequence) -> bool {
		return crate::org::apache::commons::lang3::strings::CI.contains(str, search_str);
	}

	/// Tests that the CharSequence does not contain certain characters.
	/// <p>
	/// A {@code null} CharSequence will return {@code true}. A {@code null} invalid character array will return {@code true}. An empty CharSequence (length()=0)
	/// always returns true.
	/// </p>
	/// <pre>
	/// StringUtils.containsNone(null, *)       = true
	/// StringUtils.containsNone(*, null)       = true
	/// StringUtils.containsNone("", *)         = true
	/// StringUtils.containsNone("ab", '')      = true
	/// StringUtils.containsNone("abab", 'xyz') = true
	/// StringUtils.containsNone("ab1", 'xyz')  = true
	/// StringUtils.containsNone("abz", 'xyz')  = false
	/// </pre>
	/// @param cs          the CharSequence to check, may be null.
	/// @param searchChars an array of invalid chars, may be null.
	/// @return true if it contains none of the invalid chars, or is null.
	/// @since 2.0
	/// @since 3.0 Changed signature from containsNone(String, char[]) to containsNone(CharSequence, char...)
	pub fn contains_none(cs: &java::lang::CharSequence, search_chars: &[u16]) -> bool {
		if cs == null || search_chars == null {
			return true;
		}
		/* final */ let cs_len: i32 = cs.length();
		/* final */ let cs_last: i32 = cs_len - 1;
		/* final */ let search_len: i32 = search_chars.length;
		/* final */ let search_last: i32 = search_len - 1;
		for i in 0..cs_len {
			/* final */ let ch: char = cs.charAt(i);
			for j in 0..search_len {
				if search_chars[j] == ch {
					if !Character::isHighSurrogate(ch) || j == search_last || i < cs_last && search_chars[j + 1] == cs.charAt(i + 1) {
						return false;
					}
				}
			}
		}
		return true;
	}

	/// Tests that the CharSequence does not contain certain characters.
	/// <p>
	/// A {@code null} CharSequence will return {@code true}. A {@code null} invalid character array will return {@code true}. An empty String ("") always
	/// returns true.
	/// </p>
	/// <pre>
	/// StringUtils.containsNone(null, *)       = true
	/// StringUtils.containsNone(*, null)       = true
	/// StringUtils.containsNone("", *)         = true
	/// StringUtils.containsNone("ab", "")      = true
	/// StringUtils.containsNone("abab", "xyz") = true
	/// StringUtils.containsNone("ab1", "xyz")  = true
	/// StringUtils.containsNone("abz", "xyz")  = false
	/// </pre>
	/// @param cs           the CharSequence to check, may be null.
	/// @param invalidChars a String of invalid chars, may be null.
	/// @return true if it contains none of the invalid chars, or is null.
	/// @since 2.0
	/// @since 3.0 Changed signature from containsNone(String, String) to containsNone(CharSequence, String)
	pub fn contains_none(cs: &java::lang::CharSequence, invalid_chars: &java::lang::String) -> bool {
		if invalid_chars == null {
			return true;
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::contains_none(cs, &invalid_chars.toCharArray());
	}

	/// Tests if the CharSequence contains only certain characters.
	/// <p>
	/// A {@code null} CharSequence will return {@code false}. A {@code null} valid character array will return {@code false}. An empty CharSequence (length()=0)
	/// always returns {@code true}.
	/// </p>
	/// <pre>
	/// StringUtils.containsOnly(null, *)       = false
	/// StringUtils.containsOnly(*, null)       = false
	/// StringUtils.containsOnly("", *)         = true
	/// StringUtils.containsOnly("ab", '')      = false
	/// StringUtils.containsOnly("abab", 'abc') = true
	/// StringUtils.containsOnly("ab1", 'abc')  = false
	/// StringUtils.containsOnly("abz", 'abc')  = false
	/// </pre>
	/// @param cs    the String to check, may be null.
	/// @param valid an array of valid chars, may be null.
	/// @return true if it only contains valid chars and is non-null.
	/// @since 3.0 Changed signature from containsOnly(String, char[]) to containsOnly(CharSequence, char...)
	pub fn contains_only(cs: &java::lang::CharSequence, valid: &[u16]) -> bool {
		// All these pre-checks are to maintain API with an older version
		if valid == null || cs == null {
			return false;
		}
		if cs.length() == 0 {
			return true;
		}
		if valid.length == 0 {
			return false;
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::index_of_any_but(cs, valid) == crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
	}

	/// Tests if the CharSequence contains only certain characters.
	/// <p>
	/// A {@code null} CharSequence will return {@code false}. A {@code null} valid character String will return {@code false}. An empty String (length()=0)
	/// always returns {@code true}.
	/// </p>
	/// <pre>
	/// StringUtils.containsOnly(null, *)       = false
	/// StringUtils.containsOnly(*, null)       = false
	/// StringUtils.containsOnly("", *)         = true
	/// StringUtils.containsOnly("ab", "")      = false
	/// StringUtils.containsOnly("abab", "abc") = true
	/// StringUtils.containsOnly("ab1", "abc")  = false
	/// StringUtils.containsOnly("abz", "abc")  = false
	/// </pre>
	/// @param cs         the CharSequence to check, may be null.
	/// @param validChars a String of valid chars, may be null.
	/// @return true if it only contains valid chars and is non-null.
	/// @since 2.0
	/// @since 3.0 Changed signature from containsOnly(String, String) to containsOnly(CharSequence, String)
	pub fn contains_only(cs: &java::lang::CharSequence, valid_chars: &java::lang::String) -> bool {
		if cs == null || valid_chars == null {
			return false;
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::contains_only(cs, &valid_chars.toCharArray());
	}

	/// Tests whether the given CharSequence contains any whitespace characters.
	/// <p>
	/// Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <pre>
	/// StringUtils.containsWhitespace(null)       = false
	/// StringUtils.containsWhitespace("")         = false
	/// StringUtils.containsWhitespace("ab")       = false
	/// StringUtils.containsWhitespace(" ab")      = true
	/// StringUtils.containsWhitespace("a b")      = true
	/// StringUtils.containsWhitespace("ab ")      = true
	/// </pre>
	/// @param seq the CharSequence to check (may be {@code null}).
	/// @return {@code true} if the CharSequence is not empty and contains at least 1 (breaking) whitespace character.
	/// @since 3.0
	pub fn contains_whitespace(seq: &java::lang::CharSequence) -> bool {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(seq) {
			return false;
		}
		/* final */ let str_len: i32 = seq.length();
		for i in 0..str_len {
			if Character::isWhitespace(&seq.charAt(i)) {
				return true;
			}
		}
		return false;
	}

	fn convert_remaining_accent_characters(decomposed: &java::lang::StringBuilder) {
		for i in 0..decomposed.length() {
			/* final */ let char_at: char = decomposed.charAt(i);
			match char_at {
				'\u0141' => {
					decomposed.setCharAt(i, 'L');
				},
				'\u0142' => {
					decomposed.setCharAt(i, 'l');
				},
				// D with stroke
				'\u0110' => {
					// LATIN CAPITAL LETTER D WITH STROKE
					decomposed.setCharAt(i, 'D');
				},
				'\u0111' => {
					// LATIN SMALL LETTER D WITH STROKE
					decomposed.setCharAt(i, 'd');
				},
				// I with bar
				'\u0197' => {
					decomposed.setCharAt(i, 'I');
				},
				'\u0268' => {
					decomposed.setCharAt(i, 'i');
				},
				'\u1D7B' => {
					decomposed.setCharAt(i, 'I');
				},
				'\u1DA4' => {
					decomposed.setCharAt(i, 'i');
				},
				'\u1DA7' => {
					decomposed.setCharAt(i, 'I');
				},
				// U with bar
				'\u0244' => {
					// LATIN CAPITAL LETTER U BAR
					decomposed.setCharAt(i, 'U');
				},
				'\u0289' => {
					// LATIN SMALL LETTER U BAR
					decomposed.setCharAt(i, 'u');
				},
				'\u1D7E' => {
					// LATIN SMALL CAPITAL LETTER U WITH STROKE
					decomposed.setCharAt(i, 'U');
				},
				'\u1DB6' => {
					// MODIFIER LETTER SMALL U BAR
					decomposed.setCharAt(i, 'u');
				},
				// T with stroke
				'\u0166' => {
					// LATIN CAPITAL LETTER T WITH STROKE
					decomposed.setCharAt(i, 'T');
				},
				'\u0167' => {
					// LATIN SMALL LETTER T WITH STROKE
					decomposed.setCharAt(i, 't');
				},
				_ => {
				}
			}
		}
	}

	/// Counts how many times the char appears in the given string.
	/// <p>
	/// A {@code null} or empty ("") String input returns {@code 0}.
	/// </p>
	/// <pre>
	/// StringUtils.countMatches(null, *)     = 0
	/// StringUtils.countMatches("", *)       = 0
	/// StringUtils.countMatches("abba", 0)   = 0
	/// StringUtils.countMatches("abba", 'a') = 2
	/// StringUtils.countMatches("abba", 'b') = 2
	/// StringUtils.countMatches("abba", 'x') = 0
	/// </pre>
	/// @param str the CharSequence to check, may be null.
	/// @param ch  the char to count.
	/// @return the number of occurrences, 0 if the CharSequence is {@code null}.
	/// @since 3.4
	pub fn count_matches(str: &java::lang::CharSequence, ch: u16) -> i32 {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) {
			return 0;
		}
		let mut count: i32 = 0;
		// We could also call str.toCharArray() for faster lookups but that would generate more garbage.
		for i in 0..str.length() {
			if ch == str.charAt(i) {
				count += 1;
			}
		}
		return count;
	}

	/// Counts how many times the substring appears in the larger string. Note that the code only counts non-overlapping matches.
	/// <p>
	/// A {@code null} or empty ("") String input returns {@code 0}.
	/// </p>
	/// <pre>
	/// StringUtils.countMatches(null, *)        = 0
	/// StringUtils.countMatches("", *)          = 0
	/// StringUtils.countMatches("abba", null)   = 0
	/// StringUtils.countMatches("abba", "")     = 0
	/// StringUtils.countMatches("abba", "a")    = 2
	/// StringUtils.countMatches("abba", "ab")   = 1
	/// StringUtils.countMatches("abba", "xxx")  = 0
	/// StringUtils.countMatches("ababa", "aba") = 1
	/// </pre>
	/// @param str the CharSequence to check, may be null.
	/// @param sub the substring to count, may be null.
	/// @return the number of occurrences, 0 if either CharSequence is {@code null}.
	/// @since 3.0 Changed signature from countMatches(String, String) to countMatches(CharSequence, CharSequence)
	pub fn count_matches(str: &java::lang::CharSequence, sub: &java::lang::CharSequence) -> i32 {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) || crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(sub) {
			return 0;
		}
		let mut count: i32 = 0;
		let mut idx: i32 = 0;
		while (idx = CharSequenceUtils::index_of(str, sub, idx)) != crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
			count += 1;
			idx += sub.length();
		}
		return count;
	}

	/// Returns either the passed in CharSequence, or if the CharSequence is {@link #isBlank(CharSequence) blank} (whitespaces, empty ({@code ""}) or
	/// {@code null}), the value of {@code defaultStr}.
	/// <p>
	/// Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <pre>
	/// StringUtils.defaultIfBlank(null, "NULL")  = "NULL"
	/// StringUtils.defaultIfBlank("", "NULL")    = "NULL"
	/// StringUtils.defaultIfBlank(" ", "NULL")   = "NULL"
	/// StringUtils.defaultIfBlank("bat", "NULL") = "bat"
	/// StringUtils.defaultIfBlank("", null)      = null
	/// </pre>
	/// @param <T>        the specific kind of CharSequence.
	/// @param str        the CharSequence to check, may be null.
	/// @param defaultStr the default CharSequence to return if {@code str} is {@link #isBlank(CharSequence) blank} (whitespaces, empty ({@code ""}) or
	/// {@code null}); may be null.
	/// @return the passed in CharSequence, or the default.
	/// @see StringUtils#defaultString(String, String)
	/// @see #isBlank(CharSequence)
	pub fn default_if_blank<T: java::lang::CharSequence>(str: T, default_str: T) -> T {
		return if crate::org::apache::commons::lang3::string_utils::StringUtils::is_blank(str) { default_str } else { str };
	}

	/// Returns either the passed in CharSequence, or if the CharSequence is empty or {@code null}, the value of {@code defaultStr}.
	/// <pre>
	/// StringUtils.defaultIfEmpty(null, "NULL")  = "NULL"
	/// StringUtils.defaultIfEmpty("", "NULL")    = "NULL"
	/// StringUtils.defaultIfEmpty(" ", "NULL")   = " "
	/// StringUtils.defaultIfEmpty("bat", "NULL") = "bat"
	/// StringUtils.defaultIfEmpty("", null)      = null
	/// </pre>
	/// @param <T>        the specific kind of CharSequence.
	/// @param str        the CharSequence to check, may be null.
	/// @param defaultStr the default CharSequence to return if the input is empty ("") or {@code null}, may be null.
	/// @return the passed in CharSequence, or the default.
	/// @see StringUtils#defaultString(String, String)
	pub fn default_if_empty<T: java::lang::CharSequence>(str: T, default_str: T) -> T {
		return if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) { default_str } else { str };
	}

	/// Returns either the passed in String, or if the String is {@code null}, an empty String ("").
	/// <pre>
	/// StringUtils.defaultString(null)  = ""
	/// StringUtils.defaultString("")    = ""
	/// StringUtils.defaultString("bat") = "bat"
	/// </pre>
	/// @param str the String to check, may be null.
	/// @return the passed in String, or the empty String if it was {@code null}.
	/// @see Objects#toString(Object, String)
	/// @see String#valueOf(Object)
	pub fn default_string(str: &java::lang::String) -> java::lang::String {
		return Objects::toString(str, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
	}

	/// Returns either the given String, or if the String is {@code null}, {@code nullDefault}.
	/// <pre>
	/// StringUtils.defaultString(null, "NULL")  = "NULL"
	/// StringUtils.defaultString("", "NULL")    = ""
	/// StringUtils.defaultString("bat", "NULL") = "bat"
	/// </pre>
	/// <p>
	/// Since this is now provided by Java, instead call {@link Objects#toString(Object, String)}:
	/// </p>
	/// <pre>
	/// Objects.toString(null, "NULL")  = "NULL"
	/// Objects.toString("", "NULL")    = ""
	/// Objects.toString("bat", "NULL") = "bat"
	/// </pre>
	/// @param str         the String to check, may be null.
	/// @param nullDefault the default String to return if the input is {@code null}, may be null.
	/// @return the passed in String, or the default if it was {@code null}.
	/// @see Objects#toString(Object, String)
	/// @see String#valueOf(Object)
	/// @deprecated Use {@link Objects#toString(Object, String)}.
	pub fn default_string(str: &java::lang::String, null_default: &java::lang::String) -> java::lang::String {
		return Objects::toString(str, null_default);
	}

	/// Deletes all whitespaces from a String as defined by {@link Character#isWhitespace(char)}.
	/// <pre>
	/// StringUtils.deleteWhitespace(null)         = null
	/// StringUtils.deleteWhitespace("")           = ""
	/// StringUtils.deleteWhitespace("abc")        = "abc"
	/// StringUtils.deleteWhitespace("   ab  c  ") = "abc"
	/// </pre>
	/// @param str the String to delete whitespace from, may be null.
	/// @return the String without whitespaces, {@code null} if null String input.
	pub fn delete_whitespace(str: &java::lang::String) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) {
			return str;
		}
		/* final */ let sz: i32 = str.length();
		/* final */ let chs: [Option<char>; sz] = [None; sz];
		let mut count: i32 = 0;
		for i in 0..sz {
			if !Character::isWhitespace(&str.charAt(i)) {
				chs[{ let count_ = count; count += 1; count_ }] = str.charAt(i);
			}
		}
		if count == sz {
			return str;
		}
		if count == 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return String::new(chs, 0, count);
	}

	/// Compares two Strings, and returns the portion where they differ. More precisely, return the remainder of the second String, starting from where it's
	/// different from the first. This means that the difference between "abc" and "ab" is the empty String and not "c".
	/// <p>
	/// For example, {@code difference("i am a machine", "i am a robot") -> "robot"}.
	/// </p>
	/// <pre>
	/// StringUtils.difference(null, null)       = null
	/// StringUtils.difference("", "")           = ""
	/// StringUtils.difference("", "abc")        = "abc"
	/// StringUtils.difference("abc", "")        = ""
	/// StringUtils.difference("abc", "abc")     = ""
	/// StringUtils.difference("abc", "ab")      = ""
	/// StringUtils.difference("ab", "abxyz")    = "xyz"
	/// StringUtils.difference("abcde", "abxyz") = "xyz"
	/// StringUtils.difference("abcde", "xyz")   = "xyz"
	/// </pre>
	/// @param str1 the first String, may be null.
	/// @param str2 the second String, may be null.
	/// @return the portion of str2 where it differs from str1; returns the empty String if they are equal.
	/// @see #indexOfDifference(CharSequence,CharSequence)
	/// @since 2.0
	pub fn difference(str1: &java::lang::String, str2: &java::lang::String) -> java::lang::String {
		if str1 == null {
			return str2;
		}
		if str2 == null {
			return str1;
		}
		/* final */ let at: i32 = crate::org::apache::commons::lang3::string_utils::StringUtils::index_of_difference(str1, str2);
		if at == crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return str2.substring(at);
	}

	/// Tests if a CharSequence ends with a specified suffix.
	/// <p>
	/// {@code null}s are handled without exceptions. Two {@code null} references are considered to be equal. The comparison is case-sensitive.
	/// </p>
	/// <pre>
	/// StringUtils.endsWith(null, null)      = true
	/// StringUtils.endsWith(null, "def")     = false
	/// StringUtils.endsWith("abcdef", null)  = false
	/// StringUtils.endsWith("abcdef", "def") = true
	/// StringUtils.endsWith("ABCDEF", "def") = false
	/// StringUtils.endsWith("ABCDEF", "cde") = false
	/// StringUtils.endsWith("ABCDEF", "")    = true
	/// </pre>
	/// @param str    the CharSequence to check, may be null.
	/// @param suffix the suffix to find, may be null.
	/// @return {@code true} if the CharSequence ends with the suffix, case-sensitive, or both {@code null}.
	/// @see String#endsWith(String)
	/// @since 2.4
	/// @since 3.0 Changed signature from endsWith(String, String) to endsWith(CharSequence, CharSequence)
	/// @deprecated Use {@link Strings#endsWith(CharSequence, CharSequence) Strings.CS.endsWith(CharSequence, CharSequence)}.
	pub fn ends_with(str: &java::lang::CharSequence, suffix: &java::lang::CharSequence) -> bool {
		return crate::org::apache::commons::lang3::strings::CS.ends_with(str, suffix);
	}

	/// Tests if a CharSequence ends with any of the provided case-sensitive suffixes.
	/// <pre>
	/// StringUtils.endsWithAny(null, null)                  = false
	/// StringUtils.endsWithAny(null, new String[] {"abc"})  = false
	/// StringUtils.endsWithAny("abcxyz", null)              = false
	/// StringUtils.endsWithAny("abcxyz", new String[] {""}) = true
	/// StringUtils.endsWithAny("abcxyz", new String[] {"xyz"}) = true
	/// StringUtils.endsWithAny("abcxyz", new String[] {null, "xyz", "abc"}) = true
	/// StringUtils.endsWithAny("abcXYZ", "def", "XYZ")      = true
	/// StringUtils.endsWithAny("abcXYZ", "def", "xyz")      = false
	/// </pre>
	/// @param sequence      the CharSequence to check, may be null.
	/// @param searchStrings the case-sensitive CharSequences to find, may be empty or contain {@code null}.
	/// @return {@code true} if the input {@code sequence} is {@code null} AND no {@code searchStrings} are provided, or the input {@code sequence} ends in any
	/// of the provided case-sensitive {@code searchStrings}.
	/// @see StringUtils#endsWith(CharSequence, CharSequence)
	/// @since 3.0
	/// @deprecated Use {@link Strings#endsWithAny(CharSequence, CharSequence...) Strings.CS.endsWithAny(CharSequence, CharSequence...)}.
	pub fn ends_with_any(sequence: &java::lang::CharSequence, search_strings: &[java::lang::CharSequence]) -> bool {
		return crate::org::apache::commons::lang3::strings::CS.ends_with_any(sequence, search_strings);
	}

	/// Case-insensitive check if a CharSequence ends with a specified suffix.
	/// <p>
	/// {@code null}s are handled without exceptions. Two {@code null} references are considered to be equal. The comparison is case insensitive.
	/// </p>
	/// <pre>
	/// StringUtils.endsWithIgnoreCase(null, null)      = true
	/// StringUtils.endsWithIgnoreCase(null, "def")     = false
	/// StringUtils.endsWithIgnoreCase("abcdef", null)  = false
	/// StringUtils.endsWithIgnoreCase("abcdef", "def") = true
	/// StringUtils.endsWithIgnoreCase("ABCDEF", "def") = true
	/// StringUtils.endsWithIgnoreCase("ABCDEF", "cde") = false
	/// </pre>
	/// @param str    the CharSequence to check, may be null
	/// @param suffix the suffix to find, may be null
	/// @return {@code true} if the CharSequence ends with the suffix, case-insensitive, or both {@code null}
	/// @see String#endsWith(String)
	/// @since 2.4
	/// @since 3.0 Changed signature from endsWithIgnoreCase(String, String) to endsWithIgnoreCase(CharSequence, CharSequence)
	/// @deprecated Use {@link Strings#endsWith(CharSequence, CharSequence) Strings.CI.endsWith(CharSequence, CharSequence)}.
	pub fn ends_with_ignore_case(str: &java::lang::CharSequence, suffix: &java::lang::CharSequence) -> bool {
		return crate::org::apache::commons::lang3::strings::CI.ends_with(str, suffix);
	}

	/// Compares two CharSequences, returning {@code true} if they represent equal sequences of characters.
	/// <p>
	/// {@code null}s are handled without exceptions. Two {@code null} references are considered to be equal. The comparison is <strong>case-sensitive</strong>.
	/// </p>
	/// <pre>
	/// StringUtils.equals(null, null)   = true
	/// StringUtils.equals(null, "abc")  = false
	/// StringUtils.equals("abc", null)  = false
	/// StringUtils.equals("abc", "abc") = true
	/// StringUtils.equals("abc", "ABC") = false
	/// </pre>
	/// @param cs1 the first CharSequence, may be {@code null}.
	/// @param cs2 the second CharSequence, may be {@code null}.
	/// @return {@code true} if the CharSequences are equal (case-sensitive), or both {@code null}.
	/// @since 3.0 Changed signature from equals(String, String) to equals(CharSequence, CharSequence)
	/// @see Object#equals(Object)
	/// @see #equalsIgnoreCase(CharSequence, CharSequence)
	/// @deprecated Use {@link Strings#equals(CharSequence, CharSequence) Strings.CS.equals(CharSequence, CharSequence)}.
	pub fn equals(cs1: &java::lang::CharSequence, cs2: &java::lang::CharSequence) -> bool {
		return crate::org::apache::commons::lang3::strings::CS.equals(cs1, cs2);
	}

	/// Compares given {@code string} to a CharSequences vararg of {@code searchStrings}, returning {@code true} if the {@code string} is equal to any of the
	/// {@code searchStrings}.
	/// <pre>
	/// StringUtils.equalsAny(null, (CharSequence[]) null) = false
	/// StringUtils.equalsAny(null, null, null)    = true
	/// StringUtils.equalsAny(null, "abc", "def")  = false
	/// StringUtils.equalsAny("abc", null, "def")  = false
	/// StringUtils.equalsAny("abc", "abc", "def") = true
	/// StringUtils.equalsAny("abc", "ABC", "DEF") = false
	/// </pre>
	/// @param string        to compare, may be {@code null}.
	/// @param searchStrings a vararg of strings, may be {@code null}.
	/// @return {@code true} if the string is equal (case-sensitive) to any other element of {@code searchStrings}; {@code false} if {@code searchStrings} is
	/// null or contains no matches.
	/// @since 3.5
	/// @deprecated Use {@link Strings#equalsAny(CharSequence, CharSequence...) Strings.CS.equalsAny(CharSequence, CharSequence...)}.
	pub fn equals_any(string: &java::lang::CharSequence, search_strings: &[java::lang::CharSequence]) -> bool {
		return crate::org::apache::commons::lang3::strings::CS.equals_any(string, search_strings);
	}

	/// Compares given {@code string} to a CharSequences vararg of {@code searchStrings},
	/// returning {@code true} if the {@code string} is equal to any of the {@code searchStrings}, ignoring case.
	/// <pre>
	/// StringUtils.equalsAnyIgnoreCase(null, (CharSequence[]) null) = false
	/// StringUtils.equalsAnyIgnoreCase(null, null, null)    = true
	/// StringUtils.equalsAnyIgnoreCase(null, "abc", "def")  = false
	/// StringUtils.equalsAnyIgnoreCase("abc", null, "def")  = false
	/// StringUtils.equalsAnyIgnoreCase("abc", "abc", "def") = true
	/// StringUtils.equalsAnyIgnoreCase("abc", "ABC", "DEF") = true
	/// </pre>
	/// @param string to compare, may be {@code null}.
	/// @param searchStrings a vararg of strings, may be {@code null}.
	/// @return {@code true} if the string is equal (case-insensitive) to any other element of {@code searchStrings};
	/// {@code false} if {@code searchStrings} is null or contains no matches.
	/// @since 3.5
	/// @deprecated Use {@link Strings#equalsAny(CharSequence, CharSequence...) Strings.CI.equalsAny(CharSequence, CharSequence...)}.
	pub fn equals_any_ignore_case(string: &java::lang::CharSequence, search_strings: &[java::lang::CharSequence]) -> bool {
		return crate::org::apache::commons::lang3::strings::CI.equals_any(string, search_strings);
	}

	/// Compares two CharSequences, returning {@code true} if they represent equal sequences of characters, ignoring case.
	/// <p>
	/// {@code null}s are handled without exceptions. Two {@code null} references are considered equal. The comparison is <strong>case insensitive</strong>.
	/// </p>
	/// <pre>
	/// StringUtils.equalsIgnoreCase(null, null)   = true
	/// StringUtils.equalsIgnoreCase(null, "abc")  = false
	/// StringUtils.equalsIgnoreCase("abc", null)  = false
	/// StringUtils.equalsIgnoreCase("abc", "abc") = true
	/// StringUtils.equalsIgnoreCase("abc", "ABC") = true
	/// </pre>
	/// @param cs1 the first CharSequence, may be {@code null}.
	/// @param cs2 the second CharSequence, may be {@code null}.
	/// @return {@code true} if the CharSequences are equal (case-insensitive), or both {@code null}.
	/// @since 3.0 Changed signature from equalsIgnoreCase(String, String) to equalsIgnoreCase(CharSequence, CharSequence)
	/// @see #equals(CharSequence, CharSequence)
	/// @deprecated Use {@link Strings#equals(CharSequence, CharSequence) Strings.CI.equals(CharSequence, CharSequence)}.
	pub fn equals_ignore_case(cs1: &java::lang::CharSequence, cs2: &java::lang::CharSequence) -> bool {
		return crate::org::apache::commons::lang3::strings::CI.equals(cs1, cs2);
	}

	/// Returns the first value in the array which is not empty (""), {@code null} or whitespace only.
	/// <p>
	/// Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <p>
	/// If all values are blank or the array is {@code null} or empty then {@code null} is returned.
	/// </p>
	/// <pre>
	/// StringUtils.firstNonBlank(null, null, null)     = null
	/// StringUtils.firstNonBlank(null, "", " ")        = null
	/// StringUtils.firstNonBlank("abc")                = "abc"
	/// StringUtils.firstNonBlank(null, "xyz")          = "xyz"
	/// StringUtils.firstNonBlank(null, "", " ", "xyz") = "xyz"
	/// StringUtils.firstNonBlank(null, "xyz", "abc")   = "xyz"
	/// StringUtils.firstNonBlank()                     = null
	/// </pre>
	/// @param <T>    the specific kind of CharSequence.
	/// @param values the values to test, may be {@code null} or empty.
	/// @return the first value from {@code values} which is not blank, or {@code null} if there are no non-blank values.
	/// @since 3.8
	pub fn first_non_blank<T: java::lang::CharSequence>(values: &[T]) -> T {
		if values != null {
			for /* final */ val in values {
				if crate::org::apache::commons::lang3::string_utils::StringUtils::is_not_blank(val) {
					return val;
				}
			}
		}
		unimplemented!();
	}

	/// Returns the first value in the array which is not empty.
	/// <p>
	/// If all values are empty or the array is {@code null} or empty then {@code null} is returned.
	/// </p>
	/// <pre>
	/// StringUtils.firstNonEmpty(null, null, null)   = null
	/// StringUtils.firstNonEmpty(null, null, "")     = null
	/// StringUtils.firstNonEmpty(null, "", " ")      = " "
	/// StringUtils.firstNonEmpty("abc")              = "abc"
	/// StringUtils.firstNonEmpty(null, "xyz")        = "xyz"
	/// StringUtils.firstNonEmpty("", "xyz")          = "xyz"
	/// StringUtils.firstNonEmpty(null, "xyz", "abc") = "xyz"
	/// StringUtils.firstNonEmpty()                   = null
	/// </pre>
	/// @param <T>    the specific kind of CharSequence.
	/// @param values the values to test, may be {@code null} or empty.
	/// @return the first value from {@code values} which is not empty, or {@code null} if there are no non-empty values.
	/// @since 3.8
	pub fn first_non_empty<T: java::lang::CharSequence>(values: &[T]) -> T {
		if values != null {
			for /* final */ val in values {
				if crate::org::apache::commons::lang3::string_utils::StringUtils::is_not_empty(val) {
					return val;
				}
			}
		}
		unimplemented!();
	}

	/// Calls {@link String#getBytes(Charset)} in a null-safe manner.
	/// @param string input string.
	/// @param charset The {@link Charset} to encode the {@link String}. If null, then use the default Charset.
	/// @return The empty byte[] if {@code string} is null, the result of {@link String#getBytes(Charset)} otherwise.
	/// @see String#getBytes(Charset)
	/// @since 3.10
	pub fn get_bytes(string: &java::lang::String, charset: &java::nio::charset::Charset) -> &[i8] {
		return if string == null { crate::org::apache::commons::lang3::array_utils::EMPTY_BYTE_ARRAY } else { string.getBytes(&Charsets::to_charset(charset)) };
	}

	/// Calls {@link String#getBytes(String)} in a null-safe manner.
	/// @param string input string.
	/// @param charset The {@link Charset} name to encode the {@link String}. If null, then use the default Charset.
	/// @return The empty byte[] if {@code string} is null, the result of {@link String#getBytes(String)} otherwise.
	/// @throws UnsupportedEncodingException Thrown when the named charset is not supported.
	/// @see String#getBytes(String)
	/// @since 3.10
	pub fn get_bytes(string: &java::lang::String, charset: &java::lang::String) -> &[i8] {
		return if string == null { crate::org::apache::commons::lang3::array_utils::EMPTY_BYTE_ARRAY } else { string.getBytes(&Charsets::to_charset_name(charset)) };
	}

	/// Compares all Strings in an array and returns the initial sequence of characters that is common to all of them.
	/// <p>
	/// For example, {@code getCommonPrefix("i am a machine", "i am a robot") -&gt; "i am a "}
	/// </p>
	/// <pre>
	/// StringUtils.getCommonPrefix(null)                             = ""
	/// StringUtils.getCommonPrefix(new String[] {})                  = ""
	/// StringUtils.getCommonPrefix(new String[] {"abc"})             = "abc"
	/// StringUtils.getCommonPrefix(new String[] {null, null})        = ""
	/// StringUtils.getCommonPrefix(new String[] {"", ""})            = ""
	/// StringUtils.getCommonPrefix(new String[] {"", null})          = ""
	/// StringUtils.getCommonPrefix(new String[] {"abc", null, null}) = ""
	/// StringUtils.getCommonPrefix(new String[] {null, null, "abc"}) = ""
	/// StringUtils.getCommonPrefix(new String[] {"", "abc"})         = ""
	/// StringUtils.getCommonPrefix(new String[] {"abc", ""})         = ""
	/// StringUtils.getCommonPrefix(new String[] {"abc", "abc"})      = "abc"
	/// StringUtils.getCommonPrefix(new String[] {"abc", "a"})        = "a"
	/// StringUtils.getCommonPrefix(new String[] {"ab", "abxyz"})     = "ab"
	/// StringUtils.getCommonPrefix(new String[] {"abcde", "abxyz"})  = "ab"
	/// StringUtils.getCommonPrefix(new String[] {"abcde", "xyz"})    = ""
	/// StringUtils.getCommonPrefix(new String[] {"xyz", "abcde"})    = ""
	/// StringUtils.getCommonPrefix(new String[] {"i am a machine", "i am a robot"}) = "i am a "
	/// </pre>
	/// @param strs array of String objects, entries may be null.
	/// @return the initial sequence of characters that are common to all Strings in the array; empty String if the array is null, the elements are all null or
	/// if there is no common prefix.
	/// @since 2.4
	pub fn get_common_prefix(strs: &[java::lang::String]) -> java::lang::String {
		if ArrayUtils::is_empty(strs) {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let smallest_index_of_diff: i32 = crate::org::apache::commons::lang3::string_utils::StringUtils::index_of_difference(strs);
		if smallest_index_of_diff == crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
			// all strings were identical
			if strs[0] == null {
				return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
			}
			return strs[0];
		}
		if smallest_index_of_diff == 0 {
			// there were no common initial characters
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		// we found a common initial character sequence
		return strs[0].substring(0, smallest_index_of_diff);
	}

	/// Checks if a String {@code str} contains Unicode digits, if yes then concatenate all the digits in {@code str} and return it as a String.
	/// <p>
	/// An empty ("") String will be returned if no digits found in {@code str}.
	/// </p>
	/// <pre>
	/// StringUtils.getDigits(null)                 = null
	/// StringUtils.getDigits("")                   = ""
	/// StringUtils.getDigits("abc")                = ""
	/// StringUtils.getDigits("1000$")              = "1000"
	/// StringUtils.getDigits("1123~45")            = "112345"
	/// StringUtils.getDigits("(541) 754-3010")     = "5417543010"
	/// StringUtils.getDigits("\u0967\u0968\u0969") = "\u0967\u0968\u0969"
	/// </pre>
	/// @param str the String to extract digits from, may be null.
	/// @return String with only digits, or an empty ("") String if no digits found, or {@code null} String if {@code str} is null.
	/// @since 3.6
	pub fn get_digits(str: &java::lang::String) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) {
			return str;
		}
		/* final */ let sz: i32 = str.length();
		/* final */ let str_digits: StringBuilder = StringBuilder::new(sz);
		for i in 0..sz {
			/* final */ let temp_char: char = str.charAt(i);
			if Character::isDigit(temp_char) {
				str_digits.append(temp_char);
			}
		}
		return str_digits.toString();
	}

	/// Gets the Fuzzy Distance which indicates the similarity score between two Strings.
	/// <p>
	/// This string matching algorithm is similar to the algorithms of editors such as Sublime Text, TextMate, Atom and others. One point is given for every
	/// matched character. Subsequent matches yield two bonus points. A higher score indicates a higher similarity.
	/// </p>
	/// <pre>
	/// StringUtils.getFuzzyDistance(null, null, null)                                    = IllegalArgumentException
	/// StringUtils.getFuzzyDistance("", "", Locale.ENGLISH)                              = 0
	/// StringUtils.getFuzzyDistance("Workshop", "b", Locale.ENGLISH)                     = 0
	/// StringUtils.getFuzzyDistance("Room", "o", Locale.ENGLISH)                         = 1
	/// StringUtils.getFuzzyDistance("Workshop", "w", Locale.ENGLISH)                     = 1
	/// StringUtils.getFuzzyDistance("Workshop", "ws", Locale.ENGLISH)                    = 2
	/// StringUtils.getFuzzyDistance("Workshop", "wo", Locale.ENGLISH)                    = 4
	/// StringUtils.getFuzzyDistance("Apache Software Foundation", "asf", Locale.ENGLISH) = 3
	/// </pre>
	/// @param term   a full term that should be matched against, must not be null.
	/// @param query  the query that will be matched against a term, must not be null.
	/// @param locale This string matching logic is case-insensitive. A locale is necessary to normalize both Strings to lower case.
	/// @return result score.
	/// @throws IllegalArgumentException if either String input {@code null} or Locale input {@code null}.
	/// @since 3.4
	/// @deprecated As of 3.6, use Apache Commons Text
	/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/similarity/FuzzyScore.html">
	/// FuzzyScore</a> instead.
	pub fn get_fuzzy_distance(term: &java::lang::CharSequence, query: &java::lang::CharSequence, locale: &java::util::Locale) -> i32 {
		if term == null || query == null {
			return Err(IllegalArgumentException::new("Strings must not be null"));
		}
		if locale == null {
			return Err(IllegalArgumentException::new("Locale must not be null"));
		}
		// fuzzy logic is case-insensitive. We normalize the Strings to lower
		// case right from the start. Turning characters to lower case
		// via Character.toLowerCase(char) is unfortunately insufficient
		// as it does not accept a locale.
		/* final */ let term_lower_case: String = term.toString().toLowerCase(locale);
		/* final */ let query_lower_case: String = query.toString().toLowerCase(locale);
		// the resulting score
		let mut score: i32 = 0;
		// the position in the term which will be scanned next for potential
		// query character matches
		let mut term_index: i32 = 0;
		// index of the previously matched character in the term
		let mut previous_matching_character_index: i32 = Integer::MIN_VALUE;
		for queryIndex in 0..query_lower_case.length() {
			/* final */ let query_char: char = query_lower_case.charAt(query_index);
			let mut term_character_match_found: bool = false;
			{
				while term_index < term_lower_case.length() && !term_character_match_found {
					/* final */ let term_char: char = term_lower_case.charAt(term_index);
					if query_char == term_char {
						// simple character matches result in one point
						score += 1;
						// the score.
						if previous_matching_character_index + 1 == term_index {
							score += 2;
						}
						previous_matching_character_index = term_index;
						// we can leave the nested loop. Every character in the
						// query can match at most one character in the term.
						term_character_match_found = true;
					}
					term_index += 1;
				}
			}
		}
		return score;
	}

	/// Returns either the passed in CharSequence, or if the CharSequence is {@link #isBlank(CharSequence) blank} (whitespaces, empty ({@code ""}) or
	/// {@code null}), the value supplied by {@code defaultStrSupplier}.
	/// <p>
	/// Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <p>
	/// Caller responsible for thread-safety and exception handling of default value supplier
	/// </p>
	/// <pre>
	/// {@code
	/// StringUtils.getIfBlank(null, () -> "NULL")   = "NULL"
	/// StringUtils.getIfBlank("", () -> "NULL")     = "NULL"
	/// StringUtils.getIfBlank(" ", () -> "NULL")    = "NULL"
	/// StringUtils.getIfBlank("bat", () -> "NULL")  = "bat"
	/// StringUtils.getIfBlank("", () -> null)       = null
	/// StringUtils.getIfBlank("", null)             = null
	/// }</pre>
	/// @param <T>             the specific kind of CharSequence.
	/// @param str             the CharSequence to check, may be null.
	/// @param defaultSupplier the supplier of default CharSequence to return if the input is {@link #isBlank(CharSequence) blank} (whitespaces, empty
	/// ({@code ""}) or {@code null}); may be null.
	/// @return the passed in CharSequence, or the default
	/// @see StringUtils#defaultString(String, String)
	/// @see #isBlank(CharSequence)
	/// @since 3.10
	pub fn get_if_blank<T: java::lang::CharSequence>(str: T, default_supplier: &java::util::function::Supplier) -> T {
		return if crate::org::apache::commons::lang3::string_utils::StringUtils::is_blank(str) { Suppliers::get(default_supplier) } else { str };
	}

	/// Returns either the passed in CharSequence, or if the CharSequence is empty or {@code null}, the value supplied by {@code defaultStrSupplier}.
	/// <p>
	/// Caller responsible for thread-safety and exception handling of default value supplier
	/// </p>
	/// <pre>
	/// {@code
	/// StringUtils.getIfEmpty(null, () -> "NULL")    = "NULL"
	/// StringUtils.getIfEmpty("", () -> "NULL")      = "NULL"
	/// StringUtils.getIfEmpty(" ", () -> "NULL")     = " "
	/// StringUtils.getIfEmpty("bat", () -> "NULL")   = "bat"
	/// StringUtils.getIfEmpty("", () -> null)        = null
	/// StringUtils.getIfEmpty("", null)              = null
	/// }
	/// </pre>
	/// @param <T>             the specific kind of CharSequence.
	/// @param str             the CharSequence to check, may be null.
	/// @param defaultSupplier the supplier of default CharSequence to return if the input is empty ("") or {@code null}, may be null.
	/// @return the passed in CharSequence, or the default.
	/// @see StringUtils#defaultString(String, String)
	/// @since 3.10
	pub fn get_if_empty<T: java::lang::CharSequence>(str: T, default_supplier: &java::util::function::Supplier) -> T {
		return if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) { Suppliers::get(default_supplier) } else { str };
	}

	/// Gets the Jaro Winkler Distance which indicates the similarity score between two Strings.
	/// <p>
	/// The Jaro measure is the weighted sum of percentage of matched characters from each file and transposed characters. Winkler increased this measure for
	/// matching initial characters.
	/// </p>
	/// <p>
	/// This implementation is based on the Jaro Winkler similarity algorithm from
	/// <a href="https://en.wikipedia.org/wiki/Jaro%E2%80%93Winkler_distance">https://en.wikipedia.org/wiki/Jaro%E2%80%93Winkler_distance</a>.
	/// </p>
	/// <pre>
	/// StringUtils.getJaroWinklerDistance(null, null)          = IllegalArgumentException
	/// StringUtils.getJaroWinklerDistance("", "")              = 0.0
	/// StringUtils.getJaroWinklerDistance("", "a")             = 0.0
	/// StringUtils.getJaroWinklerDistance("aaapppp", "")       = 0.0
	/// StringUtils.getJaroWinklerDistance("frog", "fog")       = 0.93
	/// StringUtils.getJaroWinklerDistance("fly", "ant")        = 0.0
	/// StringUtils.getJaroWinklerDistance("elephant", "hippo") = 0.44
	/// StringUtils.getJaroWinklerDistance("hippo", "elephant") = 0.44
	/// StringUtils.getJaroWinklerDistance("hippo", "zzzzzzzz") = 0.0
	/// StringUtils.getJaroWinklerDistance("hello", "hallo")    = 0.88
	/// StringUtils.getJaroWinklerDistance("ABC Corporation", "ABC Corp") = 0.93
	/// StringUtils.getJaroWinklerDistance("D N H Enterprises Inc", "D &amp; H Enterprises, Inc.") = 0.95
	/// StringUtils.getJaroWinklerDistance("My Gym Children's Fitness Center", "My Gym. Childrens Fitness") = 0.92
	/// StringUtils.getJaroWinklerDistance("PENNSYLVANIA", "PENNCISYLVNIA") = 0.88
	/// </pre>
	/// @param first  the first String, must not be null.
	/// @param second the second String, must not be null.
	/// @return result distance.
	/// @throws IllegalArgumentException if either String input {@code null}.
	/// @since 3.3
	/// @deprecated As of 3.6, use Apache Commons Text
	/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/similarity/JaroWinklerDistance.html">
	/// JaroWinklerDistance</a> instead.
	pub fn get_jaro_winkler_distance(first: &java::lang::CharSequence, second: &java::lang::CharSequence) -> f64 {
		/* final */ let DEFAULT_SCALING_FACTOR: f64 = 0.1;
		if first == null || second == null {
			return Err(IllegalArgumentException::new("Strings must not be null"));
		}
		/* final */ let mtp: [i32; _] = crate::org::apache::commons::lang3::string_utils::StringUtils::matches(first, second);
		/* final */ let m: f64 = mtp[0];
		if m == 0 {
			return 0D.0;
		}
		/* final */ let j: f64 = (m / first.length() + m / second.length() + (m - mtp[1]) / m) / 3;
		/* final */ let jw: f64 = if j < 0.7 { j } else { j + Math::min(DEFAULT_SCALING_FACTOR, 1D.0 / mtp[3]) * mtp[2] * (1D.0 - j) };
		return Math::round(jw * 100.0) / 100.0;
	}

	/// Gets the Levenshtein distance between two Strings.
	/// <p>
	/// This is the number of changes needed to change one String into another, where each change is a single character modification (deletion, insertion or
	/// substitution).
	/// </p>
	/// <p>
	/// The implementation uses a single-dimensional array of length s.length() + 1. See
	/// <a href="https://blog.softwx.net/2014/12/optimizing-levenshtein-algorithm-in-c.html">
	/// https://blog.softwx.net/2014/12/optimizing-levenshtein-algorithm-in-c.html</a> for details.
	/// </p>
	/// <pre>
	/// StringUtils.getLevenshteinDistance(null, *)             = IllegalArgumentException
	/// StringUtils.getLevenshteinDistance(*, null)             = IllegalArgumentException
	/// StringUtils.getLevenshteinDistance("", "")              = 0
	/// StringUtils.getLevenshteinDistance("", "a")             = 1
	/// StringUtils.getLevenshteinDistance("aaapppp", "")       = 7
	/// StringUtils.getLevenshteinDistance("frog", "fog")       = 1
	/// StringUtils.getLevenshteinDistance("fly", "ant")        = 3
	/// StringUtils.getLevenshteinDistance("elephant", "hippo") = 7
	/// StringUtils.getLevenshteinDistance("hippo", "elephant") = 7
	/// StringUtils.getLevenshteinDistance("hippo", "zzzzzzzz") = 8
	/// StringUtils.getLevenshteinDistance("hello", "hallo")    = 1
	/// </pre>
	/// @param s the first String, must not be null.
	/// @param t the second String, must not be null.
	/// @return result distance.
	/// @throws IllegalArgumentException if either String input {@code null}.
	/// @since 3.0 Changed signature from getLevenshteinDistance(String, String) to getLevenshteinDistance(CharSequence, CharSequence)
	/// @deprecated As of 3.6, use Apache Commons Text
	/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/similarity/LevenshteinDistance.html">
	/// LevenshteinDistance</a> instead.
	pub fn get_levenshtein_distance(s: &mut java::lang::CharSequence, t: &mut java::lang::CharSequence) -> i32 {
		if s == null || t == null {
			return Err(IllegalArgumentException::new("Strings must not be null"));
		}
		let mut n: i32 = s.length();
		let mut m: i32 = t.length();
		if n == 0 {
			return m;
		}
		if m == 0 {
			return n;
		}
		if n > m {
			// swap the input strings to consume less memory
			/* final */ let tmp: CharSequence = s;
			s = t;
			t = tmp;
			n = m;
			m = t.length();
		}
		/* final */ let p: [i32; n + 1] = [0; n + 1];
		// indexes into strings s and t
		// iterates through s
		let mut i: i32;
		// iterates through t
		let mut j: i32;
		let mut upperleft: i32;
		let mut upper: i32;
		// jth character of t
		let mut j_of_t: char;
		let mut cost: i32;
		{
			i = 0;
			while i <= n {
				p[i] = i;
				i += 1;
			}
		}
		{
			j = 1;
			while j <= m {
				upperleft = p[0];
				j_of_t = t.charAt(j - 1);
				p[0] = j;
				{
					i = 1;
					while i <= n {
						upper = p[i];
						cost = if s.charAt(i - 1) == j_of_t { 0 } else { 1 };
						// minimum of cell to the left+1, to the top+1, diagonally left and up +cost
						p[i] = Math::min(&Math::min(p[i - 1] + 1, p[i] + 1), upperleft + cost);
						upperleft = upper;
						i += 1;
					}
				}
				j += 1;
			}
		}
		return p[n];
	}

	/// Gets the Levenshtein distance between two Strings if it's less than or equal to a given threshold.
	/// <p>
	/// This is the number of changes needed to change one String into another, where each change is a single character modification (deletion, insertion or
	/// substitution).
	/// </p>
	/// <p>
	/// This implementation follows from Algorithms on Strings, Trees and Sequences by Dan Gusfield and Chas Emerick's implementation of the Levenshtein distance
	/// algorithm from <a href="https://web.archive.org/web/20120212021906/http%3A//www.merriampark.com/ld.htm">http://www.merriampark.com/ld.htm</a>
	/// </p>
	/// <pre>
	/// StringUtils.getLevenshteinDistance(null, *, *)             = IllegalArgumentException
	/// StringUtils.getLevenshteinDistance(*, null, *)             = IllegalArgumentException
	/// StringUtils.getLevenshteinDistance(*, *, -1)               = IllegalArgumentException
	/// StringUtils.getLevenshteinDistance("", "", 0)              = 0
	/// StringUtils.getLevenshteinDistance("aaapppp", "", 8)       = 7
	/// StringUtils.getLevenshteinDistance("aaapppp", "", 7)       = 7
	/// StringUtils.getLevenshteinDistance("aaapppp", "", 6))      = -1
	/// StringUtils.getLevenshteinDistance("elephant", "hippo", 7) = 7
	/// StringUtils.getLevenshteinDistance("elephant", "hippo", 6) = -1
	/// StringUtils.getLevenshteinDistance("hippo", "elephant", 7) = 7
	/// StringUtils.getLevenshteinDistance("hippo", "elephant", 6) = -1
	/// </pre>
	/// @param s         the first String, must not be null.
	/// @param t         the second String, must not be null.
	/// @param threshold the target threshold, must not be negative.
	/// @return result distance, or {@code -1} if the distance would be greater than the threshold.
	/// @throws IllegalArgumentException if either String input {@code null} or negative threshold.
	/// @deprecated As of 3.6, use Apache Commons Text
	/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/similarity/LevenshteinDistance.html">
	/// LevenshteinDistance</a> instead.
	pub fn get_levenshtein_distance(s: &mut java::lang::CharSequence, t: &mut java::lang::CharSequence, threshold: i32) -> i32 {
		if s == null || t == null {
			return Err(IllegalArgumentException::new("Strings must not be null"));
		}
		if threshold < 0 {
			return Err(IllegalArgumentException::new("Threshold must not be negative"));
		}
		/* 
	        This implementation only computes the distance if it's less than or equal to the
	        threshold value, returning -1 if it's greater.  The advantage is performance: unbounded
	        distance is O(nm), but a bound of k allows us to reduce it to O(km) time by only
	        computing a diagonal stripe of width 2k + 1 of the cost table.
	        It is also possible to use this to compute the unbounded Levenshtein distance by starting
	        the threshold at 1 and doubling each time until the distance is found; this is O(dm), where
	        d is the distance.

	        One subtlety comes from needing to ignore entries on the border of our stripe
	        for example,
	        p[] = |#|#|#|*
	        d[] =  *|#|#|#|
	        We must ignore the entry to the left of the leftmost member
	        We must ignore the entry above the rightmost member

	        Another subtlety comes from our stripe running off the matrix if the strings aren't
	        of the same size.  Since string s is always swapped to be the shorter of the two,
	        the stripe will always run off to the upper right instead of the lower left of the matrix.

	        As a concrete example, suppose s is of length 5, t is of length 7, and our threshold is 1.
	        In this case we're going to walk a stripe of length 3.  The matrix would look like so:

	           1 2 3 4 5
	        1 |#|#| | | |
	        2 |#|#|#| | |
	        3 | |#|#|#| |
	        4 | | |#|#|#|
	        5 | | | |#|#|
	        6 | | | | |#|
	        7 | | | | | |

	        Note how the stripe leads off the table as there is no possible way to turn a string of length 5
	        into one of length 7 in edit distance of 1.

	        Additionally, this implementation decreases memory usage by using two
	        single-dimensional arrays and swapping them back and forth instead of allocating
	        an entire n by m matrix.  This requires a few minor changes, such as immediately returning
	        when it's detected that the stripe has run off the matrix and initially filling the arrays with
	        large values so that entries we don't compute are ignored.

	        See Algorithms on Strings, Trees and Sequences by Dan Gusfield for some discussion.
	         */ 
		// length of s
		let mut n: i32 = s.length();
		// length of t
		let mut m: i32 = t.length();
		// if one string is empty, the edit distance is necessarily the length of the other
		if n == 0 {
			return if m <= threshold { m } else { -1 };
		}
		if m == 0 {
			return if n <= threshold { n } else { -1 };
		}
		if Math::abs(n - m) > threshold {
			// no need to calculate the distance if the length difference is greater than the threshold
			return -1;
		}
		if n > m {
			// swap the two strings to consume less memory
			/* final */ let tmp: CharSequence = s;
			s = t;
			t = tmp;
			n = m;
			m = t.length();
		}
		// 'previous' cost array, horizontally
		let mut p: [i32; n + 1] = [0; n + 1];
		// cost array, horizontally
		let mut d: [i32; n + 1] = [0; n + 1];
		// placeholder to assist in swapping p and d
		let mut tmp: [i32; _];
		// fill in starting table values
		/* final */ let boundary: i32 = Math::min(n, threshold) + 1;
		for i in 0..boundary {
			p[i] = i;
		}
		// these fills ensure that the value above the rightmost entry of our
		// stripe will be ignored in following loop iterations
		Arrays::fill(p, boundary, p.length, Integer::MAX_VALUE);
		Arrays::fill(d, Integer::MAX_VALUE);
		// iterates through t
		{
			let mut j: i32 = 1;
			while j <= m {
				// jth character of t
				/* final */ let j_of_t: char = t.charAt(j - 1);
				d[0] = j;
				// compute stripe indices, constrain to array size
				/* final */ let min: i32 = Math::max(1, j - threshold);
				/* final */ let max: i32 = if j > Integer::MAX_VALUE - threshold { n } else { Math::min(n, j + threshold) };
				// the stripe may lead off of the table if s and t are of different sizes
				if min > max {
					return -1;
				}
				// ignore entry left of leftmost
				if min > 1 {
					d[min - 1] = Integer::MAX_VALUE;
				}
				// iterates through [min, max] in s
				{
					let mut i: i32 = min;
					while i <= max {
						if s.charAt(i - 1) == j_of_t {
							// diagonally left and up
							d[i] = p[i - 1];
						} else {
							// 1 + minimum of cell to the left, to the top, diagonally left and up
							d[i] = 1 + Math::min(&Math::min(d[i - 1], p[i]), p[i - 1]);
						}
						i += 1;
					}
				}
				// copy current distance counts to 'previous row' distance counts
				tmp = p;
				p = d;
				d = tmp;
				j += 1;
			}
		}
		// distance
		if p[n] <= threshold {
			return p[n];
		}
		return -1;
	}

	/// Finds the first index within a CharSequence, handling {@code null}. This method uses {@link String#indexOf(String, int)} if possible.
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}.
	/// </p>
	/// <pre>
	/// StringUtils.indexOf(null, *)          = -1
	/// StringUtils.indexOf(*, null)          = -1
	/// StringUtils.indexOf("", "")           = 0
	/// StringUtils.indexOf("", *)            = -1 (except when * = "")
	/// StringUtils.indexOf("aabaabaa", "a")  = 0
	/// StringUtils.indexOf("aabaabaa", "b")  = 2
	/// StringUtils.indexOf("aabaabaa", "ab") = 1
	/// StringUtils.indexOf("aabaabaa", "")   = 0
	/// </pre>
	/// @param seq       the CharSequence to check, may be null.
	/// @param searchSeq the CharSequence to find, may be null.
	/// @return the first index of the search CharSequence, -1 if no match or {@code null} string input.
	/// @since 2.0
	/// @since 3.0 Changed signature from indexOf(String, String) to indexOf(CharSequence, CharSequence)
	/// @deprecated Use {@link Strings#indexOf(CharSequence, CharSequence) Strings.CS.indexOf(CharSequence, CharSequence)}.
	pub fn index_of(seq: &java::lang::CharSequence, search_seq: &java::lang::CharSequence) -> i32 {
		return crate::org::apache::commons::lang3::strings::CS.index_of(seq, search_seq);
	}

	/// Finds the first index within a CharSequence, handling {@code null}. This method uses {@link String#indexOf(String, int)} if possible.
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}. A negative start position is treated as zero. An empty ("") search CharSequence always matches. A
	/// start position greater than the string length only matches an empty search CharSequence.
	/// </p>
	/// <pre>
	/// StringUtils.indexOf(null, *, *)          = -1
	/// StringUtils.indexOf(*, null, *)          = -1
	/// StringUtils.indexOf("", "", 0)           = 0
	/// StringUtils.indexOf("", *, 0)            = -1 (except when * = "")
	/// StringUtils.indexOf("aabaabaa", "a", 0)  = 0
	/// StringUtils.indexOf("aabaabaa", "b", 0)  = 2
	/// StringUtils.indexOf("aabaabaa", "ab", 0) = 1
	/// StringUtils.indexOf("aabaabaa", "b", 3)  = 5
	/// StringUtils.indexOf("aabaabaa", "b", 9)  = -1
	/// StringUtils.indexOf("aabaabaa", "b", -1) = 2
	/// StringUtils.indexOf("aabaabaa", "", 2)   = 2
	/// StringUtils.indexOf("abc", "", 9)        = 3
	/// </pre>
	/// @param seq       the CharSequence to check, may be null.
	/// @param searchSeq the CharSequence to find, may be null.
	/// @param startPos  the start position, negative treated as zero.
	/// @return the first index of the search CharSequence (always &ge; startPos), -1 if no match or {@code null} string input.
	/// @since 2.0
	/// @since 3.0 Changed signature from indexOf(String, String, int) to indexOf(CharSequence, CharSequence, int)
	/// @deprecated Use {@link Strings#indexOf(CharSequence, CharSequence, int) Strings.CS.indexOf(CharSequence, CharSequence, int)}.
	pub fn index_of(seq: &java::lang::CharSequence, search_seq: &java::lang::CharSequence, start_pos: i32) -> i32 {
		return crate::org::apache::commons::lang3::strings::CS.index_of(seq, search_seq, start_pos);
	}

	/// Returns the index within {@code seq} of the first occurrence of the specified character. If a character with value {@code searchChar} occurs in the
	/// character sequence represented by {@code seq} {@link CharSequence} object, then the index (in Unicode code units) of the first such occurrence is
	/// returned. For values of {@code searchChar} in the range from 0 to 0xFFFF (inclusive), this is the smallest value <em>k</em> such that:
	/// <pre>
	/// this.charAt(<em>k</em>) == searchChar
	/// </pre>
	/// <p>
	/// is true. For other values of {@code searchChar}, it is the smallest value <em>k</em> such that:
	/// </p>
	/// <pre>
	/// this.codePointAt(<em>k</em>) == searchChar
	/// </pre>
	/// <p>
	/// is true. In either case, if no such character occurs in {@code seq}, then {@code INDEX_NOT_FOUND (-1)} is returned.
	/// </p>
	/// <p>
	/// Furthermore, a {@code null} or empty ("") CharSequence will return {@code INDEX_NOT_FOUND (-1)}.
	/// </p>
	/// <pre>
	/// StringUtils.indexOf(null, *)         = -1
	/// StringUtils.indexOf("", *)           = -1
	/// StringUtils.indexOf("aabaabaa", 'a') = 0
	/// StringUtils.indexOf("aabaabaa", 'b') = 2
	/// StringUtils.indexOf("aaaaaaaa", 'Z') = -1
	/// </pre>
	/// @param seq        the CharSequence to check, may be null.
	/// @param searchChar the character to find.
	/// @return the first index of the search character, -1 if no match or {@code null} string input.
	/// @since 2.0
	/// @since 3.0 Changed signature from indexOf(String, int) to indexOf(CharSequence, int)
	/// @since 3.6 Updated {@link CharSequenceUtils} call to behave more like {@link String}
	pub fn index_of(seq: &java::lang::CharSequence, search_char: i32) -> i32 {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(seq) {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		return CharSequenceUtils::index_of(seq, search_char, 0);
	}

	/// Returns the index within {@code seq} of the first occurrence of the specified character, starting the search at the specified index.
	/// <p>
	/// If a character with value {@code searchChar} occurs in the character sequence represented by the {@code seq} {@link CharSequence} object at an index no
	/// smaller than {@code startPos}, then the index of the first such occurrence is returned. For values of {@code searchChar} in the range from 0 to 0xFFFF
	/// (inclusive), this is the smallest value <em>k</em> such that:
	/// </p>
	/// <pre>
	/// (this.charAt(<em>k</em>) == searchChar) &amp;&amp; (<em>k</em> &gt;= startPos)
	/// </pre>
	/// <p>
	/// is true. For other values of {@code searchChar}, it is the smallest value <em>k</em> such that:
	/// </p>
	/// <pre>
	/// (this.codePointAt(<em>k</em>) == searchChar) &amp;&amp; (<em>k</em> &gt;= startPos)
	/// </pre>
	/// <p>
	/// is true. In either case, if no such character occurs in {@code seq} at or after position {@code startPos}, then {@code -1} is returned.
	/// </p>
	/// <p>
	/// There is no restriction on the value of {@code startPos}. If it is negative, it has the same effect as if it were zero: this entire string may be
	/// searched. If it is greater than the length of this string, it has the same effect as if it were equal to the length of this string:
	/// {@code (INDEX_NOT_FOUND) -1} is returned. Furthermore, a {@code null} or empty ("") CharSequence will return {@code (INDEX_NOT_FOUND) -1}.
	/// </p>
	/// <p>
	/// All indices are specified in {@code char} values (Unicode code units).
	/// <pre>
	/// StringUtils.indexOf(null, *, *)          = -1
	/// StringUtils.indexOf("", *, *)            = -1
	/// StringUtils.indexOf("aabaabaa", 'b', 0)  = 2
	/// StringUtils.indexOf("aabaabaa", 'b', 3)  = 5
	/// StringUtils.indexOf("aabaabaa", 'b', 9)  = -1
	/// StringUtils.indexOf("aabaabaa", 'b', -1) = 2
	/// </pre>
	/// @param seq        the CharSequence to check, may be null.
	/// @param searchChar the character to find.
	/// @param startPos   the start position, negative treated as zero.
	/// @return the first index of the search character (always &ge; startPos), -1 if no match or {@code null} string input.
	/// @since 2.0
	/// @since 3.0 Changed signature from indexOf(String, int, int) to indexOf(CharSequence, int, int)
	/// @since 3.6 Updated {@link CharSequenceUtils} call to behave more like {@link String}
	pub fn index_of(seq: &java::lang::CharSequence, search_char: i32, start_pos: i32) -> i32 {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(seq) {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		return CharSequenceUtils::index_of(seq, search_char, start_pos);
	}

	/// Search a CharSequence to find the first index of any character in the given set of characters.
	/// <p>
	/// A {@code null} String will return {@code -1}. A {@code null} or zero length search array will return {@code -1}.
	/// </p>
	/// <pre>
	/// StringUtils.indexOfAny(null, *)                  = -1
	/// StringUtils.indexOfAny("", *)                    = -1
	/// StringUtils.indexOfAny(*, null)                  = -1
	/// StringUtils.indexOfAny(*, [])                    = -1
	/// StringUtils.indexOfAny("zzabyycdxx", ['z', 'a']) = 0
	/// StringUtils.indexOfAny("zzabyycdxx", ['b', 'y']) = 3
	/// StringUtils.indexOfAny("aba", ['z'])             = -1
	/// </pre>
	/// @param cs          the CharSequence to check, may be null.
	/// @param searchChars the chars to search for, may be null.
	/// @return the index of any of the chars, -1 if no match or null input.
	/// @since 2.0
	/// @since 3.0 Changed signature from indexOfAny(String, char[]) to indexOfAny(CharSequence, char...)
	pub fn index_of_any(cs: &java::lang::CharSequence, search_chars: &[u16]) -> i32 {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::index_of_any(cs, 0, search_chars);
	}

	/// Find the first index of any of a set of potential substrings.
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}. A {@code null} or zero length search array will return {@code -1}. A {@code null} search array entry
	/// will be ignored, but a search array containing "" will return {@code 0} if {@code str} is not null. This method uses {@link String#indexOf(String)} if
	/// possible.
	/// </p>
	/// <pre>
	/// StringUtils.indexOfAny(null, *)                      = -1
	/// StringUtils.indexOfAny(*, null)                      = -1
	/// StringUtils.indexOfAny(*, [])                        = -1
	/// StringUtils.indexOfAny("zzabyycdxx", ["ab", "cd"])   = 2
	/// StringUtils.indexOfAny("zzabyycdxx", ["cd", "ab"])   = 2
	/// StringUtils.indexOfAny("zzabyycdxx", ["mn", "op"])   = -1
	/// StringUtils.indexOfAny("zzabyycdxx", ["zab", "aby"]) = 1
	/// StringUtils.indexOfAny("zzabyycdxx", [""])           = 0
	/// StringUtils.indexOfAny("", [""])                     = 0
	/// StringUtils.indexOfAny("", ["a"])                    = -1
	/// </pre>
	/// @param str        the CharSequence to check, may be null.
	/// @param searchStrs the CharSequences to search for, may be null.
	/// @return the first index of any of the searchStrs in str, -1 if no match.
	/// @since 3.0 Changed signature from indexOfAny(String, String[]) to indexOfAny(CharSequence, CharSequence...)
	pub fn index_of_any(str: &java::lang::CharSequence, search_strs: &[java::lang::CharSequence]) -> i32 {
		if str == null || search_strs == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		// String's can't have a MAX_VALUEth index.
		let mut ret: i32 = Integer::MAX_VALUE;
		let mut tmp: i32;
		for /* final */ search in search_strs {
			if search == null {
				continue;
			}
			tmp = CharSequenceUtils::index_of(str, search, 0);
			if tmp == crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
				continue;
			}
			if tmp < ret {
				ret = tmp;
			}
		}
		return if ret == Integer::MAX_VALUE { crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND } else { ret };
	}

	/// Search a CharSequence to find the first index of any character in the given set of characters.
	/// <p>
	/// A {@code null} String will return {@code -1}. A {@code null} or zero length search array will return {@code -1}.
	/// </p>
	/// <p>
	/// The following is the same as {@code indexOfAny(cs, 0, searchChars)}.
	/// </p>
	/// <pre>
	/// StringUtils.indexOfAny(null, 0, *)                  = -1
	/// StringUtils.indexOfAny("", 0, *)                    = -1
	/// StringUtils.indexOfAny(*, 0, null)                  = -1
	/// StringUtils.indexOfAny(*, 0, [])                    = -1
	/// StringUtils.indexOfAny("zzabyycdxx", 0, ['z', 'a']) = 0
	/// StringUtils.indexOfAny("zzabyycdxx", 0, ['b', 'y']) = 3
	/// StringUtils.indexOfAny("aba", 0, ['z'])             = -1
	/// </pre>
	/// @param cs          the CharSequence to check, may be null.
	/// @param csStart Start searching the input {@code cs} at this index.
	/// @param searchChars the chars to search for, may be null.
	/// @return the index of any of the chars, -1 if no match or null input.
	/// @since 2.0
	/// @since 3.0 Changed signature from indexOfAny(String, char[]) to indexOfAny(CharSequence, char...)
	pub fn index_of_any(cs: &java::lang::CharSequence, cs_start: i32, search_chars: &[u16]) -> i32 {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(cs) || ArrayUtils::is_empty(search_chars) {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		/* final */ let cs_len: i32 = cs.length();
		/* final */ let cs_last: i32 = cs_len - 1;
		/* final */ let search_len: i32 = search_chars.length;
		/* final */ let search_last: i32 = search_len - 1;
		for i in cs_start..cs_len {
			/* final */ let ch: char = cs.charAt(i);
			for j in 0..search_len {
				if search_chars[j] == ch {
					// ch is a supplementary character
					if i >= cs_last || j >= search_last || !Character::isHighSurrogate(ch) || search_chars[j + 1] == cs.charAt(i + 1) {
						return i;
					}
				}
			}
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
	}

	/// Search a CharSequence to find the first index of any character in the given set of characters.
	/// <p>
	/// A {@code null} String will return {@code -1}. A {@code null} search string will return {@code -1}.
	/// </p>
	/// <pre>
	/// StringUtils.indexOfAny(null, *)            = -1
	/// StringUtils.indexOfAny("", *)              = -1
	/// StringUtils.indexOfAny(*, null)            = -1
	/// StringUtils.indexOfAny(*, "")              = -1
	/// StringUtils.indexOfAny("zzabyycdxx", "za") = 0
	/// StringUtils.indexOfAny("zzabyycdxx", "by") = 3
	/// StringUtils.indexOfAny("aba", "z")         = -1
	/// </pre>
	/// @param cs          the CharSequence to check, may be null.
	/// @param searchChars the chars to search for, may be null.
	/// @return the index of any of the chars, -1 if no match or null input.
	/// @since 2.0
	/// @since 3.0 Changed signature from indexOfAny(String, String) to indexOfAny(CharSequence, String)
	pub fn index_of_any(cs: &java::lang::CharSequence, search_chars: &java::lang::String) -> i32 {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(cs) || crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(search_chars) {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::index_of_any(cs, &search_chars.toCharArray());
	}

	/// Searches a CharSequence to find the first index of any character not in the given set of characters, i.e., find index i of first char in cs such that
	/// (cs.codePointAt(i) ∉ { x ∈ codepoints(searchChars) })
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}. A {@code null} or zero length search array will return {@code -1}.
	/// </p>
	/// <pre>
	/// StringUtils.indexOfAnyBut(null, *)                              = -1
	/// StringUtils.indexOfAnyBut("", *)                                = -1
	/// StringUtils.indexOfAnyBut(*, null)                              = -1
	/// StringUtils.indexOfAnyBut(*, [])                                = -1
	/// StringUtils.indexOfAnyBut("zzabyycdxx", new char[] {'z', 'a'} ) = 3
	/// StringUtils.indexOfAnyBut("aba", new char[] {'z'} )             = 0
	/// StringUtils.indexOfAnyBut("aba", new char[] {'a', 'b'} )        = -1
	/// </pre>
	/// @param cs          the CharSequence to check, may be null.
	/// @param searchChars the chars to search for, may be null.
	/// @return the index of any of the chars, -1 if no match or null input.
	/// @since 2.0
	/// @since 3.0 Changed signature from indexOfAnyBut(String, char[]) to indexOfAnyBut(CharSequence, char...)
	pub fn index_of_any_but(cs: &java::lang::CharSequence, search_chars: &[u16]) -> i32 {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(cs) || ArrayUtils::is_empty(search_chars) {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::index_of_any_but(cs, &CharBuffer::wrap(search_chars));
	}

	/// Search a CharSequence to find the first index of any character not in the given set of characters, i.e., find index i of first char in seq such that
	/// (seq.codePointAt(i) ∉ { x ∈ codepoints(searchChars) })
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}. A {@code null} or empty search string will return {@code -1}.
	/// </p>
	/// <pre>
	/// StringUtils.indexOfAnyBut(null, *)            = -1
	/// StringUtils.indexOfAnyBut("", *)              = -1
	/// StringUtils.indexOfAnyBut(*, null)            = -1
	/// StringUtils.indexOfAnyBut(*, "")              = -1
	/// StringUtils.indexOfAnyBut("zzabyycdxx", "za") = 3
	/// StringUtils.indexOfAnyBut("zzabyycdxx", "")   = -1
	/// StringUtils.indexOfAnyBut("aba", "ab")        = -1
	/// </pre>
	/// @param seq         the CharSequence to check, may be null.
	/// @param searchChars the chars to search for, may be null.
	/// @return the index of any of the chars, -1 if no match or null input.
	/// @since 2.0
	/// @since 3.0 Changed signature from indexOfAnyBut(String, String) to indexOfAnyBut(CharSequence, CharSequence)
	pub fn index_of_any_but(seq: &java::lang::CharSequence, search_chars: &java::lang::CharSequence) -> i32 {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(seq) || crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(search_chars) {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		/* final */ let search_set_code_points: Set = search_chars.codePoints().boxed().collect(&Collectors::toSet());
		// advance character index from one interpreted codepoint to the next
		{
			let mut cur_seq_char_idx: i32 = 0;
			while cur_seq_char_idx < seq.length() {
				/* final */ let cur_seq_code_point: i32 = Character::codePointAt(seq, cur_seq_char_idx);
				if !search_set_code_points.contains(cur_seq_code_point) {
					return cur_seq_char_idx;
				}
				// skip indices to paired low-surrogates
				cur_seq_char_idx += Character::charCount(cur_seq_code_point);
			}
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
	}

	/// Compares all CharSequences in an array and returns the index at which the CharSequences begin to differ.
	/// <p>
	/// For example, {@code indexOfDifference(new String[] {"i am a machine", "i am a robot"}) -> 7}
	/// </p>
	/// <pre>
	/// StringUtils.indexOfDifference(null)                             = -1
	/// StringUtils.indexOfDifference(new String[] {})                  = -1
	/// StringUtils.indexOfDifference(new String[] {"abc"})             = -1
	/// StringUtils.indexOfDifference(new String[] {null, null})        = -1
	/// StringUtils.indexOfDifference(new String[] {"", ""})            = -1
	/// StringUtils.indexOfDifference(new String[] {"", null})          = 0
	/// StringUtils.indexOfDifference(new String[] {"abc", null, null}) = 0
	/// StringUtils.indexOfDifference(new String[] {null, null, "abc"}) = 0
	/// StringUtils.indexOfDifference(new String[] {"", "abc"})         = 0
	/// StringUtils.indexOfDifference(new String[] {"abc", ""})         = 0
	/// StringUtils.indexOfDifference(new String[] {"abc", "abc"})      = -1
	/// StringUtils.indexOfDifference(new String[] {"abc", "a"})        = 1
	/// StringUtils.indexOfDifference(new String[] {"ab", "abxyz"})     = 2
	/// StringUtils.indexOfDifference(new String[] {"abcde", "abxyz"})  = 2
	/// StringUtils.indexOfDifference(new String[] {"abcde", "xyz"})    = 0
	/// StringUtils.indexOfDifference(new String[] {"xyz", "abcde"})    = 0
	/// StringUtils.indexOfDifference(new String[] {"i am a machine", "i am a robot"}) = 7
	/// </pre>
	/// @param css array of CharSequences, entries may be null.
	/// @return the index where the strings begin to differ; -1 if they are all equal.
	/// @since 2.4
	/// @since 3.0 Changed signature from indexOfDifference(String...) to indexOfDifference(CharSequence...)
	pub fn index_of_difference(css: &[java::lang::CharSequence]) -> i32 {
		if ArrayUtils::get_length(css) <= 1 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		let mut any_string_null: bool = false;
		let mut all_strings_null: bool = true;
		/* final */ let array_len: i32 = css.length;
		let mut shortest_str_len: i32 = Integer::MAX_VALUE;
		let mut longest_str_len: i32 = 0;
		// the bottom loop.
		for /* final */ cs in css {
			if cs == null {
				any_string_null = true;
				shortest_str_len = 0;
			} else {
				all_strings_null = false;
				shortest_str_len = Math::min(&cs.length(), shortest_str_len);
				longest_str_len = Math::max(&cs.length(), longest_str_len);
			}
		}
		// handle lists containing all nulls or all empty strings
		if all_strings_null || longest_str_len == 0 && !any_string_null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		// handle lists containing some nulls or some empty strings
		if shortest_str_len == 0 {
			return 0;
		}
		// find the position with the first difference across all strings
		let mut first_diff: i32 = -1;
		for stringPos in 0..shortest_str_len {
			/* final */ let comparison_char: char = css[0].charAt(string_pos);
			for arrayPos in 1..array_len {
				if css[array_pos].charAt(string_pos) != comparison_char {
					first_diff = string_pos;
					break;
				}
			}
			if first_diff != -1 {
				break;
			}
		}
		if first_diff == -1 && shortest_str_len != longest_str_len {
			// vary, so return the length of the shortest string.
			return shortest_str_len;
		}
		return first_diff;
	}

	/// Compares two CharSequences, and returns the index at which the CharSequences begin to differ.
	/// <p>
	/// For example, {@code indexOfDifference("i am a machine", "i am a robot") -> 7}
	/// </p>
	/// <pre>
	/// StringUtils.indexOfDifference(null, null)       = -1
	/// StringUtils.indexOfDifference("", "")           = -1
	/// StringUtils.indexOfDifference("", "abc")        = 0
	/// StringUtils.indexOfDifference("abc", "")        = 0
	/// StringUtils.indexOfDifference("abc", "abc")     = -1
	/// StringUtils.indexOfDifference("ab", "abxyz")    = 2
	/// StringUtils.indexOfDifference("abcde", "abxyz") = 2
	/// StringUtils.indexOfDifference("abcde", "xyz")   = 0
	/// </pre>
	/// @param cs1 the first CharSequence, may be null.
	/// @param cs2 the second CharSequence, may be null.
	/// @return the index where cs1 and cs2 begin to differ; -1 if they are equal.
	/// @since 2.0
	/// @since 3.0 Changed signature from indexOfDifference(String, String) to indexOfDifference(CharSequence, CharSequence)
	pub fn index_of_difference(cs1: &java::lang::CharSequence, cs2: &java::lang::CharSequence) -> i32 {
		if cs1 == cs2 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		if cs1 == null || cs2 == null {
			return 0;
		}
		let mut i: i32;
		{
			i = 0;
			while i < cs1.length() && i < cs2.length() {
				if cs1.charAt(i) != cs2.charAt(i) {
					break;
				}
				i += 1;
			}
		}
		if i < cs2.length() || i < cs1.length() {
			return i;
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
	}

	/// Case in-sensitive find of the first index within a CharSequence.
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}. A negative start position is treated as zero. An empty ("") search CharSequence always matches. A
	/// start position greater than the string length only matches an empty search CharSequence.
	/// </p>
	/// <pre>
	/// StringUtils.indexOfIgnoreCase(null, *)          = -1
	/// StringUtils.indexOfIgnoreCase(*, null)          = -1
	/// StringUtils.indexOfIgnoreCase("", "")           = 0
	/// StringUtils.indexOfIgnoreCase(" ", " ")         = 0
	/// StringUtils.indexOfIgnoreCase("aabaabaa", "a")  = 0
	/// StringUtils.indexOfIgnoreCase("aabaabaa", "b")  = 2
	/// StringUtils.indexOfIgnoreCase("aabaabaa", "ab") = 1
	/// </pre>
	/// @param str       the CharSequence to check, may be null.
	/// @param searchStr the CharSequence to find, may be null.
	/// @return the first index of the search CharSequence, -1 if no match or {@code null} string input.
	/// @since 2.5
	/// @since 3.0 Changed signature from indexOfIgnoreCase(String, String) to indexOfIgnoreCase(CharSequence, CharSequence)
	/// @deprecated Use {@link Strings#indexOf(CharSequence, CharSequence) Strings.CI.indexOf(CharSequence, CharSequence)}.
	pub fn index_of_ignore_case(str: &java::lang::CharSequence, search_str: &java::lang::CharSequence) -> i32 {
		return crate::org::apache::commons::lang3::strings::CI.index_of(str, search_str);
	}

	/// Case in-sensitive find of the first index within a CharSequence from the specified position.
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}. A negative start position is treated as zero. An empty ("") search CharSequence always matches. A
	/// start position greater than the string length only matches an empty search CharSequence.
	/// </p>
	/// <pre>
	/// StringUtils.indexOfIgnoreCase(null, *, *)          = -1
	/// StringUtils.indexOfIgnoreCase(*, null, *)          = -1
	/// StringUtils.indexOfIgnoreCase("", "", 0)           = 0
	/// StringUtils.indexOfIgnoreCase("aabaabaa", "A", 0)  = 0
	/// StringUtils.indexOfIgnoreCase("aabaabaa", "B", 0)  = 2
	/// StringUtils.indexOfIgnoreCase("aabaabaa", "AB", 0) = 1
	/// StringUtils.indexOfIgnoreCase("aabaabaa", "B", 3)  = 5
	/// StringUtils.indexOfIgnoreCase("aabaabaa", "B", 9)  = -1
	/// StringUtils.indexOfIgnoreCase("aabaabaa", "B", -1) = 2
	/// StringUtils.indexOfIgnoreCase("aabaabaa", "", 2)   = 2
	/// StringUtils.indexOfIgnoreCase("abc", "", 9)        = -1
	/// </pre>
	/// @param str       the CharSequence to check, may be null.
	/// @param searchStr the CharSequence to find, may be null.
	/// @param startPos  the start position, negative treated as zero.
	/// @return the first index of the search CharSequence (always &ge; startPos), -1 if no match or {@code null} string input.
	/// @since 2.5
	/// @since 3.0 Changed signature from indexOfIgnoreCase(String, String, int) to indexOfIgnoreCase(CharSequence, CharSequence, int)
	/// @deprecated Use {@link Strings#indexOf(CharSequence, CharSequence, int) Strings.CI.indexOf(CharSequence, CharSequence, int)}.
	pub fn index_of_ignore_case(str: &java::lang::CharSequence, search_str: &java::lang::CharSequence, start_pos: i32) -> i32 {
		return crate::org::apache::commons::lang3::strings::CI.index_of(str, search_str, start_pos);
	}

	/// Tests if all of the CharSequences are empty (""), null or whitespace only.
	/// <p>
	/// Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <pre>
	/// StringUtils.isAllBlank(null)             = true
	/// StringUtils.isAllBlank(null, "foo")      = false
	/// StringUtils.isAllBlank(null, null)       = true
	/// StringUtils.isAllBlank("", "bar")        = false
	/// StringUtils.isAllBlank("bob", "")        = false
	/// StringUtils.isAllBlank("  bob  ", null)  = false
	/// StringUtils.isAllBlank(" ", "bar")       = false
	/// StringUtils.isAllBlank("foo", "bar")     = false
	/// StringUtils.isAllBlank(new String[] {})  = true
	/// </pre>
	/// @param css the CharSequences to check, may be null or empty.
	/// @return {@code true} if all of the CharSequences are empty or null or whitespace only.
	/// @since 3.6
	pub fn is_all_blank(css: &[java::lang::CharSequence]) -> bool {
		if ArrayUtils::is_empty(css) {
			return true;
		}
		for /* final */ cs in css {
			if crate::org::apache::commons::lang3::string_utils::StringUtils::is_not_blank(cs) {
				return false;
			}
		}
		return true;
	}

	/// Tests if all of the CharSequences are empty ("") or null.
	/// <pre>
	/// StringUtils.isAllEmpty(null)             = true
	/// StringUtils.isAllEmpty(null, "")         = true
	/// StringUtils.isAllEmpty(new String[] {})  = true
	/// StringUtils.isAllEmpty(null, "foo")      = false
	/// StringUtils.isAllEmpty("", "bar")        = false
	/// StringUtils.isAllEmpty("bob", "")        = false
	/// StringUtils.isAllEmpty("  bob  ", null)  = false
	/// StringUtils.isAllEmpty(" ", "bar")       = false
	/// StringUtils.isAllEmpty("foo", "bar")     = false
	/// </pre>
	/// @param css the CharSequences to check, may be null or empty.
	/// @return {@code true} if all of the CharSequences are empty or null.
	/// @since 3.6
	pub fn is_all_empty(css: &[java::lang::CharSequence]) -> bool {
		if ArrayUtils::is_empty(css) {
			return true;
		}
		for /* final */ cs in css {
			if crate::org::apache::commons::lang3::string_utils::StringUtils::is_not_empty(cs) {
				return false;
			}
		}
		return true;
	}

	/// Tests if the CharSequence contains only lowercase characters.
	/// <p>
	/// {@code null} will return {@code false}. An empty CharSequence (length()=0) will return {@code false}.
	/// </p>
	/// <pre>
	/// StringUtils.isAllLowerCase(null)   = false
	/// StringUtils.isAllLowerCase("")     = false
	/// StringUtils.isAllLowerCase("  ")   = false
	/// StringUtils.isAllLowerCase("abc")  = true
	/// StringUtils.isAllLowerCase("abC")  = false
	/// StringUtils.isAllLowerCase("ab c") = false
	/// StringUtils.isAllLowerCase("ab1c") = false
	/// StringUtils.isAllLowerCase("ab/c") = false
	/// </pre>
	/// @param cs the CharSequence to check, may be null.
	/// @return {@code true} if only contains lowercase characters, and is non-null.
	/// @since 2.5
	/// @since 3.0 Changed signature from isAllLowerCase(String) to isAllLowerCase(CharSequence)
	pub fn is_all_lower_case(cs: &java::lang::CharSequence) -> bool {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(cs) {
			return false;
		}
		/* final */ let sz: i32 = cs.length();
		for i in 0..sz {
			if !Character::isLowerCase(&cs.charAt(i)) {
				return false;
			}
		}
		return true;
	}

	/// Tests if the CharSequence contains only uppercase characters.
	/// <p>{@code null} will return {@code false}.
	/// An empty String (length()=0) will return {@code false}.</p>
	/// <pre>
	/// StringUtils.isAllUpperCase(null)   = false
	/// StringUtils.isAllUpperCase("")     = false
	/// StringUtils.isAllUpperCase("  ")   = false
	/// StringUtils.isAllUpperCase("ABC")  = true
	/// StringUtils.isAllUpperCase("aBC")  = false
	/// StringUtils.isAllUpperCase("A C")  = false
	/// StringUtils.isAllUpperCase("A1C")  = false
	/// StringUtils.isAllUpperCase("A/C")  = false
	/// </pre>
	/// @param cs the CharSequence to check, may be null.
	/// @return {@code true} if only contains uppercase characters, and is non-null.
	/// @since 2.5
	/// @since 3.0 Changed signature from isAllUpperCase(String) to isAllUpperCase(CharSequence)
	pub fn is_all_upper_case(cs: &java::lang::CharSequence) -> bool {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(cs) {
			return false;
		}
		/* final */ let sz: i32 = cs.length();
		for i in 0..sz {
			if !Character::isUpperCase(&cs.charAt(i)) {
				return false;
			}
		}
		return true;
	}

	/// Tests if the CharSequence contains only Unicode letters.
	/// <p>
	/// {@code null} will return {@code false}. An empty CharSequence (length()=0) will return {@code false}.
	/// </p>
	/// <pre>
	/// StringUtils.isAlpha(null)   = false
	/// StringUtils.isAlpha("")     = false
	/// StringUtils.isAlpha("  ")   = false
	/// StringUtils.isAlpha("abc")  = true
	/// StringUtils.isAlpha("ab2c") = false
	/// StringUtils.isAlpha("ab-c") = false
	/// </pre>
	/// @param cs the CharSequence to check, may be null.
	/// @return {@code true} if only contains letters, and is non-null.
	/// @since 3.0 Changed signature from isAlpha(String) to isAlpha(CharSequence)
	/// @since 3.0 Changed "" to return false and not true
	pub fn is_alpha(cs: &java::lang::CharSequence) -> bool {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(cs) {
			return false;
		}
		/* final */ let sz: i32 = cs.length();
		for i in 0..sz {
			if !Character::isLetter(&cs.charAt(i)) {
				return false;
			}
		}
		return true;
	}

	/// Tests if the CharSequence contains only Unicode letters or digits.
	/// <p>
	/// {@code null} will return {@code false}. An empty CharSequence (length()=0) will return {@code false}.
	/// </p>
	/// <pre>
	/// StringUtils.isAlphanumeric(null)   = false
	/// StringUtils.isAlphanumeric("")     = false
	/// StringUtils.isAlphanumeric("  ")   = false
	/// StringUtils.isAlphanumeric("abc")  = true
	/// StringUtils.isAlphanumeric("ab c") = false
	/// StringUtils.isAlphanumeric("ab2c") = true
	/// StringUtils.isAlphanumeric("ab-c") = false
	/// </pre>
	/// @param cs the CharSequence to check, may be null.
	/// @return {@code true} if only contains letters or digits, and is non-null.
	/// @since 3.0 Changed signature from isAlphanumeric(String) to isAlphanumeric(CharSequence)
	/// @since 3.0 Changed "" to return false and not true
	pub fn is_alphanumeric(cs: &java::lang::CharSequence) -> bool {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(cs) {
			return false;
		}
		/* final */ let sz: i32 = cs.length();
		for i in 0..sz {
			if !Character::isLetterOrDigit(&cs.charAt(i)) {
				return false;
			}
		}
		return true;
	}

	/// Tests if the CharSequence contains only Unicode letters, digits or space ({@code ' '}).
	/// <p>
	/// {@code null} will return {@code false}. An empty CharSequence (length()=0) will return {@code true}.
	/// </p>
	/// <pre>
	/// StringUtils.isAlphanumericSpace(null)   = false
	/// StringUtils.isAlphanumericSpace("")     = true
	/// StringUtils.isAlphanumericSpace("  ")   = true
	/// StringUtils.isAlphanumericSpace("abc")  = true
	/// StringUtils.isAlphanumericSpace("ab c") = true
	/// StringUtils.isAlphanumericSpace("ab2c") = true
	/// StringUtils.isAlphanumericSpace("ab-c") = false
	/// </pre>
	/// @param cs the CharSequence to check, may be null.
	/// @return {@code true} if only contains letters, digits or space, and is non-null.
	/// @since 3.0 Changed signature from isAlphanumericSpace(String) to isAlphanumericSpace(CharSequence)
	pub fn is_alphanumeric_space(cs: &java::lang::CharSequence) -> bool {
		if cs == null {
			return false;
		}
		/* final */ let sz: i32 = cs.length();
		for i in 0..sz {
			/* final */ let now_char: char = cs.charAt(i);
			if now_char != ' ' && !Character::isLetterOrDigit(now_char) {
				return false;
			}
		}
		return true;
	}

	/// Tests if the CharSequence contains only Unicode letters and space (' ').
	/// <p>
	/// {@code null} will return {@code false} An empty CharSequence (length()=0) will return {@code true}.
	/// </p>
	/// <pre>
	/// StringUtils.isAlphaSpace(null)   = false
	/// StringUtils.isAlphaSpace("")     = true
	/// StringUtils.isAlphaSpace("  ")   = true
	/// StringUtils.isAlphaSpace("abc")  = true
	/// StringUtils.isAlphaSpace("ab c") = true
	/// StringUtils.isAlphaSpace("ab2c") = false
	/// StringUtils.isAlphaSpace("ab-c") = false
	/// </pre>
	/// @param cs the CharSequence to check, may be null.
	/// @return {@code true} if only contains letters and space, and is non-null.
	/// @since 3.0 Changed signature from isAlphaSpace(String) to isAlphaSpace(CharSequence)
	pub fn is_alpha_space(cs: &java::lang::CharSequence) -> bool {
		if cs == null {
			return false;
		}
		/* final */ let sz: i32 = cs.length();
		for i in 0..sz {
			/* final */ let now_char: char = cs.charAt(i);
			if now_char != ' ' && !Character::isLetter(now_char) {
				return false;
			}
		}
		return true;
	}

	/// Tests if any of the CharSequences are {@link #isBlank(CharSequence) blank} (whitespaces, empty ({@code ""}) or {@code null}).
	/// <p>
	/// Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <pre>
	/// StringUtils.isAnyBlank((String) null)    = true
	/// StringUtils.isAnyBlank((String[]) null)  = false
	/// StringUtils.isAnyBlank(null, "foo")      = true
	/// StringUtils.isAnyBlank(null, null)       = true
	/// StringUtils.isAnyBlank("", "bar")        = true
	/// StringUtils.isAnyBlank("bob", "")        = true
	/// StringUtils.isAnyBlank("  bob  ", null)  = true
	/// StringUtils.isAnyBlank(" ", "bar")       = true
	/// StringUtils.isAnyBlank(new String[] {})  = false
	/// StringUtils.isAnyBlank(new String[]{""}) = true
	/// StringUtils.isAnyBlank("foo", "bar")     = false
	/// </pre>
	/// @param css the CharSequences to check, may be null or empty.
	/// @return {@code true} if any of the CharSequences are {@link #isBlank(CharSequence) blank} (whitespaces, empty ({@code ""}) or {@code null}).
	/// @see #isBlank(CharSequence)
	/// @since 3.2
	pub fn is_any_blank(css: &[java::lang::CharSequence]) -> bool {
		if ArrayUtils::is_empty(css) {
			return false;
		}
		for /* final */ cs in css {
			if crate::org::apache::commons::lang3::string_utils::StringUtils::is_blank(cs) {
				return true;
			}
		}
		return false;
	}

	/// Tests if any of the CharSequences are empty ("") or null.
	/// <pre>
	/// StringUtils.isAnyEmpty((String) null)    = true
	/// StringUtils.isAnyEmpty((String[]) null)  = false
	/// StringUtils.isAnyEmpty(null, "foo")      = true
	/// StringUtils.isAnyEmpty("", "bar")        = true
	/// StringUtils.isAnyEmpty("bob", "")        = true
	/// StringUtils.isAnyEmpty("  bob  ", null)  = true
	/// StringUtils.isAnyEmpty(" ", "bar")       = false
	/// StringUtils.isAnyEmpty("foo", "bar")     = false
	/// StringUtils.isAnyEmpty(new String[]{})   = false
	/// StringUtils.isAnyEmpty(new String[]{""}) = true
	/// </pre>
	/// @param css  the CharSequences to check, may be null or empty.
	/// @return {@code true} if any of the CharSequences are empty or null.
	/// @since 3.2
	pub fn is_any_empty(css: &[java::lang::CharSequence]) -> bool {
		if ArrayUtils::is_empty(css) {
			return false;
		}
		for /* final */ cs in css {
			if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(cs) {
				return true;
			}
		}
		return false;
	}

	/// Tests if the CharSequence contains only ASCII printable characters.
	/// <p>
	/// {@code null} will return {@code false}. An empty CharSequence (length()=0) will return {@code true}.
	/// </p>
	/// <pre>
	/// StringUtils.isAsciiPrintable(null)     = false
	/// StringUtils.isAsciiPrintable("")       = true
	/// StringUtils.isAsciiPrintable(" ")      = true
	/// StringUtils.isAsciiPrintable("Ceki")   = true
	/// StringUtils.isAsciiPrintable("ab2c")   = true
	/// StringUtils.isAsciiPrintable("!ab-c~") = true
	/// StringUtils.isAsciiPrintable("\u0020") = true
	/// StringUtils.isAsciiPrintable("\u0021") = true
	/// StringUtils.isAsciiPrintable("\u007e") = true
	/// StringUtils.isAsciiPrintable("\u007f") = false
	/// StringUtils.isAsciiPrintable("Ceki G\u00fclc\u00fc") = false
	/// </pre>
	/// @param cs the CharSequence to check, may be null.
	/// @return {@code true} if every character is in the range 32 through 126.
	/// @since 2.1
	/// @since 3.0 Changed signature from isAsciiPrintable(String) to isAsciiPrintable(CharSequence)
	pub fn is_ascii_printable(cs: &java::lang::CharSequence) -> bool {
		if cs == null {
			return false;
		}
		/* final */ let sz: i32 = cs.length();
		for i in 0..sz {
			if !CharUtils::is_ascii_printable(&cs.charAt(i)) {
				return false;
			}
		}
		return true;
	}

	/// Tests if a CharSequence is empty ({@code "")}, null, or contains only whitespace as defined by {@link Character#isWhitespace(char)}.
	/// <pre>
	/// StringUtils.isBlank(null)      = true
	/// StringUtils.isBlank("")        = true
	/// StringUtils.isBlank(" ")       = true
	/// StringUtils.isBlank("bob")     = false
	/// StringUtils.isBlank("  bob  ") = false
	/// </pre>
	/// @param cs the CharSequence to check, may be null.
	/// @return {@code true} if the CharSequence is null, empty or whitespace only.
	/// @since 2.0
	/// @since 3.0 Changed signature from isBlank(String) to isBlank(CharSequence)
	pub fn is_blank(cs: &java::lang::CharSequence) -> bool {
		/* final */ let str_len: i32 = crate::org::apache::commons::lang3::string_utils::StringUtils::length(cs);
		if str_len == 0 {
			return true;
		}
		for i in 0..str_len {
			if !Character::isWhitespace(&cs.charAt(i)) {
				return false;
			}
		}
		return true;
	}

	/// Tests if a CharSequence is empty ("") or null.
	/// <pre>
	/// StringUtils.isEmpty(null)      = true
	/// StringUtils.isEmpty("")        = true
	/// StringUtils.isEmpty(" ")       = false
	/// StringUtils.isEmpty("bob")     = false
	/// StringUtils.isEmpty("  bob  ") = false
	/// </pre>
	/// <p>
	/// NOTE: This method changed in Lang version 2.0. It no longer trims the CharSequence. That functionality is available in isBlank().
	/// </p>
	/// @param cs the CharSequence to check, may be null.
	/// @return {@code true} if the CharSequence is empty or null.
	/// @since 3.0 Changed signature from isEmpty(String) to isEmpty(CharSequence)
	pub fn is_empty(cs: &java::lang::CharSequence) -> bool {
		return cs == null || cs.length() == 0;
	}

	/// Tests if the CharSequence contains mixed casing of both uppercase and lowercase characters.
	/// <p>
	/// {@code null} will return {@code false}. An empty CharSequence ({@code length()=0}) will return {@code false}.
	/// </p>
	/// <pre>
	/// StringUtils.isMixedCase(null)    = false
	/// StringUtils.isMixedCase("")      = false
	/// StringUtils.isMixedCase(" ")     = false
	/// StringUtils.isMixedCase("ABC")   = false
	/// StringUtils.isMixedCase("abc")   = false
	/// StringUtils.isMixedCase("aBc")   = true
	/// StringUtils.isMixedCase("A c")   = true
	/// StringUtils.isMixedCase("A1c")   = true
	/// StringUtils.isMixedCase("a/C")   = true
	/// StringUtils.isMixedCase("aC\t")  = true
	/// </pre>
	/// @param cs the CharSequence to check, may be null.
	/// @return {@code true} if the CharSequence contains both uppercase and lowercase characters.
	/// @since 3.5
	pub fn is_mixed_case(cs: &java::lang::CharSequence) -> bool {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(cs) || cs.length() == 1 {
			return false;
		}
		let mut contains_uppercase: bool = false;
		let mut contains_lowercase: bool = false;
		/* final */ let sz: i32 = cs.length();
		for i in 0..sz {
			/* final */ let now_char: char = cs.charAt(i);
			if Character::isUpperCase(now_char) {
				contains_uppercase = true;
			} else if Character::isLowerCase(now_char) {
				contains_lowercase = true;
			}
			if contains_uppercase && contains_lowercase {
				return true;
			}
		}
		return false;
	}

	/// Tests if none of the CharSequences are empty (""), null or whitespace only.
	/// <p>
	/// Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <pre>
	/// StringUtils.isNoneBlank((String) null)    = false
	/// StringUtils.isNoneBlank((String[]) null)  = true
	/// StringUtils.isNoneBlank(null, "foo")      = false
	/// StringUtils.isNoneBlank(null, null)       = false
	/// StringUtils.isNoneBlank("", "bar")        = false
	/// StringUtils.isNoneBlank("bob", "")        = false
	/// StringUtils.isNoneBlank("  bob  ", null)  = false
	/// StringUtils.isNoneBlank(" ", "bar")       = false
	/// StringUtils.isNoneBlank(new String[] {})  = true
	/// StringUtils.isNoneBlank(new String[]{""}) = false
	/// StringUtils.isNoneBlank("foo", "bar")     = true
	/// </pre>
	/// @param css the CharSequences to check, may be null or empty.
	/// @return {@code true} if none of the CharSequences are empty or null or whitespace only.
	/// @since 3.2
	pub fn is_none_blank(css: &[java::lang::CharSequence]) -> bool {
		return !crate::org::apache::commons::lang3::string_utils::StringUtils::is_any_blank(css);
	}

	/// Tests if none of the CharSequences are empty ("") or null.
	/// <pre>
	/// StringUtils.isNoneEmpty((String) null)    = false
	/// StringUtils.isNoneEmpty((String[]) null)  = true
	/// StringUtils.isNoneEmpty(null, "foo")      = false
	/// StringUtils.isNoneEmpty("", "bar")        = false
	/// StringUtils.isNoneEmpty("bob", "")        = false
	/// StringUtils.isNoneEmpty("  bob  ", null)  = false
	/// StringUtils.isNoneEmpty(new String[] {})  = true
	/// StringUtils.isNoneEmpty(new String[]{""}) = false
	/// StringUtils.isNoneEmpty(" ", "bar")       = true
	/// StringUtils.isNoneEmpty("foo", "bar")     = true
	/// </pre>
	/// @param css  the CharSequences to check, may be null or empty.
	/// @return {@code true} if none of the CharSequences are empty or null.
	/// @since 3.2
	pub fn is_none_empty(css: &[java::lang::CharSequence]) -> bool {
		return !crate::org::apache::commons::lang3::string_utils::StringUtils::is_any_empty(css);
	}

	/// Tests if a CharSequence is not {@link #isBlank(CharSequence) blank} (whitespaces, empty ({@code ""}) or {@code null}).
	/// <p>
	/// Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <pre>
	/// StringUtils.isNotBlank(null)      = false
	/// StringUtils.isNotBlank("")        = false
	/// StringUtils.isNotBlank(" ")       = false
	/// StringUtils.isNotBlank("bob")     = true
	/// StringUtils.isNotBlank("  bob  ") = true
	/// </pre>
	/// @param cs the CharSequence to check, may be null.
	/// @return {@code true} if the CharSequence is not {@link #isBlank(CharSequence) blank} (whitespaces, empty ({@code ""}) or {@code null}).
	/// @see #isBlank(CharSequence)
	/// @since 2.0
	/// @since 3.0 Changed signature from isNotBlank(String) to isNotBlank(CharSequence)
	pub fn is_not_blank(cs: &java::lang::CharSequence) -> bool {
		return !crate::org::apache::commons::lang3::string_utils::StringUtils::is_blank(cs);
	}

	/// Tests if a CharSequence is not empty ("") and not null.
	/// <pre>
	/// StringUtils.isNotEmpty(null)      = false
	/// StringUtils.isNotEmpty("")        = false
	/// StringUtils.isNotEmpty(" ")       = true
	/// StringUtils.isNotEmpty("bob")     = true
	/// StringUtils.isNotEmpty("  bob  ") = true
	/// </pre>
	/// @param cs  the CharSequence to check, may be null.
	/// @return {@code true} if the CharSequence is not empty and not null.
	/// @since 3.0 Changed signature from isNotEmpty(String) to isNotEmpty(CharSequence)
	pub fn is_not_empty(cs: &java::lang::CharSequence) -> bool {
		return !crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(cs);
	}

	/// Tests if the CharSequence contains only Unicode digits. A decimal point is not a Unicode digit and returns false.
	/// <p>
	/// {@code null} will return {@code false}. An empty CharSequence (length()=0) will return {@code false}.
	/// </p>
	/// <p>
	/// Note that the method does not allow for a leading sign, either positive or negative. Also, if a String passes the numeric test, it may still generate a
	/// NumberFormatException when parsed by Integer.parseInt or Long.parseLong, e.g. if the value is outside the range for int or long respectively.
	/// </p>
	/// <pre>
	/// StringUtils.isNumeric(null)   = false
	/// StringUtils.isNumeric("")     = false
	/// StringUtils.isNumeric("  ")   = false
	/// StringUtils.isNumeric("123")  = true
	/// StringUtils.isNumeric("\u0967\u0968\u0969")  = true
	/// StringUtils.isNumeric("12 3") = false
	/// StringUtils.isNumeric("ab2c") = false
	/// StringUtils.isNumeric("12-3") = false
	/// StringUtils.isNumeric("12.3") = false
	/// StringUtils.isNumeric("-123") = false
	/// StringUtils.isNumeric("+123") = false
	/// </pre>
	/// @param cs the CharSequence to check, may be null.
	/// @return {@code true} if only contains digits, and is non-null.
	/// @since 3.0 Changed signature from isNumeric(String) to isNumeric(CharSequence)
	/// @since 3.0 Changed "" to return false and not true
	pub fn is_numeric(cs: &java::lang::CharSequence) -> bool {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(cs) {
			return false;
		}
		/* final */ let sz: i32 = cs.length();
		for i in 0..sz {
			if !Character::isDigit(&cs.charAt(i)) {
				return false;
			}
		}
		return true;
	}

	/// Tests if the CharSequence contains only Unicode digits or space ({@code ' '}). A decimal point is not a Unicode digit and returns false.
	/// <p>
	/// {@code null} will return {@code false}. An empty CharSequence (length()=0) will return {@code true}.
	/// </p>
	/// <pre>
	/// StringUtils.isNumericSpace(null)   = false
	/// StringUtils.isNumericSpace("")     = true
	/// StringUtils.isNumericSpace("  ")   = true
	/// StringUtils.isNumericSpace("123")  = true
	/// StringUtils.isNumericSpace("12 3") = true
	/// StringUtils.isNumericSpace("\u0967\u0968\u0969")   = true
	/// StringUtils.isNumericSpace("\u0967\u0968 \u0969")  = true
	/// StringUtils.isNumericSpace("ab2c") = false
	/// StringUtils.isNumericSpace("12-3") = false
	/// StringUtils.isNumericSpace("12.3") = false
	/// </pre>
	/// @param cs the CharSequence to check, may be null.
	/// @return {@code true} if only contains digits or space, and is non-null.
	/// @since 3.0 Changed signature from isNumericSpace(String) to isNumericSpace(CharSequence)
	pub fn is_numeric_space(cs: &java::lang::CharSequence) -> bool {
		if cs == null {
			return false;
		}
		/* final */ let sz: i32 = cs.length();
		for i in 0..sz {
			/* final */ let now_char: char = cs.charAt(i);
			if now_char != ' ' && !Character::isDigit(now_char) {
				return false;
			}
		}
		return true;
	}

	/// Tests if the CharSequence contains only whitespace.
	/// <p>
	/// Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <p>
	/// {@code null} will return {@code false}. An empty CharSequence (length()=0) will return {@code true}.
	/// </p>
	/// <pre>
	/// StringUtils.isWhitespace(null)   = false
	/// StringUtils.isWhitespace("")     = true
	/// StringUtils.isWhitespace("  ")   = true
	/// StringUtils.isWhitespace("abc")  = false
	/// StringUtils.isWhitespace("ab2c") = false
	/// StringUtils.isWhitespace("ab-c") = false
	/// </pre>
	/// @param cs the CharSequence to check, may be null.
	/// @return {@code true} if only contains whitespace, and is non-null.
	/// @since 2.0
	/// @since 3.0 Changed signature from isWhitespace(String) to isWhitespace(CharSequence)
	pub fn is_whitespace(cs: &java::lang::CharSequence) -> bool {
		if cs == null {
			return false;
		}
		/* final */ let sz: i32 = cs.length();
		for i in 0..sz {
			if !Character::isWhitespace(&cs.charAt(i)) {
				return false;
			}
		}
		return true;
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)             = null
	/// StringUtils.join([], *)               = ""
	/// StringUtils.join([null], *)           = ""
	/// StringUtils.join([false, false], ';') = "false;false"
	/// </pre>
	/// @param array     the array of values to join together, may be null.
	/// @param delimiter the separator character to use.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.12.0
	pub fn join(array: &[bool], delimiter: u16) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(array, delimiter, 0, array.length);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)                  = null
	/// StringUtils.join([], *)                    = ""
	/// StringUtils.join([null], *)                = ""
	/// StringUtils.join([true, false, true], ';') = "true;false;true"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param delimiter
	/// the separator character to use.
	/// @param startIndex
	/// the first index to start joining from. It is an error to pass in a start index past the end of the
	/// array.
	/// @param endIndex
	/// the index to stop joining from (exclusive). It is an error to pass in an end index past the end of
	/// the array.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.12.0
	pub fn join(array: &[bool], delimiter: u16, start_index: i32, end_index: i32) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		if end_index - start_index <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let string_builder: StringBuilder = StringBuilder::new(array.length * 5 + array.length - 1);
		for i in start_index..end_index {
			string_builder.append(array[i]).append(delimiter);
		}
		return string_builder.substring(0, string_builder.length() - 1);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)         = null
	/// StringUtils.join([], *)           = ""
	/// StringUtils.join([null], *)       = ""
	/// StringUtils.join([1, 2, 3], ';')  = "1;2;3"
	/// StringUtils.join([1, 2, 3], null) = "123"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param delimiter
	/// the separator character to use.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.2
	pub fn join(array: &[i8], delimiter: u16) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(array, delimiter, 0, array.length);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)         = null
	/// StringUtils.join([], *)           = ""
	/// StringUtils.join([null], *)       = ""
	/// StringUtils.join([1, 2, 3], ';')  = "1;2;3"
	/// StringUtils.join([1, 2, 3], null) = "123"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param delimiter
	/// the separator character to use.
	/// @param startIndex
	/// the first index to start joining from. It is an error to pass in a start index past the end of the
	/// array.
	/// @param endIndex
	/// the index to stop joining from (exclusive). It is an error to pass in an end index past the end of
	/// the array.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.2
	pub fn join(array: &[i8], delimiter: u16, start_index: i32, end_index: i32) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		if end_index - start_index <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let string_builder: StringBuilder = StringBuilder::new();
		for i in start_index..end_index {
			string_builder.append(array[i]).append(delimiter);
		}
		return string_builder.substring(0, string_builder.length() - 1);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)         = null
	/// StringUtils.join([], *)           = ""
	/// StringUtils.join([null], *)       = ""
	/// StringUtils.join([1, 2, 3], ';')  = "1;2;3"
	/// StringUtils.join([1, 2, 3], null) = "123"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param delimiter
	/// the separator character to use.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.2
	pub fn join(array: &[u16], delimiter: u16) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(array, delimiter, 0, array.length);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)         = null
	/// StringUtils.join([], *)           = ""
	/// StringUtils.join([null], *)       = ""
	/// StringUtils.join([1, 2, 3], ';')  = "1;2;3"
	/// StringUtils.join([1, 2, 3], null) = "123"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param delimiter
	/// the separator character to use.
	/// @param startIndex
	/// the first index to start joining from. It is an error to pass in a start index past the end of the
	/// array.
	/// @param endIndex
	/// the index to stop joining from (exclusive). It is an error to pass in an end index past the end of
	/// the array.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.2
	pub fn join(array: &[u16], delimiter: u16, start_index: i32, end_index: i32) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		if end_index - start_index <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let string_builder: StringBuilder = StringBuilder::new(array.length * 2 - 1);
		for i in start_index..end_index {
			string_builder.append(array[i]).append(delimiter);
		}
		return string_builder.substring(0, string_builder.length() - 1);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)          = null
	/// StringUtils.join([], *)            = ""
	/// StringUtils.join([null], *)        = ""
	/// StringUtils.join([1, 2, 3], ';')   = "1;2;3"
	/// StringUtils.join([1, 2, 3], null)  = "123"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param delimiter
	/// the separator character to use.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.2
	pub fn join(array: &[f64], delimiter: u16) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(array, delimiter, 0, array.length);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)          = null
	/// StringUtils.join([], *)            = ""
	/// StringUtils.join([null], *)        = ""
	/// StringUtils.join([1, 2, 3], ';')   = "1;2;3"
	/// StringUtils.join([1, 2, 3], null)  = "123"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param delimiter
	/// the separator character to use.
	/// @param startIndex
	/// the first index to start joining from. It is an error to pass in a start index past the end of the
	/// array.
	/// @param endIndex
	/// the index to stop joining from (exclusive). It is an error to pass in an end index past the end of
	/// the array.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.2
	pub fn join(array: &[f64], delimiter: u16, start_index: i32, end_index: i32) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		if end_index - start_index <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let string_builder: StringBuilder = StringBuilder::new();
		for i in start_index..end_index {
			string_builder.append(array[i]).append(delimiter);
		}
		return string_builder.substring(0, string_builder.length() - 1);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)          = null
	/// StringUtils.join([], *)            = ""
	/// StringUtils.join([null], *)        = ""
	/// StringUtils.join([1, 2, 3], ';')   = "1;2;3"
	/// StringUtils.join([1, 2, 3], null)  = "123"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param delimiter
	/// the separator character to use.
	/// @return the joined String, {@code null} if null array input
	/// @since 3.2
	pub fn join(array: &[f32], delimiter: u16) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(array, delimiter, 0, array.length);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)          = null
	/// StringUtils.join([], *)            = ""
	/// StringUtils.join([null], *)        = ""
	/// StringUtils.join([1, 2, 3], ';')   = "1;2;3"
	/// StringUtils.join([1, 2, 3], null)  = "123"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param delimiter
	/// the separator character to use.
	/// @param startIndex
	/// the first index to start joining from. It is an error to pass in a start index past the end of the
	/// array.
	/// @param endIndex
	/// the index to stop joining from (exclusive). It is an error to pass in an end index past the end of
	/// the array.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.2
	pub fn join(array: &[f32], delimiter: u16, start_index: i32, end_index: i32) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		if end_index - start_index <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let string_builder: StringBuilder = StringBuilder::new();
		for i in start_index..end_index {
			string_builder.append(array[i]).append(delimiter);
		}
		return string_builder.substring(0, string_builder.length() - 1);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)          = null
	/// StringUtils.join([], *)            = ""
	/// StringUtils.join([null], *)        = ""
	/// StringUtils.join([1, 2, 3], ';')   = "1;2;3"
	/// StringUtils.join([1, 2, 3], null)  = "123"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param separator
	/// the separator character to use.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.2
	pub fn join(array: &[i32], separator: u16) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(array, separator, 0, array.length);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)          = null
	/// StringUtils.join([], *)            = ""
	/// StringUtils.join([null], *)        = ""
	/// StringUtils.join([1, 2, 3], ';')   = "1;2;3"
	/// StringUtils.join([1, 2, 3], null)  = "123"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param delimiter
	/// the separator character to use.
	/// @param startIndex
	/// the first index to start joining from. It is an error to pass in a start index past the end of the
	/// array.
	/// @param endIndex
	/// the index to stop joining from (exclusive). It is an error to pass in an end index past the end of
	/// the array.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.2
	pub fn join(array: &[i32], delimiter: u16, start_index: i32, end_index: i32) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		if end_index - start_index <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let string_builder: StringBuilder = StringBuilder::new();
		for i in start_index..end_index {
			string_builder.append(array[i]).append(delimiter);
		}
		return string_builder.substring(0, string_builder.length() - 1);
	}

	/// Joins the elements of the provided {@link Iterable} into a single String containing the provided elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the iteration are represented by empty strings.
	/// </p>
	/// <p>
	/// See the examples here: {@link #join(Object[],char)}.
	/// </p>
	/// @param iterable  the {@link Iterable} providing the values to join together, may be null.
	/// @param separator the separator character to use.
	/// @return the joined String, {@code null} if null iterator input.
	/// @since 2.3
	pub fn join(iterable: &java::lang::Iterable, separator: u16) -> java::lang::String {
		return if iterable != null { crate::org::apache::commons::lang3::string_utils::StringUtils::join(&iterable.iterator(), separator) } else { null };
	}

	/// Joins the elements of the provided {@link Iterable} into a single String containing the provided elements.
	/// <p>
	/// No delimiter is added before or after the list. A {@code null} separator is the same as an empty String ("").
	/// </p>
	/// <p>
	/// See the examples here: {@link #join(Object[],String)}.
	/// </p>
	/// @param iterable  the {@link Iterable} providing the values to join together, may be null.
	/// @param separator the separator character to use, null treated as "".
	/// @return the joined String, {@code null} if null iterator input.
	/// @since 2.3
	pub fn join(iterable: &java::lang::Iterable, separator: &java::lang::String) -> java::lang::String {
		return if iterable != null { crate::org::apache::commons::lang3::string_utils::StringUtils::join(&iterable.iterator(), separator) } else { null };
	}

	/// Joins the elements of the provided {@link Iterator} into a single String containing the provided elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the iteration are represented by empty strings.
	/// </p>
	/// <p>
	/// See the examples here: {@link #join(Object[],char)}.
	/// </p>
	/// @param iterator  the {@link Iterator} of values to join together, may be null.
	/// @param separator the separator character to use.
	/// @return the joined String, {@code null} if null iterator input.
	/// @since 2.0
	pub fn join(iterator: &java::util::Iterator, separator: u16) -> java::lang::String {
		// handle null, zero and one elements before building a buffer
		if iterator == null {
			unimplemented!();
		}
		if !iterator.hasNext() {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return Streams::of(iterator).collect(&LangCollectors::joining(&ObjectUtils::to_string(&String::valueOf(separator)), crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, ObjectUtils::toString));
	}

	/// Joins the elements of the provided {@link Iterator} into a single String containing the provided elements.
	/// <p>
	/// No delimiter is added before or after the list. A {@code null} separator is the same as an empty String ("").
	/// </p>
	/// <p>
	/// See the examples here: {@link #join(Object[],String)}.
	/// </p>
	/// @param iterator  the {@link Iterator} of values to join together, may be null.
	/// @param separator the separator character to use, null treated as "".
	/// @return the joined String, {@code null} if null iterator input.
	pub fn join(iterator: &java::util::Iterator, separator: &java::lang::String) -> java::lang::String {
		// handle null, zero and one elements before building a buffer
		if iterator == null {
			unimplemented!();
		}
		if !iterator.hasNext() {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return Streams::of(iterator).collect(&LangCollectors::joining(&ObjectUtils::to_string(separator), crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, ObjectUtils::toString));
	}

	/// Joins the elements of the provided {@link List} into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)               = null
	/// StringUtils.join([], *)                 = ""
	/// StringUtils.join([null], *)             = ""
	/// StringUtils.join(["a", "b", "c"], ';')  = "a;b;c"
	/// StringUtils.join(["a", "b", "c"], null) = "abc"
	/// StringUtils.join([null, "", "a"], ';')  = ";;a"
	/// </pre>
	/// @param list       the {@link List} of values to join together, may be null.
	/// @param separator  the separator character to use.
	/// @param startIndex the first index to start joining from. It is an error to pass in a start index past the end of the list.
	/// @param endIndex   the index to stop joining from (exclusive). It is an error to pass in an end index past the end of the list.
	/// @return the joined String, {@code null} if null list input.
	/// @since 3.8
	pub fn join(list: &java::util::List, separator: u16, start_index: i32, end_index: i32) -> java::lang::String {
		if list == null {
			unimplemented!();
		}
		/* final */ let no_of_items: i32 = end_index - start_index;
		if no_of_items <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let sub_list: List = list.subList(start_index, end_index);
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(&sub_list.iterator(), separator);
	}

	/// Joins the elements of the provided {@link List} into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)               = null
	/// StringUtils.join([], *)                 = ""
	/// StringUtils.join([null], *)             = ""
	/// StringUtils.join(["a", "b", "c"], ';')  = "a;b;c"
	/// StringUtils.join(["a", "b", "c"], null) = "abc"
	/// StringUtils.join([null, "", "a"], ';')  = ";;a"
	/// </pre>
	/// @param list       the {@link List} of values to join together, may be null.
	/// @param separator  the separator character to use.
	/// @param startIndex the first index to start joining from. It is an error to pass in a start index past the end of the list.
	/// @param endIndex   the index to stop joining from (exclusive). It is an error to pass in an end index past the end of the list.
	/// @return the joined String, {@code null} if null list input.
	/// @since 3.8
	pub fn join(list: &java::util::List, separator: &java::lang::String, start_index: i32, end_index: i32) -> java::lang::String {
		if list == null {
			unimplemented!();
		}
		/* final */ let no_of_items: i32 = end_index - start_index;
		if no_of_items <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let sub_list: List = list.subList(start_index, end_index);
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(&sub_list.iterator(), separator);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)               = null
	/// StringUtils.join([], *)                 = ""
	/// StringUtils.join([null], *)             = ""
	/// StringUtils.join([1, 2, 3], ';')  = "1;2;3"
	/// StringUtils.join([1, 2, 3], null) = "123"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param separator
	/// the separator character to use.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.2
	pub fn join(array: &[i64], separator: u16) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(array, separator, 0, array.length);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)               = null
	/// StringUtils.join([], *)                 = ""
	/// StringUtils.join([null], *)             = ""
	/// StringUtils.join([1, 2, 3], ';')  = "1;2;3"
	/// StringUtils.join([1, 2, 3], null) = "123"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param delimiter
	/// the separator character to use.
	/// @param startIndex
	/// the first index to start joining from. It is an error to pass in a start index past the end of the
	/// array.
	/// @param endIndex
	/// the index to stop joining from (exclusive). It is an error to pass in an end index past the end of
	/// the array.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.2
	pub fn join(array: &[i64], delimiter: u16, start_index: i32, end_index: i32) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		if end_index - start_index <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let string_builder: StringBuilder = StringBuilder::new();
		for i in start_index..end_index {
			string_builder.append(array[i]).append(delimiter);
		}
		return string_builder.substring(0, string_builder.length() - 1);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)               = null
	/// StringUtils.join([], *)                 = ""
	/// StringUtils.join([null], *)             = ""
	/// StringUtils.join(["a", "b", "c"], ';')  = "a;b;c"
	/// StringUtils.join(["a", "b", "c"], null) = "abc"
	/// StringUtils.join([null, "", "a"], ';')  = ";;a"
	/// </pre>
	/// @param array     the array of values to join together, may be null.
	/// @param delimiter the separator character to use.
	/// @return the joined String, {@code null} if null array input.
	/// @since 2.0
	pub fn join(array: &[java::lang::Object], delimiter: u16) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(array, delimiter, 0, array.length);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)               = null
	/// StringUtils.join([], *)                 = ""
	/// StringUtils.join([null], *)             = ""
	/// StringUtils.join(["a", "b", "c"], ';')  = "a;b;c"
	/// StringUtils.join(["a", "b", "c"], null) = "abc"
	/// StringUtils.join([null, "", "a"], ';')  = ";;a"
	/// </pre>
	/// @param array      the array of values to join together, may be null.
	/// @param delimiter  the separator character to use.
	/// @param startIndex the first index to start joining from. It is an error to pass in a start index past the end of the array.
	/// @param endIndex   the index to stop joining from (exclusive). It is an error to pass in an end index past the end of the array.
	/// @return the joined String, {@code null} if null array input.
	/// @since 2.0
	pub fn join(array: &[java::lang::Object], delimiter: u16, start_index: i32, end_index: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(array, &String::valueOf(delimiter), start_index, end_index);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. A {@code null} separator is the same as an empty String (""). Null objects or empty strings within the
	/// array are represented by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)                = null
	/// StringUtils.join([], *)                  = ""
	/// StringUtils.join([null], *)              = ""
	/// StringUtils.join(["a", "b", "c"], "--")  = "a--b--c"
	/// StringUtils.join(["a", "b", "c"], null)  = "abc"
	/// StringUtils.join(["a", "b", "c"], "")    = "abc"
	/// StringUtils.join([null, "", "a"], ',')   = ",,a"
	/// </pre>
	/// @param array     the array of values to join together, may be null.
	/// @param delimiter the separator character to use, null treated as "".
	/// @return the joined String, {@code null} if null array input.
	pub fn join(array: &[java::lang::Object], delimiter: &java::lang::String) -> java::lang::String {
		return if array != null { crate::org::apache::commons::lang3::string_utils::StringUtils::join(array, &ObjectUtils::to_string(delimiter), 0, array.length) } else { null };
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. A {@code null} separator is the same as an empty String (""). Null objects or empty strings within the
	/// array are represented by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *, *, *)                = null
	/// StringUtils.join([], *, *, *)                  = ""
	/// StringUtils.join([null], *, *, *)              = ""
	/// StringUtils.join(["a", "b", "c"], "--", 0, 3)  = "a--b--c"
	/// StringUtils.join(["a", "b", "c"], "--", 1, 3)  = "b--c"
	/// StringUtils.join(["a", "b", "c"], "--", 2, 3)  = "c"
	/// StringUtils.join(["a", "b", "c"], "--", 2, 2)  = ""
	/// StringUtils.join(["a", "b", "c"], null, 0, 3)  = "abc"
	/// StringUtils.join(["a", "b", "c"], "", 0, 3)    = "abc"
	/// StringUtils.join([null, "", "a"], ',', 0, 3)   = ",,a"
	/// </pre>
	/// @param array      the array of values to join together, may be null.
	/// @param delimiter  the separator character to use, null treated as "".
	/// @param startIndex the first index to start joining from.
	/// @param endIndex   the index to stop joining from (exclusive).
	/// @return the joined String, {@code null} if null array input; or the empty string if {@code endIndex - startIndex <= 0}. The number of joined entries is
	/// given by {@code endIndex - startIndex}.
	/// @throws ArrayIndexOutOfBoundsException ife<br>
	/// {@code startIndex < 0} or <br>
	/// {@code startIndex >= array.length()} or <br>
	/// {@code endIndex < 0} or <br>
	/// {@code endIndex > array.length()}
	pub fn join(array: &[java::lang::Object], delimiter: &java::lang::String, start_index: i32, end_index: i32) -> java::lang::String {
		return if array != null { Streams::of(array).skip(start_index).limit(&Math::max(0, end_index - start_index)).collect(&LangCollectors::joining(delimiter, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, ObjectUtils::toString)) } else { null };
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)          = null
	/// StringUtils.join([], *)            = ""
	/// StringUtils.join([null], *)        = ""
	/// StringUtils.join([1, 2, 3], ';')   = "1;2;3"
	/// StringUtils.join([1, 2, 3], null)  = "123"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param delimiter
	/// the separator character to use.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.2
	pub fn join(array: &[i16], delimiter: u16) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(array, delimiter, 0, array.length);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No delimiter is added before or after the list. Null objects or empty strings within the array are represented
	/// by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null, *)          = null
	/// StringUtils.join([], *)            = ""
	/// StringUtils.join([null], *)        = ""
	/// StringUtils.join([1, 2, 3], ';')   = "1;2;3"
	/// StringUtils.join([1, 2, 3], null)  = "123"
	/// </pre>
	/// @param array
	/// the array of values to join together, may be null.
	/// @param delimiter
	/// the separator character to use.
	/// @param startIndex
	/// the first index to start joining from. It is an error to pass in a start index past the end of the
	/// array.
	/// @param endIndex
	/// the index to stop joining from (exclusive). It is an error to pass in an end index past the end of
	/// the array.
	/// @return the joined String, {@code null} if null array input.
	/// @since 3.2
	pub fn join(array: &[i16], delimiter: u16, start_index: i32, end_index: i32) -> java::lang::String {
		if array == null {
			unimplemented!();
		}
		if end_index - start_index <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let string_builder: StringBuilder = StringBuilder::new();
		for i in start_index..end_index {
			string_builder.append(array[i]).append(delimiter);
		}
		return string_builder.substring(0, string_builder.length() - 1);
	}

	/// Joins the elements of the provided array into a single String containing the provided list of elements.
	/// <p>
	/// No separator is added to the joined String. Null objects or empty strings within the array are represented by empty strings.
	/// </p>
	/// <pre>
	/// StringUtils.join(null)            = null
	/// StringUtils.join([])              = ""
	/// StringUtils.join([null])          = ""
	/// StringUtils.join(["a", "b", "c"]) = "abc"
	/// StringUtils.join([null, "", "a"]) = "a"
	/// </pre>
	/// @param <T>      the specific type of values to join together.
	/// @param elements the values to join together, may be null.
	/// @return the joined String, {@code null} if null array input.
	/// @since 2.0
	/// @since 3.0 Changed signature to use varargs
	pub fn join<T>(elements: &[T]) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(elements, null);
	}

	/// Joins the elements of the provided varargs into a single String containing the provided elements.
	/// <p>
	/// No delimiter is added before or after the list. {@code null} elements and separator are treated as empty Strings ("").
	/// </p>
	/// <pre>
	/// StringUtils.joinWith(",", {"a", "b"})        = "a,b"
	/// StringUtils.joinWith(",", {"a", "b",""})     = "a,b,"
	/// StringUtils.joinWith(",", {"a", null, "b"})  = "a,,b"
	/// StringUtils.joinWith(null, {"a", "b"})       = "ab"
	/// </pre>
	/// @param delimiter the separator character to use, null treated as "".
	/// @param array     the varargs providing the values to join together. {@code null} elements are treated as "".
	/// @return the joined String.
	/// @throws IllegalArgumentException if a null varargs is provided.
	/// @since 3.5
	pub fn join_with(delimiter: &java::lang::String, array: &[java::lang::Object]) -> java::lang::String {
		if array == null {
			return Err(IllegalArgumentException::new("Object varargs must not be null"));
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(array, delimiter);
	}

	/// Finds the last index within a CharSequence, handling {@code null}. This method uses {@link String#lastIndexOf(String)} if possible.
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}.
	/// </p>
	/// <pre>
	/// StringUtils.lastIndexOf(null, *)          = -1
	/// StringUtils.lastIndexOf(*, null)          = -1
	/// StringUtils.lastIndexOf("", "")           = 0
	/// StringUtils.lastIndexOf("aabaabaa", "a")  = 7
	/// StringUtils.lastIndexOf("aabaabaa", "b")  = 5
	/// StringUtils.lastIndexOf("aabaabaa", "ab") = 4
	/// StringUtils.lastIndexOf("aabaabaa", "")   = 8
	/// </pre>
	/// @param seq       the CharSequence to check, may be null.
	/// @param searchSeq the CharSequence to find, may be null.
	/// @return the last index of the search String, -1 if no match or {@code null} string input.
	/// @since 2.0
	/// @since 3.0 Changed signature from lastIndexOf(String, String) to lastIndexOf(CharSequence, CharSequence)
	/// @deprecated Use {@link Strings#lastIndexOf(CharSequence, CharSequence) Strings.CS.lastIndexOf(CharSequence, CharSequence)}.
	pub fn last_index_of(seq: &java::lang::CharSequence, search_seq: &java::lang::CharSequence) -> i32 {
		return crate::org::apache::commons::lang3::strings::CS.last_index_of(seq, search_seq);
	}

	/// Finds the last index within a CharSequence, handling {@code null}. This method uses {@link String#lastIndexOf(String, int)} if possible.
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}. A negative start position returns {@code -1}. An empty ("") search CharSequence always matches unless
	/// the start position is negative. A start position greater than the string length searches the whole string. The search starts at the startPos and works
	/// backwards; matches starting after the start position are ignored.
	/// </p>
	/// <pre>
	/// StringUtils.lastIndexOf(null, *, *)          = -1
	/// StringUtils.lastIndexOf(*, null, *)          = -1
	/// StringUtils.lastIndexOf("aabaabaa", "a", 8)  = 7
	/// StringUtils.lastIndexOf("aabaabaa", "b", 8)  = 5
	/// StringUtils.lastIndexOf("aabaabaa", "ab", 8) = 4
	/// StringUtils.lastIndexOf("aabaabaa", "b", 9)  = 5
	/// StringUtils.lastIndexOf("aabaabaa", "b", -1) = -1
	/// StringUtils.lastIndexOf("aabaabaa", "a", 0)  = 0
	/// StringUtils.lastIndexOf("aabaabaa", "b", 0)  = -1
	/// StringUtils.lastIndexOf("aabaabaa", "b", 1)  = -1
	/// StringUtils.lastIndexOf("aabaabaa", "b", 2)  = 2
	/// StringUtils.lastIndexOf("aabaabaa", "ba", 2)  = 2
	/// </pre>
	/// @param seq       the CharSequence to check, may be null.
	/// @param searchSeq the CharSequence to find, may be null.
	/// @param startPos  the start position, negative treated as zero.
	/// @return the last index of the search CharSequence (always &le; startPos), -1 if no match or {@code null} string input.
	/// @since 2.0
	/// @since 3.0 Changed signature from lastIndexOf(String, String, int) to lastIndexOf(CharSequence, CharSequence, int)
	/// @deprecated Use {@link Strings#lastIndexOf(CharSequence, CharSequence, int) Strings.CS.lastIndexOf(CharSequence, CharSequence, int)}.
	pub fn last_index_of(seq: &java::lang::CharSequence, search_seq: &java::lang::CharSequence, start_pos: i32) -> i32 {
		return crate::org::apache::commons::lang3::strings::CS.last_index_of(seq, search_seq, start_pos);
	}

	/// Returns the index within {@code seq} of the last occurrence of the specified character. For values of {@code searchChar} in the range from 0 to 0xFFFF
	/// (inclusive), the index (in Unicode code units) returned is the largest value <em>k</em> such that:
	/// <pre>
	/// this.charAt(<em>k</em>) == searchChar
	/// </pre>
	/// <p>
	/// is true. For other values of {@code searchChar}, it is the largest value <em>k</em> such that:
	/// </p>
	/// <pre>
	/// this.codePointAt(<em>k</em>) == searchChar
	/// </pre>
	/// <p>
	/// is true. In either case, if no such character occurs in this string, then {@code -1} is returned. Furthermore, a {@code null} or empty ("")
	/// {@link CharSequence} will return {@code -1}. The {@code seq} {@link CharSequence} object is searched backwards starting at the last character.
	/// </p>
	/// <pre>
	/// StringUtils.lastIndexOf(null, *)         = -1
	/// StringUtils.lastIndexOf("", *)           = -1
	/// StringUtils.lastIndexOf("aabaabaa", 'a') = 7
	/// StringUtils.lastIndexOf("aabaabaa", 'b') = 5
	/// </pre>
	/// @param seq        the {@link CharSequence} to check, may be null.
	/// @param searchChar the character to find.
	/// @return the last index of the search character, -1 if no match or {@code null} string input.
	/// @since 2.0
	/// @since 3.0 Changed signature from lastIndexOf(String, int) to lastIndexOf(CharSequence, int)
	/// @since 3.6 Updated {@link CharSequenceUtils} call to behave more like {@link String}
	pub fn last_index_of(seq: &java::lang::CharSequence, search_char: i32) -> i32 {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(seq) {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		return CharSequenceUtils::last_index_of(seq, search_char, &seq.length());
	}

	/// Returns the index within {@code seq} of the last occurrence of the specified character, searching backward starting at the specified index. For values of
	/// {@code searchChar} in the range from 0 to 0xFFFF (inclusive), the index returned is the largest value <em>k</em> such that:
	/// <pre>
	/// (this.charAt(<em>k</em>) == searchChar) &amp;&amp; (<em>k</em> &lt;= startPos)
	/// </pre>
	/// <p>
	/// is true. For other values of {@code searchChar}, it is the largest value <em>k</em> such that:
	/// </p>
	/// <pre>
	/// (this.codePointAt(<em>k</em>) == searchChar) &amp;&amp; (<em>k</em> &lt;= startPos)
	/// </pre>
	/// <p>
	/// is true. In either case, if no such character occurs in {@code seq} at or before position {@code startPos}, then {@code -1} is returned. Furthermore, a
	/// {@code null} or empty ("") {@link CharSequence} will return {@code -1}. A start position greater than the string length searches the whole string. The
	/// search starts at the {@code startPos} and works backwards; matches starting after the start position are ignored.
	/// </p>
	/// <p>
	/// All indices are specified in {@code char} values (Unicode code units).
	/// </p>
	/// <pre>
	/// StringUtils.lastIndexOf(null, *, *)          = -1
	/// StringUtils.lastIndexOf("", *,  *)           = -1
	/// StringUtils.lastIndexOf("aabaabaa", 'b', 8)  = 5
	/// StringUtils.lastIndexOf("aabaabaa", 'b', 4)  = 2
	/// StringUtils.lastIndexOf("aabaabaa", 'b', 0)  = -1
	/// StringUtils.lastIndexOf("aabaabaa", 'b', 9)  = 5
	/// StringUtils.lastIndexOf("aabaabaa", 'b', -1) = -1
	/// StringUtils.lastIndexOf("aabaabaa", 'a', 0)  = 0
	/// </pre>
	/// @param seq        the CharSequence to check, may be null.
	/// @param searchChar the character to find.
	/// @param startPos   the start position.
	/// @return the last index of the search character (always &le; startPos), -1 if no match or {@code null} string input.
	/// @since 2.0
	/// @since 3.0 Changed signature from lastIndexOf(String, int, int) to lastIndexOf(CharSequence, int, int)
	pub fn last_index_of(seq: &java::lang::CharSequence, search_char: i32, start_pos: i32) -> i32 {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(seq) {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		return CharSequenceUtils::last_index_of(seq, search_char, start_pos);
	}

	/// Finds the latest index of any substring in a set of potential substrings.
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}. A {@code null} search array will return {@code -1}. A {@code null} or zero length search array entry
	/// will be ignored, but a search array containing "" will return the length of {@code str} if {@code str} is not null. This method uses
	/// {@link String#indexOf(String)} if possible
	/// </p>
	/// <pre>
	/// StringUtils.lastIndexOfAny(null, *)                    = -1
	/// StringUtils.lastIndexOfAny(*, null)                    = -1
	/// StringUtils.lastIndexOfAny(*, [])                      = -1
	/// StringUtils.lastIndexOfAny(*, [null])                  = -1
	/// StringUtils.lastIndexOfAny("zzabyycdxx", ["ab", "cd"]) = 6
	/// StringUtils.lastIndexOfAny("zzabyycdxx", ["cd", "ab"]) = 6
	/// StringUtils.lastIndexOfAny("zzabyycdxx", ["mn", "op"]) = -1
	/// StringUtils.lastIndexOfAny("zzabyycdxx", ["mn", "op"]) = -1
	/// StringUtils.lastIndexOfAny("zzabyycdxx", ["mn", ""])   = 10
	/// </pre>
	/// @param str        the CharSequence to check, may be null.
	/// @param searchStrs the CharSequences to search for, may be null.
	/// @return the last index of any of the CharSequences, -1 if no match.
	/// @since 3.0 Changed signature from lastIndexOfAny(String, String[]) to lastIndexOfAny(CharSequence, CharSequence)
	pub fn last_index_of_any(str: &java::lang::CharSequence, search_strs: &[java::lang::CharSequence]) -> i32 {
		if str == null || search_strs == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		let mut ret: i32 = crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		let mut tmp: i32;
		for /* final */ search in search_strs {
			if search == null {
				continue;
			}
			tmp = CharSequenceUtils::last_index_of(str, search, &str.length());
			if tmp > ret {
				ret = tmp;
			}
		}
		return ret;
	}

	/// Case in-sensitive find of the last index within a CharSequence.
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}. A negative start position returns {@code -1}. An empty ("") search CharSequence always matches unless
	/// the start position is negative. A start position greater than the string length searches the whole string.
	/// </p>
	/// <pre>
	/// StringUtils.lastIndexOfIgnoreCase(null, *)          = -1
	/// StringUtils.lastIndexOfIgnoreCase(*, null)          = -1
	/// StringUtils.lastIndexOfIgnoreCase("aabaabaa", "A")  = 7
	/// StringUtils.lastIndexOfIgnoreCase("aabaabaa", "B")  = 5
	/// StringUtils.lastIndexOfIgnoreCase("aabaabaa", "AB") = 4
	/// </pre>
	/// @param str       the CharSequence to check, may be null.
	/// @param searchStr the CharSequence to find, may be null.
	/// @return the first index of the search CharSequence, -1 if no match or {@code null} string input.
	/// @since 2.5
	/// @since 3.0 Changed signature from lastIndexOfIgnoreCase(String, String) to lastIndexOfIgnoreCase(CharSequence, CharSequence)
	/// @deprecated Use {@link Strings#lastIndexOf(CharSequence, CharSequence) Strings.CI.lastIndexOf(CharSequence, CharSequence)}.
	pub fn last_index_of_ignore_case(str: &java::lang::CharSequence, search_str: &java::lang::CharSequence) -> i32 {
		return crate::org::apache::commons::lang3::strings::CI.last_index_of(str, search_str);
	}

	/// Case in-sensitive find of the last index within a CharSequence from the specified position.
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}. A negative start position returns {@code -1}. An empty ("") search CharSequence always matches unless
	/// the start position is negative. A start position greater than the string length searches the whole string. The search starts at the startPos and works
	/// backwards; matches starting after the start position are ignored.
	/// </p>
	/// <pre>
	/// StringUtils.lastIndexOfIgnoreCase(null, *, *)          = -1
	/// StringUtils.lastIndexOfIgnoreCase(*, null, *)          = -1
	/// StringUtils.lastIndexOfIgnoreCase("aabaabaa", "A", 8)  = 7
	/// StringUtils.lastIndexOfIgnoreCase("aabaabaa", "B", 8)  = 5
	/// StringUtils.lastIndexOfIgnoreCase("aabaabaa", "AB", 8) = 4
	/// StringUtils.lastIndexOfIgnoreCase("aabaabaa", "B", 9)  = 5
	/// StringUtils.lastIndexOfIgnoreCase("aabaabaa", "B", -1) = -1
	/// StringUtils.lastIndexOfIgnoreCase("aabaabaa", "A", 0)  = 0
	/// StringUtils.lastIndexOfIgnoreCase("aabaabaa", "B", 0)  = -1
	/// </pre>
	/// @param str       the CharSequence to check, may be null.
	/// @param searchStr the CharSequence to find, may be null.
	/// @param startPos  the start position.
	/// @return the last index of the search CharSequence (always &le; startPos), -1 if no match or {@code null} input.
	/// @since 2.5
	/// @since 3.0 Changed signature from lastIndexOfIgnoreCase(String, String, int) to lastIndexOfIgnoreCase(CharSequence, CharSequence, int)
	/// @deprecated Use {@link Strings#lastIndexOf(CharSequence, CharSequence, int) Strings.CI.lastIndexOf(CharSequence, CharSequence, int)}.
	pub fn last_index_of_ignore_case(str: &java::lang::CharSequence, search_str: &java::lang::CharSequence, start_pos: i32) -> i32 {
		return crate::org::apache::commons::lang3::strings::CI.last_index_of(str, search_str, start_pos);
	}

	/// Finds the n-th last index within a String, handling {@code null}. This method uses {@link String#lastIndexOf(String)}.
	/// <p>
	/// A {@code null} String will return {@code -1}.
	/// </p>
	/// <pre>
	/// StringUtils.lastOrdinalIndexOf(null, *, *)          = -1
	/// StringUtils.lastOrdinalIndexOf(*, null, *)          = -1
	/// StringUtils.lastOrdinalIndexOf("", "", *)           = 0
	/// StringUtils.lastOrdinalIndexOf("aabaabaa", "a", 1)  = 7
	/// StringUtils.lastOrdinalIndexOf("aabaabaa", "a", 2)  = 6
	/// StringUtils.lastOrdinalIndexOf("aabaabaa", "b", 1)  = 5
	/// StringUtils.lastOrdinalIndexOf("aabaabaa", "b", 2)  = 2
	/// StringUtils.lastOrdinalIndexOf("aabaabaa", "ab", 1) = 4
	/// StringUtils.lastOrdinalIndexOf("aabaabaa", "ab", 2) = 1
	/// StringUtils.lastOrdinalIndexOf("aabaabaa", "", 1)   = 8
	/// StringUtils.lastOrdinalIndexOf("aabaabaa", "", 2)   = 8
	/// </pre>
	/// <p>
	/// Note that 'tail(CharSequence str, int n)' may be implemented as:
	/// </p>
	/// <pre>
	/// str.substring(lastOrdinalIndexOf(str, "\n", n) + 1)
	/// </pre>
	/// @param str       the CharSequence to check, may be null.
	/// @param searchStr the CharSequence to find, may be null.
	/// @param ordinal   the n-th last {@code searchStr} to find.
	/// @return the n-th last index of the search CharSequence, {@code -1} ({@code INDEX_NOT_FOUND}) if no match or {@code null} string input.
	/// @since 2.5
	/// @since 3.0 Changed signature from lastOrdinalIndexOf(String, String, int) to lastOrdinalIndexOf(CharSequence, CharSequence, int)
	pub fn last_ordinal_index_of(str: &java::lang::CharSequence, search_str: &java::lang::CharSequence, ordinal: i32) -> i32 {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::ordinal_index_of(str, search_str, ordinal, true);
	}

	/// Gets the leftmost {@code len} characters of a String.
	/// <p>
	/// If {@code len} characters are not available, or the String is {@code null}, the String will be returned without an exception. An empty String is returned
	/// if len is negative.
	/// </p>
	/// <pre>
	/// StringUtils.left(null, *)    = null
	/// StringUtils.left(*, -ve)     = ""
	/// StringUtils.left("", *)      = ""
	/// StringUtils.left("abc", 0)   = ""
	/// StringUtils.left("abc", 2)   = "ab"
	/// StringUtils.left("abc", 4)   = "abc"
	/// </pre>
	/// @param str the String to get the leftmost characters from, may be null.
	/// @param len the length of the required String.
	/// @return the leftmost characters, {@code null} if null String input.
	pub fn left(str: &java::lang::String, len: i32) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		if len < 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		if str.length() <= len {
			return str;
		}
		return str.substring(0, len);
	}

	/// Left pad a String with spaces (' ').
	/// <p>
	/// The String is padded to the size of {@code size}.
	/// </p>
	/// <pre>
	/// StringUtils.leftPad(null, *)   = null
	/// StringUtils.leftPad("", 3)     = "   "
	/// StringUtils.leftPad("bat", 3)  = "bat"
	/// StringUtils.leftPad("bat", 5)  = "  bat"
	/// StringUtils.leftPad("bat", 1)  = "bat"
	/// StringUtils.leftPad("bat", -1) = "bat"
	/// </pre>
	/// @param str  the String to pad out, may be null.
	/// @param size the size to pad to.
	/// @return left padded String or original String if no padding is necessary, {@code null} if null String input.
	pub fn left_pad(str: &java::lang::String, size: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::left_pad(str, size, ' ');
	}

	/// Left pad a String with a specified character.
	/// <p>
	/// Pad to a size of {@code size}.
	/// </p>
	/// <pre>
	/// StringUtils.leftPad(null, *, *)     = null
	/// StringUtils.leftPad("", 3, 'z')     = "zzz"
	/// StringUtils.leftPad("bat", 3, 'z')  = "bat"
	/// StringUtils.leftPad("bat", 5, 'z')  = "zzbat"
	/// StringUtils.leftPad("bat", 1, 'z')  = "bat"
	/// StringUtils.leftPad("bat", -1, 'z') = "bat"
	/// </pre>
	/// @param str     the String to pad out, may be null.
	/// @param size    the size to pad to.
	/// @param padChar the character to pad with.
	/// @return left padded String or original String if no padding is necessary, {@code null} if null String input.
	/// @since 2.0
	pub fn left_pad(str: &java::lang::String, size: i32, pad_char: u16) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		/* final */ let pads: i32 = size - str.length();
		if pads <= 0 {
			// returns original String when possible
			return str;
		}
		if pads > crate::org::apache::commons::lang3::string_utils::StringUtils::PAD_LIMIT {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::left_pad(str, size, &String::valueOf(pad_char));
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::repeat(pad_char, pads).concat(str);
	}

	/// Left pad a String with a specified String.
	/// <p>
	/// Pad to a size of {@code size}.
	/// </p>
	/// <pre>
	/// StringUtils.leftPad(null, *, *)      = null
	/// StringUtils.leftPad("", 3, "z")      = "zzz"
	/// StringUtils.leftPad("bat", 3, "yz")  = "bat"
	/// StringUtils.leftPad("bat", 5, "yz")  = "yzbat"
	/// StringUtils.leftPad("bat", 8, "yz")  = "yzyzybat"
	/// StringUtils.leftPad("bat", 1, "yz")  = "bat"
	/// StringUtils.leftPad("bat", -1, "yz") = "bat"
	/// StringUtils.leftPad("bat", 5, null)  = "  bat"
	/// StringUtils.leftPad("bat", 5, "")    = "  bat"
	/// </pre>
	/// @param str    the String to pad out, may be null.
	/// @param size   the size to pad to.
	/// @param padStr the String to pad with, null or empty treated as single space.
	/// @return left padded String or original String if no padding is necessary, {@code null} if null String input.
	pub fn left_pad(str: &java::lang::String, size: i32, pad_str: &mut java::lang::String) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(pad_str) {
			pad_str = crate::org::apache::commons::lang3::string_utils::StringUtils::SPACE;
		}
		/* final */ let pad_len: i32 = pad_str.length();
		/* final */ let str_len: i32 = str.length();
		/* final */ let pads: i32 = size - str_len;
		if pads <= 0 {
			// returns original String when possible
			return str;
		}
		if pad_len == 1 && pads <= crate::org::apache::commons::lang3::string_utils::StringUtils::PAD_LIMIT {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::left_pad(str, size, &pad_str.charAt(0));
		}
		if pads == pad_len {
			return pad_str.concat(str);
		}
		if pads < pad_len {
			return pad_str.substring(0, pads).concat(str);
		}
		/* final */ let padding: [Option<char>; pads] = [None; pads];
		/* final */ let pad_chars: [char; _] = pad_str.toCharArray();
		for i in 0..pads {
			padding[i] = pad_chars[i % pad_len];
		}
		return String::new(padding).concat(str);
	}

	/// Gets a CharSequence length or {@code 0} if the CharSequence is {@code null}.
	/// @param cs a CharSequence or {@code null}.
	/// @return CharSequence length or {@code 0} if the CharSequence is {@code null}.
	/// @since 2.4
	/// @since 3.0 Changed signature from length(String) to length(CharSequence)
	pub fn length(cs: &java::lang::CharSequence) -> i32 {
		return if cs == null { 0 } else { cs.length() };
	}

	/// Converts a String to lower case as per {@link String#toLowerCase()}.
	/// <p>
	/// A {@code null} input String returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.lowerCase(null)  = null
	/// StringUtils.lowerCase("")    = ""
	/// StringUtils.lowerCase("aBc") = "abc"
	/// </pre>
	/// <p>
	/// <strong>Note:</strong> As described in the documentation for {@link String#toLowerCase()}, the result of this method is affected by the current locale.
	/// For platform-independent case transformations, the method {@link #lowerCase(String, Locale)} should be used with a specific locale (e.g.
	/// {@link Locale#ENGLISH}).
	/// </p>
	/// @param str the String to lower case, may be null.
	/// @return the lower cased String, {@code null} if null String input.
	pub fn lower_case(str: &java::lang::String) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		return str.toLowerCase();
	}

	/// Converts a String to lower case as per {@link String#toLowerCase(Locale)}.
	/// <p>
	/// A {@code null} input String returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.lowerCase(null, Locale.ENGLISH)  = null
	/// StringUtils.lowerCase("", Locale.ENGLISH)    = ""
	/// StringUtils.lowerCase("aBc", Locale.ENGLISH) = "abc"
	/// </pre>
	/// @param str    the String to lower case, may be null.
	/// @param locale the locale that defines the case transformation rules, must not be null.
	/// @return the lower cased String, {@code null} if null String input.
	/// @since 2.5
	pub fn lower_case(str: &java::lang::String, locale: &java::util::Locale) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		return str.toLowerCase(&LocaleUtils::to_locale(locale));
	}

	fn matches(first: &java::lang::CharSequence, second: &java::lang::CharSequence) -> &[i32] {
		/* final */ let mut max: CharSequence;
		/* final */ let mut min: CharSequence;
		if first.length() > second.length() {
			max = first;
			min = second;
		} else {
			max = second;
			min = first;
		}
		/* final */ let range: i32 = Math::max(max.length() / 2 - 1, 0);
		/* final */ let match_indexes: [i32; _] = ArrayFill::fill(&[0; min.length()], -1);
		/* final */ let match_flags: [bool; max.length()] = [false; max.length()];
		let mut matches: i32 = 0;
		for mi in 0..min.length() {
			/* final */ let c1: char = min.charAt(mi);
			{
				let mut xi: i32 = Math::max(mi - range, 0);
				let xn: i32 = Math::min(mi + range + 1, &max.length());
				while xi < xn {
					if !match_flags[xi] && c1 == max.charAt(xi) {
						match_indexes[mi] = xi;
						match_flags[xi] = true;
						matches += 1;
						break;
					}
					xi += 1;
				}
			}
		}
		/* final */ let ms1: [Option<char>; matches] = [None; matches];
		/* final */ let ms2: [Option<char>; matches] = [None; matches];
		{
			let mut i: i32 = 0;
			let mut si: i32 = 0;
			while i < min.length() {
				if match_indexes[i] != -1 {
					ms1[si] = min.charAt(i);
					si += 1;
				}
				i += 1;
			}
		}
		{
			let mut i: i32 = 0;
			let mut si: i32 = 0;
			while i < max.length() {
				if match_flags[i] {
					ms2[si] = max.charAt(i);
					si += 1;
				}
				i += 1;
			}
		}
		let mut transpositions: i32 = 0;
		for mi in 0..ms1.length {
			if ms1[mi] != ms2[mi] {
				transpositions += 1;
			}
		}
		let mut prefix: i32 = 0;
		for mi in 0..min.length() {
			if first.charAt(mi) != second.charAt(mi) {
				break;
			}
			prefix += 1;
		}
		return &[matches, transpositions / 2, prefix, max.length()];
	}

	/// Gets {@code len} characters from the middle of a String.
	/// <p>
	/// If {@code len} characters are not available, the remainder of the String will be returned without an exception. If the String is {@code null},
	/// {@code null} will be returned. An empty String is returned if len is negative or exceeds the length of {@code str}.
	/// </p>
	/// <pre>
	/// StringUtils.mid(null, *, *)    = null
	/// StringUtils.mid(*, *, -ve)     = ""
	/// StringUtils.mid("", 0, *)      = ""
	/// StringUtils.mid("abc", 0, 2)   = "ab"
	/// StringUtils.mid("abc", 0, 4)   = "abc"
	/// StringUtils.mid("abc", 2, 4)   = "c"
	/// StringUtils.mid("abc", 4, 2)   = ""
	/// StringUtils.mid("abc", -2, 2)  = "ab"
	/// </pre>
	/// @param str the String to get the characters from, may be null.
	/// @param pos the position to start from, negative treated as zero.
	/// @param len the length of the required String.
	/// @return the middle characters, {@code null} if null String input.
	pub fn mid(str: &java::lang::String, mut pos: i32, len: i32) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		if len < 0 || pos > str.length() {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		if pos < 0 {
			pos = 0;
		}
		if str.length() <= pos + len {
			return str.substring(pos);
		}
		return str.substring(pos, pos + len);
	}

	/// Similar to <a href="https://www.w3.org/TR/xpath/#function-normalize-space">https://www.w3.org/TR/xpath/#function-normalize -space</a>
	/// <p>
	/// The function returns the argument string with whitespace normalized by using {@code {@link #trim(String)}} to remove leading and trailing whitespace and
	/// then replacing sequences of whitespace characters by a single space.
	/// </p>
	/// In XML Whitespace characters are the same as those allowed by the <a href="https://www.w3.org/TR/REC-xml/#NT-S">S</a> production, which is S ::= (#x20 |
	/// #x9 | #xD | #xA)+
	/// <p>
	/// Java's regexp pattern \s defines whitespace as [ \t\n\x0B\f\r]
	/// </p>
	/// <p>
	/// For reference:
	/// </p>
	/// <ul>
	/// <li>\x0B = vertical tab</li>
	/// <li>\f = #xC = form feed</li>
	/// <li>#x20 = space</li>
	/// <li>#x9 = \t</li>
	/// <li>#xA = \n</li>
	/// <li>#xD = \r</li>
	/// </ul>
	/// <p>
	/// The difference is that Java's whitespace includes vertical tab and form feed, which this functional will also normalize. Additionally {@code {@link
	/// #trim(String)}} removes control characters (char &lt;= 32) from both ends of this String.
	/// </p>
	/// @param str the source String to normalize whitespaces from, may be null.
	/// @return the modified string with whitespace normalized, {@code null} if null String input.
	/// @see Pattern
	/// @see #trim(String)
	/// @see <a href="https://www.w3.org/TR/xpath/#function-normalize-space">https://www.w3.org/TR/xpath/#function-normalize-space</a>
	/// @since 3.0
	pub fn normalize_space(str: &java::lang::String) -> java::lang::String {
		// See https://github.com/librucha/commons-lang-normalizespaces-benchmark for performance test
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) {
			return str;
		}
		/* final */ let size: i32 = str.length();
		/* final */ let new_chars: [Option<char>; size] = [None; size];
		let mut count: i32 = 0;
		let mut whitespaces_count: i32 = 0;
		let mut start_whitespaces: bool = true;
		for i in 0..size {
			/* final */ let actual_char: char = str.charAt(i);
			/* final */ let is_whitespace: bool = Character::isWhitespace(actual_char);
			if is_whitespace {
				if whitespaces_count == 0 && !start_whitespaces {
					new_chars[{ let count_ = count; count += 1; count_ }] = crate::org::apache::commons::lang3::string_utils::StringUtils::SPACE.charAt(0);
				}
				whitespaces_count += 1;
			} else {
				start_whitespaces = false;
				new_chars[{ let count_ = count; count += 1; count_ }] = if actual_char == 160 { 32 } else { actual_char };
				whitespaces_count = 0;
			}
		}
		if start_whitespaces {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return String::new(new_chars, 0, count - (if whitespaces_count > 0 { 1 } else { 0 })).trim();
	}

	/// Finds the n-th index within a CharSequence, handling {@code null}. This method uses {@link String#indexOf(String)} if possible.
	/// <p>
	/// <strong>Note:</strong> The code starts looking for a match at the start of the target, incrementing the starting index by one after each successful match
	/// (unless {@code searchStr} is an empty string in which case the position is never incremented and {@code 0} is returned immediately). This means that
	/// matches may overlap.
	/// </p>
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}.
	/// </p>
	/// <pre>
	/// StringUtils.ordinalIndexOf(null, *, *)          = -1
	/// StringUtils.ordinalIndexOf(*, null, *)          = -1
	/// StringUtils.ordinalIndexOf("", "", *)           = 0
	/// StringUtils.ordinalIndexOf("aabaabaa", "a", 1)  = 0
	/// StringUtils.ordinalIndexOf("aabaabaa", "a", 2)  = 1
	/// StringUtils.ordinalIndexOf("aabaabaa", "b", 1)  = 2
	/// StringUtils.ordinalIndexOf("aabaabaa", "b", 2)  = 5
	/// StringUtils.ordinalIndexOf("aabaabaa", "ab", 1) = 1
	/// StringUtils.ordinalIndexOf("aabaabaa", "ab", 2) = 4
	/// StringUtils.ordinalIndexOf("aabaabaa", "", 1)   = 0
	/// StringUtils.ordinalIndexOf("aabaabaa", "", 2)   = 0
	/// </pre>
	/// <p>
	/// Matches may overlap:
	/// </p>
	/// <pre>
	/// StringUtils.ordinalIndexOf("ababab", "aba", 1)   = 0
	/// StringUtils.ordinalIndexOf("ababab", "aba", 2)   = 2
	/// StringUtils.ordinalIndexOf("ababab", "aba", 3)   = -1
	/// StringUtils.ordinalIndexOf("abababab", "abab", 1) = 0
	/// StringUtils.ordinalIndexOf("abababab", "abab", 2) = 2
	/// StringUtils.ordinalIndexOf("abababab", "abab", 3) = 4
	/// StringUtils.ordinalIndexOf("abababab", "abab", 4) = -1
	/// </pre>
	/// <p>
	/// Note that 'head(CharSequence str, int n)' may be implemented as:
	/// </p>
	/// <pre>
	/// str.substring(0, lastOrdinalIndexOf(str, "\n", n))
	/// </pre>
	/// @param str       the CharSequence to check, may be null.
	/// @param searchStr the CharSequence to find, may be null.
	/// @param ordinal   the n-th {@code searchStr} to find.
	/// @return the n-th index of the search CharSequence, {@code -1} ({@code INDEX_NOT_FOUND}) if no match or {@code null} string input.
	/// @since 2.1
	/// @since 3.0 Changed signature from ordinalIndexOf(String, String, int) to ordinalIndexOf(CharSequence, CharSequence, int)
	pub fn ordinal_index_of(str: &java::lang::CharSequence, search_str: &java::lang::CharSequence, ordinal: i32) -> i32 {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::ordinal_index_of(str, search_str, ordinal, false);
	}

	/// Finds the n-th index within a String, handling {@code null}. This method uses {@link String#indexOf(String)} if possible.
	/// <p>
	/// Note that matches may overlap
	/// <p>
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}.
	/// </p>
	/// @param str       the CharSequence to check, may be null.
	/// @param searchStr the CharSequence to find, may be null.
	/// @param ordinal   the n-th {@code searchStr} to find, overlapping matches are allowed.
	/// @param lastIndex true if lastOrdinalIndexOf() otherwise false if ordinalIndexOf().
	/// @return the n-th index of the search CharSequence, {@code -1} ({@code INDEX_NOT_FOUND}) if no match or {@code null} string input.
	// Shared code between ordinalIndexOf(String, String, int) and lastOrdinalIndexOf(String, String, int)
	fn ordinal_index_of(str: &java::lang::CharSequence, search_str: &java::lang::CharSequence, ordinal: i32, last_index: bool) -> i32 {
		if str == null || search_str == null || ordinal <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		if search_str.length() == 0 {
			return if last_index { str.length() } else { 0 };
		}
		let mut found: i32 = 0;
		// set the initial index beyond the end of the string
		// this is to allow for the initial index decrement/increment
		let mut index: i32 = if last_index { str.length() } else { crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND };
		loop {
			if last_index {
				// step backwards through string
				index = CharSequenceUtils::last_index_of(str, search_str, index - 1);
			} else {
				// step forwards through string
				index = CharSequenceUtils::index_of(str, search_str, index + 1);
			}
			if index < 0 {
				return index;
			}
			found += 1;
			if !(found < ordinal) {
				break;
			}
		}
		return index;
	}

	/// Overlays part of a String with another String.
	/// <p>
	/// A {@code null} string input returns {@code null}. A negative index is treated as zero. An index greater than the string length is treated as the string
	/// length. The start index is always the smaller of the two indices.
	/// </p>
	/// <pre>
	/// StringUtils.overlay(null, *, *, *)            = null
	/// StringUtils.overlay("", "abc", 0, 0)          = "abc"
	/// StringUtils.overlay("abcdef", null, 2, 4)     = "abef"
	/// StringUtils.overlay("abcdef", "", 2, 4)       = "abef"
	/// StringUtils.overlay("abcdef", "", 4, 2)       = "abef"
	/// StringUtils.overlay("abcdef", "zzzz", 2, 4)   = "abzzzzef"
	/// StringUtils.overlay("abcdef", "zzzz", 4, 2)   = "abzzzzef"
	/// StringUtils.overlay("abcdef", "zzzz", -1, 4)  = "zzzzef"
	/// StringUtils.overlay("abcdef", "zzzz", 2, 8)   = "abzzzz"
	/// StringUtils.overlay("abcdef", "zzzz", -2, -3) = "zzzzabcdef"
	/// StringUtils.overlay("abcdef", "zzzz", 8, 10)  = "abcdefzzzz"
	/// </pre>
	/// @param str     the String to do overlaying in, may be null.
	/// @param overlay the String to overlay, may be null.
	/// @param start   the position to start overlaying at.
	/// @param end     the position to stop overlaying before.
	/// @return overlayed String, {@code null} if null String input.
	/// @since 2.0
	pub fn overlay(str: &java::lang::String, overlay: &mut java::lang::String, mut start: i32, mut end: i32) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		if overlay == null {
			overlay = crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let len: i32 = str.length();
		if start < 0 {
			start = 0;
		}
		if start > len {
			start = len;
		}
		if end < 0 {
			end = 0;
		}
		if end > len {
			end = len;
		}
		if start > end {
			/* final */ let temp: i32 = start;
			start = end;
			end = temp;
		}
		return str.substring(0, start) + overlay + str.substring(end);
	}

	/// Prepends the prefix to the start of the string if the string does not already start with any of the prefixes.
	/// <pre>
	/// StringUtils.prependIfMissing(null, null) = null
	/// StringUtils.prependIfMissing("abc", null) = "abc"
	/// StringUtils.prependIfMissing("", "xyz") = "xyz"
	/// StringUtils.prependIfMissing("abc", "xyz") = "xyzabc"
	/// StringUtils.prependIfMissing("xyzabc", "xyz") = "xyzabc"
	/// StringUtils.prependIfMissing("XYZabc", "xyz") = "xyzXYZabc"
	/// </pre>
	/// <p>
	/// With additional prefixes,
	/// </p>
	/// <pre>
	/// StringUtils.prependIfMissing(null, null, null) = null
	/// StringUtils.prependIfMissing("abc", null, null) = "abc"
	/// StringUtils.prependIfMissing("", "xyz", null) = "xyz"
	/// StringUtils.prependIfMissing("abc", "xyz", new CharSequence[]{null}) = "xyzabc"
	/// StringUtils.prependIfMissing("abc", "xyz", "") = "abc"
	/// StringUtils.prependIfMissing("abc", "xyz", "mno") = "xyzabc"
	/// StringUtils.prependIfMissing("xyzabc", "xyz", "mno") = "xyzabc"
	/// StringUtils.prependIfMissing("mnoabc", "xyz", "mno") = "mnoabc"
	/// StringUtils.prependIfMissing("XYZabc", "xyz", "mno") = "xyzXYZabc"
	/// StringUtils.prependIfMissing("MNOabc", "xyz", "mno") = "xyzMNOabc"
	/// </pre>
	/// @param str      The string.
	/// @param prefix   The prefix to prepend to the start of the string.
	/// @param prefixes Additional prefixes that are valid.
	/// @return A new String if prefix was prepended, the same string otherwise.
	/// @since 3.2
	/// @deprecated Use {@link Strings#prependIfMissing(String, CharSequence, CharSequence...) Strings.CS.prependIfMissing(String, CharSequence,
	/// CharSequence...)}.
	pub fn prepend_if_missing(str: &java::lang::String, prefix: &java::lang::CharSequence, prefixes: &[java::lang::CharSequence]) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CS.prepend_if_missing(str, prefix, prefixes);
	}

	/// Prepends the prefix to the start of the string if the string does not already start, case-insensitive, with any of the prefixes.
	/// <pre>
	/// StringUtils.prependIfMissingIgnoreCase(null, null) = null
	/// StringUtils.prependIfMissingIgnoreCase("abc", null) = "abc"
	/// StringUtils.prependIfMissingIgnoreCase("", "xyz") = "xyz"
	/// StringUtils.prependIfMissingIgnoreCase("abc", "xyz") = "xyzabc"
	/// StringUtils.prependIfMissingIgnoreCase("xyzabc", "xyz") = "xyzabc"
	/// StringUtils.prependIfMissingIgnoreCase("XYZabc", "xyz") = "XYZabc"
	/// </pre>
	/// <p>
	/// With additional prefixes,
	/// </p>
	/// <pre>
	/// StringUtils.prependIfMissingIgnoreCase(null, null, null) = null
	/// StringUtils.prependIfMissingIgnoreCase("abc", null, null) = "abc"
	/// StringUtils.prependIfMissingIgnoreCase("", "xyz", null) = "xyz"
	/// StringUtils.prependIfMissingIgnoreCase("abc", "xyz", new CharSequence[]{null}) = "xyzabc"
	/// StringUtils.prependIfMissingIgnoreCase("abc", "xyz", "") = "abc"
	/// StringUtils.prependIfMissingIgnoreCase("abc", "xyz", "mno") = "xyzabc"
	/// StringUtils.prependIfMissingIgnoreCase("xyzabc", "xyz", "mno") = "xyzabc"
	/// StringUtils.prependIfMissingIgnoreCase("mnoabc", "xyz", "mno") = "mnoabc"
	/// StringUtils.prependIfMissingIgnoreCase("XYZabc", "xyz", "mno") = "XYZabc"
	/// StringUtils.prependIfMissingIgnoreCase("MNOabc", "xyz", "mno") = "MNOabc"
	/// </pre>
	/// @param str      The string.
	/// @param prefix   The prefix to prepend to the start of the string.
	/// @param prefixes Additional prefixes that are valid (optional).
	/// @return A new String if prefix was prepended, the same string otherwise.
	/// @since 3.2
	/// @deprecated Use {@link Strings#prependIfMissing(String, CharSequence, CharSequence...) Strings.CI.prependIfMissing(String, CharSequence,
	/// CharSequence...)}.
	pub fn prepend_if_missing_ignore_case(str: &java::lang::String, prefix: &java::lang::CharSequence, prefixes: &[java::lang::CharSequence]) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CI.prepend_if_missing(str, prefix, prefixes);
	}

	/// Removes all occurrences of a character from within the source string.
	/// <p>
	/// A {@code null} source string will return {@code null}. An empty ("") source string will return the empty string.
	/// </p>
	/// <pre>
	/// StringUtils.remove(null, *)       = null
	/// StringUtils.remove("", *)         = ""
	/// StringUtils.remove("queued", 'u') = "qeed"
	/// StringUtils.remove("queued", 'z') = "queued"
	/// </pre>
	/// @param str    the source String to search, may be null.
	/// @param remove the char to search for and remove, may be null.
	/// @return the substring with the char removed if found, {@code null} if null String input.
	/// @since 2.1
	pub fn remove(str: &java::lang::String, remove: u16) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) || str.indexOf(remove) == crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
			return str;
		}
		/* final */ let chars: [char; _] = str.toCharArray();
		let mut pos: i32 = 0;
		for i in 0..chars.length {
			if chars[i] != remove {
				chars[{ let pos_ = pos; pos += 1; pos_ }] = chars[i];
			}
		}
		return String::new(chars, 0, pos);
	}

	/// Removes all occurrences of a substring from within the source string.
	/// <p>
	/// A {@code null} source string will return {@code null}. An empty ("") source string will return the empty string. A {@code null} remove string will return
	/// the source string. An empty ("") remove string will return the source string.
	/// </p>
	/// <pre>
	/// StringUtils.remove(null, *)        = null
	/// StringUtils.remove("", *)          = ""
	/// StringUtils.remove(*, null)        = *
	/// StringUtils.remove(*, "")          = *
	/// StringUtils.remove("queued", "ue") = "qd"
	/// StringUtils.remove("queued", "zz") = "queued"
	/// </pre>
	/// @param str    the source String to search, may be null.
	/// @param remove the String to search for and remove, may be null.
	/// @return the substring with the string removed if found, {@code null} if null String input.
	/// @since 2.1
	/// @deprecated Use {@link Strings#remove(String, String) Strings.CS.remove(String, String)}.
	pub fn remove(str: &java::lang::String, remove: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CS.remove(str, remove);
	}

	/// Removes each substring of the text String that matches the given regular expression.
	/// This method is a {@code null} safe equivalent to:
	/// <ul>
	/// <li>{@code text.replaceAll(regex, StringUtils.EMPTY)}</li>
	/// <li>{@code Pattern.compile(regex).matcher(text).replaceAll(StringUtils.EMPTY)}</li>
	/// </ul>
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <p>
	/// Unlike in the {@link #removePattern(String, String)} method, the {@link Pattern#DOTALL} option is NOT automatically added. To use the DOTALL option
	/// prepend {@code "(?s)"} to the regex. DOTALL is also known as single-line mode in Perl.
	/// </p>
	/// <pre>{@code
	/// StringUtils.removeAll(null, *)      = null
	/// StringUtils.removeAll("any", (String) null)  = "any"
	/// StringUtils.removeAll("any", "")    = "any"
	/// StringUtils.removeAll("any", ".*")  = ""
	/// StringUtils.removeAll("any", ".+")  = ""
	/// StringUtils.removeAll("abc", ".?")  = ""
	/// StringUtils.removeAll("A<__>\n<__>B", "<.*>")      = "A\nB"
	/// StringUtils.removeAll("A<__>\n<__>B", "(?s)<.*>")  = "AB"
	/// StringUtils.removeAll("ABCabc123abc", "[a-z]")     = "ABC123"
	/// }</pre>
	/// @param text  text to remove from, may be null.
	/// @param regex the regular expression to which this string is to be matched.
	/// @return the text with any removes processed, {@code null} if null String input.
	/// @throws java.util.regex.PatternSyntaxException if the regular expression's syntax is invalid.
	/// @see #replaceAll(String, String, String)
	/// @see #removePattern(String, String)
	/// @see String#replaceAll(String, String)
	/// @see java.util.regex.Pattern
	/// @see java.util.regex.Pattern#DOTALL
	/// @since 3.5
	/// @deprecated Use {@link RegExUtils#removeAll(String, String)}.
	pub fn remove_all(text: &java::lang::String, regex: &java::lang::String) -> java::lang::String {
		return RegExUtils::remove_all(text, regex);
	}

	/// Removes a substring only if it is at the end of a source string, otherwise returns the source string.
	/// <p>
	/// A {@code null} source string will return {@code null}. An empty ("") source string will return the empty string. A {@code null} search string will return
	/// the source string.
	/// </p>
	/// <pre>
	/// StringUtils.removeEnd(null, *)      = null
	/// StringUtils.removeEnd("", *)        = ""
	/// StringUtils.removeEnd(*, null)      = *
	/// StringUtils.removeEnd("www.domain.com", ".com.")  = "www.domain.com"
	/// StringUtils.removeEnd("www.domain.com", ".com")   = "www.domain"
	/// StringUtils.removeEnd("www.domain.com", "domain") = "www.domain.com"
	/// StringUtils.removeEnd("abc", "")    = "abc"
	/// </pre>
	/// @param str    the source String to search, may be null.
	/// @param remove the String to search for and remove, may be null.
	/// @return the substring with the string removed if found, {@code null} if null String input.
	/// @since 2.1
	/// @deprecated Use {@link Strings#removeEnd(String, CharSequence) Strings.CS.removeEnd(String, CharSequence)}.
	pub fn remove_end(str: &java::lang::String, remove: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CS.remove_end(str, remove);
	}

	/// Case-insensitive removal of a substring if it is at the end of a source string, otherwise returns the source string.
	/// <p>
	/// A {@code null} source string will return {@code null}. An empty ("") source string will return the empty string. A {@code null} search string will return
	/// the source string.
	/// </p>
	/// <pre>
	/// StringUtils.removeEndIgnoreCase(null, *)      = null
	/// StringUtils.removeEndIgnoreCase("", *)        = ""
	/// StringUtils.removeEndIgnoreCase(*, null)      = *
	/// StringUtils.removeEndIgnoreCase("www.domain.com", ".com.")  = "www.domain.com"
	/// StringUtils.removeEndIgnoreCase("www.domain.com", ".com")   = "www.domain"
	/// StringUtils.removeEndIgnoreCase("www.domain.com", "domain") = "www.domain.com"
	/// StringUtils.removeEndIgnoreCase("abc", "")    = "abc"
	/// StringUtils.removeEndIgnoreCase("www.domain.com", ".COM") = "www.domain"
	/// StringUtils.removeEndIgnoreCase("www.domain.COM", ".com") = "www.domain"
	/// </pre>
	/// @param str    the source String to search, may be null.
	/// @param remove the String to search for (case-insensitive) and remove, may be null.
	/// @return the substring with the string removed if found, {@code null} if null String input.
	/// @since 2.4
	/// @deprecated Use {@link Strings#removeEnd(String, CharSequence) Strings.CI.removeEnd(String, CharSequence)}.
	pub fn remove_end_ignore_case(str: &java::lang::String, remove: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CI.remove_end(str, remove);
	}

	/// Removes the first substring of the text string that matches the given regular expression.
	/// This method is a {@code null} safe equivalent to:
	/// <ul>
	/// <li>{@code text.replaceFirst(regex, StringUtils.EMPTY)}</li>
	/// <li>{@code Pattern.compile(regex).matcher(text).replaceFirst(StringUtils.EMPTY)}</li>
	/// </ul>
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <p>
	/// The {@link Pattern#DOTALL} option is NOT automatically added. To use the DOTALL option prepend {@code "(?s)"} to the regex. DOTALL is also known as
	/// single-line mode in Perl.
	/// </p>
	/// <pre>{@code
	/// StringUtils.removeFirst(null, *)      = null
	/// StringUtils.removeFirst("any", (String) null)  = "any"
	/// StringUtils.removeFirst("any", "")    = "any"
	/// StringUtils.removeFirst("any", ".*")  = ""
	/// StringUtils.removeFirst("any", ".+")  = ""
	/// StringUtils.removeFirst("abc", ".?")  = "bc"
	/// StringUtils.removeFirst("A<__>\n<__>B", "<.*>")      = "A\n<__>B"
	/// StringUtils.removeFirst("A<__>\n<__>B", "(?s)<.*>")  = "AB"
	/// StringUtils.removeFirst("ABCabc123", "[a-z]")          = "ABCbc123"
	/// StringUtils.removeFirst("ABCabc123abc", "[a-z]+")      = "ABC123abc"
	/// }</pre>
	/// @param text  text to remove from, may be null.
	/// @param regex the regular expression to which this string is to be matched.
	/// @return the text with the first replacement processed, {@code null} if null String input.
	/// @throws java.util.regex.PatternSyntaxException if the regular expression's syntax is invalid.
	/// @see #replaceFirst(String, String, String)
	/// @see String#replaceFirst(String, String)
	/// @see java.util.regex.Pattern
	/// @see java.util.regex.Pattern#DOTALL
	/// @since 3.5
	/// @deprecated Use {@link RegExUtils#replaceFirst(String, String, String) RegExUtils.replaceFirst(String, String, EMPTY)}.
	pub fn remove_first(text: &java::lang::String, regex: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::replace_first(text, regex, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
	}

	/// Case-insensitive removal of all occurrences of a substring from within the source string.
	/// <p>
	/// A {@code null} source string will return {@code null}. An empty ("") source string will return the empty string. A {@code null} remove string will return
	/// the source string. An empty ("") remove string will return the source string.
	/// </p>
	/// <pre>
	/// StringUtils.removeIgnoreCase(null, *)        = null
	/// StringUtils.removeIgnoreCase("", *)          = ""
	/// StringUtils.removeIgnoreCase(*, null)        = *
	/// StringUtils.removeIgnoreCase(*, "")          = *
	/// StringUtils.removeIgnoreCase("queued", "ue") = "qd"
	/// StringUtils.removeIgnoreCase("queued", "zz") = "queued"
	/// StringUtils.removeIgnoreCase("quEUed", "UE") = "qd"
	/// StringUtils.removeIgnoreCase("queued", "zZ") = "queued"
	/// </pre>
	/// @param str    the source String to search, may be null.
	/// @param remove the String to search for (case-insensitive) and remove, may be null.
	/// @return the substring with the string removed if found, {@code null} if null String input.
	/// @since 3.5
	/// @deprecated Use {@link Strings#remove(String, String) Strings.CI.remove(String, String)}.
	pub fn remove_ignore_case(str: &java::lang::String, remove: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CI.remove(str, remove);
	}

	/// Removes each substring of the source String that matches the given regular expression using the DOTALL option.
	/// This call is a {@code null} safe equivalent to:
	/// <ul>
	/// <li>{@code source.replaceAll(&quot;(?s)&quot; + regex, StringUtils.EMPTY)}</li>
	/// <li>{@code Pattern.compile(regex, Pattern.DOTALL).matcher(source).replaceAll(StringUtils.EMPTY)}</li>
	/// </ul>
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <pre>{@code
	/// StringUtils.removePattern(null, *)       = null
	/// StringUtils.removePattern("any", (String) null)   = "any"
	/// StringUtils.removePattern("A<__>\n<__>B", "<.*>")  = "AB"
	/// StringUtils.removePattern("ABCabc123", "[a-z]")    = "ABC123"
	/// }</pre>
	/// @param source the source string.
	/// @param regex  the regular expression to which this string is to be matched.
	/// @return The resulting {@link String}.
	/// @see #replacePattern(String, String, String)
	/// @see String#replaceAll(String, String)
	/// @see Pattern#DOTALL
	/// @since 3.2
	/// @since 3.5 Changed {@code null} reference passed to this method is a no-op.
	/// @deprecated Use {@link RegExUtils#removePattern(CharSequence, String)}.
	pub fn remove_pattern(source: &java::lang::String, regex: &java::lang::String) -> java::lang::String {
		return RegExUtils::remove_pattern(source, regex);
	}

	/// Removes a char only if it is at the beginning of a source string, otherwise returns the source string.
	/// <p>
	/// A {@code null} source string will return {@code null}. An empty ("") source string will return the empty string. A {@code null} search char will return
	/// the source string.
	/// </p>
	/// <pre>
	/// StringUtils.removeStart(null, *)      = null
	/// StringUtils.removeStart("", *)        = ""
	/// StringUtils.removeStart(*, null)      = *
	/// StringUtils.removeStart("/path", '/') = "path"
	/// StringUtils.removeStart("path", '/')  = "path"
	/// StringUtils.removeStart("path", 0)    = "path"
	/// </pre>
	/// @param str    the source String to search, may be null.
	/// @param remove the char to search for and remove.
	/// @return the substring with the char removed if found, {@code null} if null String input.
	/// @since 3.13.0
	pub fn remove_start(str: &java::lang::String, remove: u16) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) {
			return str;
		}
		return if str.charAt(0) == remove { str.substring(1) } else { str };
	}

	/// Removes a substring only if it is at the beginning of a source string, otherwise returns the source string.
	/// <p>
	/// A {@code null} source string will return {@code null}. An empty ("") source string will return the empty string. A {@code null} search string will return
	/// the source string.
	/// </p>
	/// <pre>
	/// StringUtils.removeStart(null, *)                    = null
	/// StringUtils.removeStart("", *)                      = ""
	/// StringUtils.removeStart(*, null)                    = *
	/// StringUtils.removeStart("www.domain.com", "www.")   = "domain.com"
	/// StringUtils.removeStart("domain.com", "www.")       = "domain.com"
	/// StringUtils.removeStart("www.domain.com", "domain") = "www.domain.com"
	/// StringUtils.removeStart("abc", "")                  = "abc"
	/// </pre>
	/// @param str    the source String to search, may be null.
	/// @param remove the String to search for and remove, may be null.
	/// @return the substring with the string removed if found, {@code null} if null String input.
	/// @since 2.1
	/// @deprecated Use {@link Strings#removeStart(String, CharSequence) Strings.CS.removeStart(String, CharSequence)}.
	pub fn remove_start(str: &java::lang::String, remove: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CS.remove_start(str, remove);
	}

	/// Case-insensitive removal of a substring if it is at the beginning of a source string, otherwise returns the source string.
	/// <p>
	/// A {@code null} source string will return {@code null}. An empty ("") source string will return the empty string. A {@code null} search string will return
	/// the source string.
	/// </p>
	/// <pre>
	/// StringUtils.removeStartIgnoreCase(null, *)                    = null
	/// StringUtils.removeStartIgnoreCase("", *)                      = ""
	/// StringUtils.removeStartIgnoreCase(*, null)                    = *
	/// StringUtils.removeStartIgnoreCase("www.domain.com", "www.")   = "domain.com"
	/// StringUtils.removeStartIgnoreCase("www.domain.com", "WWW.")   = "domain.com"
	/// StringUtils.removeStartIgnoreCase("domain.com", "www.")       = "domain.com"
	/// StringUtils.removeStartIgnoreCase("www.domain.com", "domain") = "www.domain.com"
	/// StringUtils.removeStartIgnoreCase("abc", "")                  = "abc"
	/// </pre>
	/// @param str    the source String to search, may be null.
	/// @param remove the String to search for (case-insensitive) and remove, may be null.
	/// @return the substring with the string removed if found, {@code null} if null String input.
	/// @since 2.4
	/// @deprecated Use {@link Strings#removeStart(String, CharSequence) Strings.CI.removeStart(String, CharSequence)}.
	pub fn remove_start_ignore_case(str: &java::lang::String, remove: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CI.remove_start(str, remove);
	}

	/// Returns padding using the specified delimiter repeated to a given length.
	/// <pre>
	/// StringUtils.repeat('e', 0)  = ""
	/// StringUtils.repeat('e', 3)  = "eee"
	/// StringUtils.repeat('e', -2) = ""
	/// </pre>
	/// <p>
	/// Note: this method does not support padding with <a href="https://www.unicode.org/glossary/#supplementary_character">Unicode Supplementary Characters</a>
	/// as they require a pair of {@code char}s to be represented. If you are needing to support full I18N of your applications consider using
	/// {@link #repeat(String, int)} instead.
	/// </p>
	/// @param repeat character to repeat.
	/// @param count  number of times to repeat char, negative treated as zero.
	/// @return String with repeated character.
	/// @see #repeat(String, int)
	pub fn repeat(repeat: u16, count: i32) -> java::lang::String {
		if count <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return String::new(&ArrayFill::fill(&[None; count], repeat));
	}

	/// Repeats a String {@code repeat} times to form a new String.
	/// <pre>
	/// StringUtils.repeat(null, 2) = null
	/// StringUtils.repeat("", 0)   = ""
	/// StringUtils.repeat("", 2)   = ""
	/// StringUtils.repeat("a", 3)  = "aaa"
	/// StringUtils.repeat("ab", 2) = "abab"
	/// StringUtils.repeat("a", -2) = ""
	/// </pre>
	/// @param repeat the String to repeat, may be null.
	/// @param count  number of times to repeat str, negative treated as zero.
	/// @return a new String consisting of the original String repeated, {@code null} if null String input.
	pub fn repeat(repeat: &java::lang::String, count: i32) -> java::lang::String {
		// Performance tuned for 2.0 (JDK1.4)
		if repeat == null {
			unimplemented!();
		}
		if count <= 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let input_length: i32 = repeat.length();
		if count == 1 || input_length == 0 {
			return repeat;
		}
		if input_length == 1 && count <= crate::org::apache::commons::lang3::string_utils::StringUtils::PAD_LIMIT {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::repeat(&repeat.charAt(0), count);
		}
		/* final */ let output_length: i32 = input_length * count;
		match input_length {
			1 => crate::org::apache::commons::lang3::string_utils::StringUtils::repeat(&repeat.charAt(0), count),
			2 => {
				/* final */ let ch0: char = repeat.charAt(0);
				/* final */ let ch1: char = repeat.charAt(1);
				/* final */ let output2: [Option<char>; output_length] = [None; output_length];
				{
					let mut i: i32 = count * 2 - 2;
					while i >= 0 {
						output2[i] = ch0;
						output2[i + 1] = ch1;
						i -= 1;
						i -= 1;
					}
				}
				return String::new(output2);
			},
			_ => {
				/* final */ let buf: StringBuilder = StringBuilder::new(output_length);
				for i in 0..count {
					buf.append(repeat);
				}
				return buf.toString();
			}
		}
	}

	/// Repeats a String {@code repeat} times to form a new String, with a String separator injected each time.
	/// <pre>
	/// StringUtils.repeat(null, null, 2) = null
	/// StringUtils.repeat(null, "x", 2)  = null
	/// StringUtils.repeat("", null, 0)   = ""
	/// StringUtils.repeat("", "", 2)     = ""
	/// StringUtils.repeat("", "x", 3)    = "xx"
	/// StringUtils.repeat("?", ", ", 3)  = "?, ?, ?"
	/// </pre>
	/// @param repeat    the String to repeat, may be null.
	/// @param separator the String to inject, may be null.
	/// @param count     number of times to repeat str, negative treated as zero.
	/// @return a new String consisting of the original String repeated, {@code null} if null String input.
	/// @since 2.5
	pub fn repeat(repeat: &java::lang::String, separator: &java::lang::String, count: i32) -> java::lang::String {
		if repeat == null || separator == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::repeat(repeat, count);
		}
		// given that repeat(String, int) is quite optimized, better to rely on it than try and splice this into it
		/* final */ let result: String = crate::org::apache::commons::lang3::string_utils::StringUtils::repeat(repeat + separator, count);
		return crate::org::apache::commons::lang3::strings::CS.remove_end(result, separator);
	}

	/// Replaces all occurrences of a String within another String.
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <pre>
	/// StringUtils.replace(null, *, *)        = null
	/// StringUtils.replace("", *, *)          = ""
	/// StringUtils.replace("any", null, *)    = "any"
	/// StringUtils.replace("any", *, null)    = "any"
	/// StringUtils.replace("any", "", *)      = "any"
	/// StringUtils.replace("aba", "a", null)  = "aba"
	/// StringUtils.replace("aba", "a", "")    = "b"
	/// StringUtils.replace("aba", "a", "z")   = "zbz"
	/// </pre>
	/// @param text         text to search and replace in, may be null.
	/// @param searchString the String to search for, may be null.
	/// @param replacement  the String to replace it with, may be null.
	/// @return the text with any replacements processed, {@code null} if null String input.
	/// @see #replace(String text, String searchString, String replacement, int max)
	/// @deprecated Use {@link Strings#replace(String, String, String) Strings.CS.replace(String, String, String)}.
	pub fn replace(text: &java::lang::String, search_string: &java::lang::String, replacement: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CS.replace(text, search_string, replacement);
	}

	/// Replaces a String with another String inside a larger String, for the first {@code max} values of the search String.
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <pre>
	/// StringUtils.replace(null, *, *, *)         = null
	/// StringUtils.replace("", *, *, *)           = ""
	/// StringUtils.replace("any", null, *, *)     = "any"
	/// StringUtils.replace("any", *, null, *)     = "any"
	/// StringUtils.replace("any", "", *, *)       = "any"
	/// StringUtils.replace("any", *, *, 0)        = "any"
	/// StringUtils.replace("abaa", "a", null, -1) = "abaa"
	/// StringUtils.replace("abaa", "a", "", -1)   = "b"
	/// StringUtils.replace("abaa", "a", "z", 0)   = "abaa"
	/// StringUtils.replace("abaa", "a", "z", 1)   = "zbaa"
	/// StringUtils.replace("abaa", "a", "z", 2)   = "zbza"
	/// StringUtils.replace("abaa", "a", "z", -1)  = "zbzz"
	/// </pre>
	/// @param text         text to search and replace in, may be null.
	/// @param searchString the String to search for, may be null.
	/// @param replacement  the String to replace it with, may be null.
	/// @param max          maximum number of values to replace, or {@code -1} if no maximum.
	/// @return the text with any replacements processed, {@code null} if null String input.
	/// @deprecated Use {@link Strings#replace(String, String, String, int) Strings.CS.replace(String, String, String, int)}.
	pub fn replace(text: &java::lang::String, search_string: &java::lang::String, replacement: &java::lang::String, max: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CS.replace(text, search_string, replacement, max);
	}

	/// Replaces each substring of the text String that matches the given regular expression with the given replacement.
	/// This method is a {@code null} safe equivalent to:
	/// <ul>
	/// <li>{@code text.replaceAll(regex, replacement)}</li>
	/// <li>{@code Pattern.compile(regex).matcher(text).replaceAll(replacement)}</li>
	/// </ul>
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <p>
	/// Unlike in the {@link #replacePattern(String, String, String)} method, the {@link Pattern#DOTALL} option is NOT automatically added. To use the DOTALL
	/// option prepend {@code "(?s)"} to the regex. DOTALL is also known as single-line mode in Perl.
	/// </p>
	/// <pre>{@code
	/// StringUtils.replaceAll(null, *, *)                                         = null
	/// StringUtils.replaceAll("any", (String) null, *)                            = "any"
	/// StringUtils.replaceAll("any", *, null)                                     = "any"
	/// StringUtils.replaceAll("", "", "zzz")                                      = "zzz"
	/// StringUtils.replaceAll("", ".*", "zzz")                                    = "zzz"
	/// StringUtils.replaceAll("", ".+", "zzz")                                    = ""
	/// StringUtils.replaceAll("abc", "", "ZZ")                                    = "ZZaZZbZZcZZ"
	/// StringUtils.replaceAll("<__>\n<__>", "<.*>", "z")                          = "z\nz"
	/// StringUtils.replaceAll("<__>\n<__>", "(?s)<.*>", "z")                      = "z"
	/// StringUtils.replaceAll("ABCabc123", "[a-z]", "_")                          = "ABC___123"
	/// StringUtils.replaceAll("ABCabc123", "[^A-Z0-9]+", "_")                     = "ABC_123"
	/// StringUtils.replaceAll("ABCabc123", "[^A-Z0-9]+", "")                      = "ABC123"
	/// StringUtils.replaceAll("Lorem ipsum  dolor   sit", "( +)([a-z]+)", "_$2")  = "Lorem_ipsum_dolor_sit"
	/// }</pre>
	/// @param text        text to search and replace in, may be null.
	/// @param regex       the regular expression to which this string is to be matched.
	/// @param replacement the string to be substituted for each match.
	/// @return the text with any replacements processed, {@code null} if null String input.
	/// @throws java.util.regex.PatternSyntaxException if the regular expression's syntax is invalid.
	/// @see #replacePattern(String, String, String)
	/// @see String#replaceAll(String, String)
	/// @see java.util.regex.Pattern
	/// @see java.util.regex.Pattern#DOTALL
	/// @since 3.5
	/// @deprecated Use {@link RegExUtils#replaceAll(String, String, String)}.
	pub fn replace_all(text: &java::lang::String, regex: &java::lang::String, replacement: &java::lang::String) -> java::lang::String {
		return RegExUtils::replace_all(text, regex, replacement);
	}

	/// Replaces all occurrences of a character in a String with another. This is a null-safe version of {@link String#replace(char, char)}.
	/// <p>
	/// A {@code null} string input returns {@code null}. An empty ("") string input returns an empty string.
	/// </p>
	/// <pre>
	/// StringUtils.replaceChars(null, *, *)        = null
	/// StringUtils.replaceChars("", *, *)          = ""
	/// StringUtils.replaceChars("abcba", 'b', 'y') = "aycya"
	/// StringUtils.replaceChars("abcba", 'z', 'y') = "abcba"
	/// </pre>
	/// @param str         String to replace characters in, may be null.
	/// @param searchChar  the character to search for, may be null.
	/// @param replaceChar the character to replace, may be null.
	/// @return modified String, {@code null} if null string input.
	/// @since 2.0
	pub fn replace_chars(str: &java::lang::String, search_char: u16, replace_char: u16) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		return str.replace(search_char, replace_char);
	}

	/// Replaces multiple characters in a String in one go. This method can also be used to delete characters.
	/// <p>
	/// For example:<br>
	/// {@code replaceChars(&quot;hello&quot;, &quot;ho&quot;, &quot;jy&quot;) = jelly}.
	/// </p>
	/// <p>
	/// A {@code null} string input returns {@code null}. An empty ("") string input returns an empty string. A null or empty set of search characters returns
	/// the input string.
	/// </p>
	/// <p>
	/// The length of the search characters should normally equal the length of the replace characters. If the search characters is longer, then the extra search
	/// characters are deleted. If the search characters is shorter, then the extra replace characters are ignored.
	/// </p>
	/// <pre>
	/// StringUtils.replaceChars(null, *, *)           = null
	/// StringUtils.replaceChars("", *, *)             = ""
	/// StringUtils.replaceChars("abc", null, *)       = "abc"
	/// StringUtils.replaceChars("abc", "", *)         = "abc"
	/// StringUtils.replaceChars("abc", "b", null)     = "ac"
	/// StringUtils.replaceChars("abc", "b", "")       = "ac"
	/// StringUtils.replaceChars("abcba", "bc", "yz")  = "ayzya"
	/// StringUtils.replaceChars("abcba", "bc", "y")   = "ayya"
	/// StringUtils.replaceChars("abcba", "bc", "yzx") = "ayzya"
	/// </pre>
	/// @param str          String to replace characters in, may be null.
	/// @param searchChars  a set of characters to search for, may be null.
	/// @param replaceChars a set of characters to replace, may be null.
	/// @return modified String, {@code null} if null string input.
	/// @since 2.0
	pub fn replace_chars(str: &java::lang::String, search_chars: &java::lang::String, replace_chars: &mut java::lang::String) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) || crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(search_chars) {
			return str;
		}
		replace_chars = ObjectUtils::to_string(replace_chars);
		let mut modified: bool = false;
		/* final */ let replace_chars_length: i32 = replace_chars.length();
		/* final */ let str_length: i32 = str.length();
		/* final */ let buf: StringBuilder = StringBuilder::new(str_length);
		for i in 0..str_length {
			/* final */ let ch: char = str.charAt(i);
			/* final */ let index: i32 = search_chars.indexOf(ch);
			if index >= 0 {
				modified = true;
				if index < replace_chars_length {
					buf.append(&replace_chars.charAt(index));
				}
			} else {
				buf.append(ch);
			}
		}
		if modified {
			return buf.toString();
		}
		return str;
	}

	/// Replaces all occurrences of Strings within another String.
	/// <p>
	/// A {@code null} reference passed to this method is a no-op, or if any "search string" or "string to replace" is null, that replace will be ignored. This
	/// will not repeat. For repeating replaces, call the overloaded method.
	/// </p>
	/// <pre>
	/// StringUtils.replaceEach(null, *, *)                                                = null
	/// StringUtils.replaceEach("", *, *)                                                  = ""
	/// StringUtils.replaceEach("aba", null, null)                                         = "aba"
	/// StringUtils.replaceEach("aba", new String[0], null)                                = "aba"
	/// StringUtils.replaceEach("aba", null, new String[0])                                = "aba"
	/// StringUtils.replaceEach("aba", new String[]{"a"}, null)                            = "aba"
	/// StringUtils.replaceEach("aba", new String[]{"a"}, new String[]{""})                = "b"
	/// StringUtils.replaceEach("aba", new String[]{null}, new String[]{"a"})              = "aba"
	/// StringUtils.replaceEach("abcde", new String[]{"ab", "d"}, new String[]{"w", "t"})  = "wcte"
	/// (example of how it does not repeat)
	/// StringUtils.replaceEach("abcde", new String[]{"ab", "d"}, new String[]{"d", "t"})  = "dcte"
	/// </pre>
	/// @param text            text to search and replace in, no-op if null.
	/// @param searchList      the Strings to search for, no-op if null.
	/// @param replacementList the Strings to replace them with, no-op if null.
	/// @return the text with any replacements processed, {@code null} if null String input.
	/// @throws IllegalArgumentException if the lengths of the arrays are not the same (null is ok, and/or size 0).
	/// @since 2.4
	pub fn replace_each(text: &java::lang::String, search_list: &[java::lang::String], replacement_list: &[java::lang::String]) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::replace_each(text, search_list, replacement_list, false, 0)?;
	}

	/// Replace all occurrences of Strings within another String. This is a private recursive helper method for
	/// {@link #replaceEachRepeatedly(String, String[], String[])} and {@link #replaceEach(String, String[], String[])}
	/// <p>
	/// A {@code null} reference passed to this method is a no-op, or if any "search string" or "string to replace" is null, that replace will be ignored.
	/// </p>
	/// <pre>
	/// StringUtils.replaceEach(null, *, *, *, *)                                                     = null
	/// StringUtils.replaceEach("", *, *, *, *)                                                       = ""
	/// StringUtils.replaceEach("aba", null, null, *, *)                                              = "aba"
	/// StringUtils.replaceEach("aba", new String[0], null, *, *)                                     = "aba"
	/// StringUtils.replaceEach("aba", null, new String[0], *, *)                                     = "aba"
	/// StringUtils.replaceEach("aba", new String[]{"a"}, null, *, *)                                 = "aba"
	/// StringUtils.replaceEach("aba", new String[]{"a"}, new String[]{""}, *, >=0)                   = "b"
	/// StringUtils.replaceEach("aba", new String[]{null}, new String[]{"a"}, *, >=0)                 = "aba"
	/// StringUtils.replaceEach("abcde", new String[]{"ab", "d"}, new String[]{"w", "t"}, *, >=0)     = "wcte"
	/// (example of how it repeats)
	/// StringUtils.replaceEach("abcde", new String[]{"ab", "d"}, new String[]{"d", "t"}, false, >=0) = "dcte"
	/// StringUtils.replaceEach("abcde", new String[]{"ab", "d"}, new String[]{"d", "t"}, true, >=2)  = "tcte"
	/// StringUtils.replaceEach("abcde", new String[]{"ab", "d"}, new String[]{"d", "ab"}, *, *)      = IllegalStateException
	/// </pre>
	/// @param text            text to search and replace in, no-op if null.
	/// @param searchList      the Strings to search for, no-op if null.
	/// @param replacementList the Strings to replace them with, no-op if null.
	/// @param repeat          if true, then replace repeatedly until there are no more possible replacements or timeToLive < 0.
	/// @param timeToLive      if less than 0 then there is a circular reference and endless loop.
	/// @return the text with any replacements processed, {@code null} if null String input.
	/// @throws IllegalStateException    if the search is repeating and there is an endless loop due to outputs of one being inputs to another.
	/// @throws IllegalArgumentException if the lengths of the arrays are not the same (null is ok, and/or size 0).
	/// @since 2.4
	fn replace_each(text: &java::lang::String, search_list: &[java::lang::String], replacement_list: &[java::lang::String], repeat: bool, time_to_live: i32) -> java::lang::String {
		// let me know if there are performance requests, we can create a harness to measure
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(text) || ArrayUtils::is_empty(search_list) || ArrayUtils::is_empty(replacement_list) {
			return text;
		}
		// if recursing, this shouldn't be less than 0
		if time_to_live < 0 {
			return Err(IllegalStateException::new("Aborting to protect against StackOverflowError - " + "output of one loop is the input of another"));
		}
		/* final */ let search_length: i32 = search_list.length;
		/* final */ let replacement_length: i32 = replacement_list.length;
		// make sure lengths are ok, these need to be equal
		if search_length != replacement_length {
			return Err(IllegalArgumentException::new("Search and Replace array lengths don't match: " + search_length + " vs " + replacement_length));
		}
		// keep track of which still have matches
		/* final */ let no_more_matches_for_repl_index: [bool; search_length] = [false; search_length];
		// index on index that the match was found
		let mut text_index: i32 = -1;
		let mut replace_index: i32 = -1;
		let mut temp_index: i32;
		// NOTE: logic duplicated below START
		for i in 0..search_length {
			if no_more_matches_for_repl_index[i] || crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(search_list[i]) || replacement_list[i] == null {
				continue;
			}
			temp_index = text.indexOf(search_list[i]);
			// see if we need to keep searching for this
			if temp_index == -1 {
				no_more_matches_for_repl_index[i] = true;
			} else if text_index == -1 || temp_index < text_index {
				text_index = temp_index;
				replace_index = i;
			}
		}
		// no search strings found, we are done
		if text_index == -1 {
			return text;
		}
		let mut start: i32 = 0;
		// get a good guess on the size of the result buffer so it doesn't have to double if it goes over a bit
		let mut increase: i32 = 0;
		// count the replacement text elements that are larger than their corresponding text being replaced
		for i in 0..search_list.length {
			if search_list[i] == null || replacement_list[i] == null {
				continue;
			}
			/* final */ let greater: i32 = replacement_list[i].length() - search_list[i].length();
			if greater > 0 {
				// assume 3 matches
				increase += 3 * greater;
			}
		}
		// have upper-bound at 20% increase, then let Java take over
		increase = Math::min(increase, text.length() / 5);
		/* final */ let buf: StringBuilder = StringBuilder::new(text.length() + increase);
		while text_index != -1 {
			for i in start..text_index {
				buf.append(&text.charAt(i));
			}
			buf.append(replacement_list[replace_index]);
			start = text_index + search_list[replace_index].length();
			text_index = -1;
			replace_index = -1;
			// NOTE: logic mostly duplicated above START
			for i in 0..search_length {
				if no_more_matches_for_repl_index[i] || crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(search_list[i]) || replacement_list[i] == null {
					continue;
				}
				temp_index = text.indexOf(search_list[i], start);
				// see if we need to keep searching for this
				if temp_index == -1 {
					no_more_matches_for_repl_index[i] = true;
				} else if text_index == -1 || temp_index < text_index {
					text_index = temp_index;
					replace_index = i;
				}
			}
		// NOTE: logic duplicated above END
		}
		/* final */ let text_length: i32 = text.length();
		for i in start..text_length {
			buf.append(&text.charAt(i));
		}
		/* final */ let result: String = buf.toString();
		if !repeat {
			return result;
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::replace_each(result, search_list, replacement_list, repeat, time_to_live - 1)?;
	}

	/// Replaces all occurrences of Strings within another String.
	/// <p>
	/// A {@code null} reference passed to this method is a no-op, or if any "search string" or "string to replace" is null, that replace will be ignored.
	/// </p>
	/// <pre>
	/// StringUtils.replaceEachRepeatedly(null, *, *)                                                = null
	/// StringUtils.replaceEachRepeatedly("", *, *)                                                  = ""
	/// StringUtils.replaceEachRepeatedly("aba", null, null)                                         = "aba"
	/// StringUtils.replaceEachRepeatedly("aba", new String[0], null)                                = "aba"
	/// StringUtils.replaceEachRepeatedly("aba", null, new String[0])                                = "aba"
	/// StringUtils.replaceEachRepeatedly("aba", new String[]{"a"}, null)                            = "aba"
	/// StringUtils.replaceEachRepeatedly("aba", new String[]{"a"}, new String[]{""})                = "b"
	/// StringUtils.replaceEachRepeatedly("aba", new String[]{null}, new String[]{"a"})              = "aba"
	/// StringUtils.replaceEachRepeatedly("abcde", new String[]{"ab", "d"}, new String[]{"w", "t"})  = "wcte"
	/// (example of how it repeats)
	/// StringUtils.replaceEachRepeatedly("abcde", new String[]{"ab", "d"}, new String[]{"d", "t"})  = "tcte"
	/// StringUtils.replaceEachRepeatedly("abcde", new String[]{"ab", "d"}, new String[]{"d", "ab"}) = IllegalStateException
	/// </pre>
	/// @param text            text to search and replace in, no-op if null.
	/// @param searchList      the Strings to search for, no-op if null.
	/// @param replacementList the Strings to replace them with, no-op if null.
	/// @return the text with any replacements processed, {@code null} if null String input.
	/// @throws IllegalStateException    if the search is repeating and there is an endless loop due to outputs of one being inputs to another.
	/// @throws IllegalArgumentException if the lengths of the arrays are not the same (null is ok, and/or size 0).
	/// @since 2.4
	pub fn replace_each_repeatedly(text: &java::lang::String, search_list: &[java::lang::String], replacement_list: &[java::lang::String]) -> java::lang::String {
		/* final */ let time_to_live: i32 = Math::max(&ArrayUtils::get_length(search_list), crate::org::apache::commons::lang3::string_utils::StringUtils::DEFAULT_TTL);
		return crate::org::apache::commons::lang3::string_utils::StringUtils::replace_each(text, search_list, replacement_list, true, time_to_live)?;
	}

	/// Replaces the first substring of the text string that matches the given regular expression with the given replacement.
	/// This method is a {@code null} safe equivalent to:
	/// <ul>
	/// <li>{@code text.replaceFirst(regex, replacement)}</li>
	/// <li>{@code Pattern.compile(regex).matcher(text).replaceFirst(replacement)}</li>
	/// </ul>
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <p>
	/// The {@link Pattern#DOTALL} option is NOT automatically added. To use the DOTALL option prepend {@code "(?s)"} to the regex. DOTALL is also known as
	/// single-line mode in Perl.
	/// </p>
	/// <pre>{@code
	/// StringUtils.replaceFirst(null, *, *)       = null
	/// StringUtils.replaceFirst("any", (String) null, *)   = "any"
	/// StringUtils.replaceFirst("any", *, null)   = "any"
	/// StringUtils.replaceFirst("", "", "zzz")    = "zzz"
	/// StringUtils.replaceFirst("", ".*", "zzz")  = "zzz"
	/// StringUtils.replaceFirst("", ".+", "zzz")  = ""
	/// StringUtils.replaceFirst("abc", "", "ZZ")  = "ZZabc"
	/// StringUtils.replaceFirst("<__>\n<__>", "<.*>", "z")      = "z\n<__>"
	/// StringUtils.replaceFirst("<__>\n<__>", "(?s)<.*>", "z")  = "z"
	/// StringUtils.replaceFirst("ABCabc123", "[a-z]", "_")          = "ABC_bc123"
	/// StringUtils.replaceFirst("ABCabc123abc", "[^A-Z0-9]+", "_")  = "ABC_123abc"
	/// StringUtils.replaceFirst("ABCabc123abc", "[^A-Z0-9]+", "")   = "ABC123abc"
	/// StringUtils.replaceFirst("Lorem ipsum  dolor   sit", "( +)([a-z]+)", "_$2")  = "Lorem_ipsum  dolor   sit"
	/// }</pre>
	/// @param text        text to search and replace in, may be null.
	/// @param regex       the regular expression to which this string is to be matched.
	/// @param replacement the string to be substituted for the first match.
	/// @return the text with the first replacement processed, {@code null} if null String input.
	/// @throws java.util.regex.PatternSyntaxException if the regular expression's syntax is invalid.
	/// @see String#replaceFirst(String, String)
	/// @see java.util.regex.Pattern
	/// @see java.util.regex.Pattern#DOTALL
	/// @since 3.5
	/// @deprecated Use {@link RegExUtils#replaceFirst(String, String, String)}.
	pub fn replace_first(text: &java::lang::String, regex: &java::lang::String, replacement: &java::lang::String) -> java::lang::String {
		return RegExUtils::replace_first(text, regex, replacement);
	}

	/// Case insensitively replaces all occurrences of a String within another String.
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <pre>
	/// StringUtils.replaceIgnoreCase(null, *, *)        = null
	/// StringUtils.replaceIgnoreCase("", *, *)          = ""
	/// StringUtils.replaceIgnoreCase("any", null, *)    = "any"
	/// StringUtils.replaceIgnoreCase("any", *, null)    = "any"
	/// StringUtils.replaceIgnoreCase("any", "", *)      = "any"
	/// StringUtils.replaceIgnoreCase("aba", "a", null)  = "aba"
	/// StringUtils.replaceIgnoreCase("abA", "A", "")    = "b"
	/// StringUtils.replaceIgnoreCase("aba", "A", "z")   = "zbz"
	/// </pre>
	/// @param text         text to search and replace in, may be null.
	/// @param searchString the String to search for (case-insensitive), may be null.
	/// @param replacement  the String to replace it with, may be null.
	/// @return the text with any replacements processed, {@code null} if null String input.
	/// @see #replaceIgnoreCase(String text, String searchString, String replacement, int max)
	/// @since 3.5
	/// @deprecated Use {@link Strings#replace(String, String, String) Strings.CI.replace(String, String, String)}.
	pub fn replace_ignore_case(text: &java::lang::String, search_string: &java::lang::String, replacement: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CI.replace(text, search_string, replacement);
	}

	/// Case insensitively replaces a String with another String inside a larger String, for the first {@code max} values of the search String.
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <pre>
	/// StringUtils.replaceIgnoreCase(null, *, *, *)         = null
	/// StringUtils.replaceIgnoreCase("", *, *, *)           = ""
	/// StringUtils.replaceIgnoreCase("any", null, *, *)     = "any"
	/// StringUtils.replaceIgnoreCase("any", *, null, *)     = "any"
	/// StringUtils.replaceIgnoreCase("any", "", *, *)       = "any"
	/// StringUtils.replaceIgnoreCase("any", *, *, 0)        = "any"
	/// StringUtils.replaceIgnoreCase("abaa", "a", null, -1) = "abaa"
	/// StringUtils.replaceIgnoreCase("abaa", "a", "", -1)   = "b"
	/// StringUtils.replaceIgnoreCase("abaa", "a", "z", 0)   = "abaa"
	/// StringUtils.replaceIgnoreCase("abaa", "A", "z", 1)   = "zbaa"
	/// StringUtils.replaceIgnoreCase("abAa", "a", "z", 2)   = "zbza"
	/// StringUtils.replaceIgnoreCase("abAa", "a", "z", -1)  = "zbzz"
	/// </pre>
	/// @param text         text to search and replace in, may be null.
	/// @param searchString the String to search for (case-insensitive), may be null.
	/// @param replacement  the String to replace it with, may be null.
	/// @param max          maximum number of values to replace, or {@code -1} if no maximum.
	/// @return the text with any replacements processed, {@code null} if null String input.
	/// @since 3.5
	/// @deprecated Use {@link Strings#replace(String, String, String, int) Strings.CI.replace(String, String, String, int)}.
	pub fn replace_ignore_case(text: &java::lang::String, search_string: &java::lang::String, replacement: &java::lang::String, max: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CI.replace(text, search_string, replacement, max);
	}

	/// Replaces a String with another String inside a larger String, once.
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <pre>
	/// StringUtils.replaceOnce(null, *, *)        = null
	/// StringUtils.replaceOnce("", *, *)          = ""
	/// StringUtils.replaceOnce("any", null, *)    = "any"
	/// StringUtils.replaceOnce("any", *, null)    = "any"
	/// StringUtils.replaceOnce("any", "", *)      = "any"
	/// StringUtils.replaceOnce("aba", "a", null)  = "aba"
	/// StringUtils.replaceOnce("aba", "a", "")    = "ba"
	/// StringUtils.replaceOnce("aba", "a", "z")   = "zba"
	/// </pre>
	/// @param text         text to search and replace in, may be null.
	/// @param searchString the String to search for, may be null.
	/// @param replacement  the String to replace with, may be null.
	/// @return the text with any replacements processed, {@code null} if null String input.
	/// @see #replace(String text, String searchString, String replacement, int max)
	/// @deprecated Use {@link Strings#replaceOnce(String, String, String) Strings.CS.replaceOnce(String, String, String)}.
	pub fn replace_once(text: &java::lang::String, search_string: &java::lang::String, replacement: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CS.replace_once(text, search_string, replacement);
	}

	/// Case insensitively replaces a String with another String inside a larger String, once.
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <pre>
	/// StringUtils.replaceOnceIgnoreCase(null, *, *)        = null
	/// StringUtils.replaceOnceIgnoreCase("", *, *)          = ""
	/// StringUtils.replaceOnceIgnoreCase("any", null, *)    = "any"
	/// StringUtils.replaceOnceIgnoreCase("any", *, null)    = "any"
	/// StringUtils.replaceOnceIgnoreCase("any", "", *)      = "any"
	/// StringUtils.replaceOnceIgnoreCase("aba", "a", null)  = "aba"
	/// StringUtils.replaceOnceIgnoreCase("aba", "a", "")    = "ba"
	/// StringUtils.replaceOnceIgnoreCase("aba", "a", "z")   = "zba"
	/// StringUtils.replaceOnceIgnoreCase("FoOFoofoo", "foo", "") = "Foofoo"
	/// </pre>
	/// @param text         text to search and replace in, may be null.
	/// @param searchString the String to search for (case-insensitive), may be null.
	/// @param replacement  the String to replace with, may be null.
	/// @return the text with any replacements processed, {@code null} if null String input.
	/// @see #replaceIgnoreCase(String text, String searchString, String replacement, int max)
	/// @since 3.5
	/// @deprecated Use {@link Strings#replaceOnce(String, String, String) Strings.CI.replaceOnce(String, String, String)}.
	pub fn replace_once_ignore_case(text: &java::lang::String, search_string: &java::lang::String, replacement: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::strings::CI.replace_once(text, search_string, replacement);
	}

	/// Replaces each substring of the source String that matches the given regular expression with the given replacement using the {@link Pattern#DOTALL}
	/// option. DOTALL is also known as single-line mode in Perl.
	/// This call is a {@code null} safe equivalent to:
	/// <ul>
	/// <li>{@code source.replaceAll(&quot;(?s)&quot; + regex, replacement)}</li>
	/// <li>{@code Pattern.compile(regex, Pattern.DOTALL).matcher(source).replaceAll(replacement)}</li>
	/// </ul>
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <pre>{@code
	/// StringUtils.replacePattern(null, *, *)                                         = null
	/// StringUtils.replacePattern("any", (String) null, *)                            = "any"
	/// StringUtils.replacePattern("any", *, null)                                     = "any"
	/// StringUtils.replacePattern("", "", "zzz")                                      = "zzz"
	/// StringUtils.replacePattern("", ".*", "zzz")                                    = "zzz"
	/// StringUtils.replacePattern("", ".+", "zzz")                                    = ""
	/// StringUtils.replacePattern("<__>\n<__>", "<.*>", "z")                          = "z"
	/// StringUtils.replacePattern("ABCabc123", "[a-z]", "_")                          = "ABC___123"
	/// StringUtils.replacePattern("ABCabc123", "[^A-Z0-9]+", "_")                     = "ABC_123"
	/// StringUtils.replacePattern("ABCabc123", "[^A-Z0-9]+", "")                      = "ABC123"
	/// StringUtils.replacePattern("Lorem ipsum  dolor   sit", "( +)([a-z]+)", "_$2")  = "Lorem_ipsum_dolor_sit"
	/// }</pre>
	/// @param source      the source string.
	/// @param regex       the regular expression to which this string is to be matched.
	/// @param replacement the string to be substituted for each match.
	/// @return The resulting {@link String}.
	/// @see #replaceAll(String, String, String)
	/// @see String#replaceAll(String, String)
	/// @see Pattern#DOTALL
	/// @since 3.2
	/// @since 3.5 Changed {@code null} reference passed to this method is a no-op.
	/// @deprecated Use {@link RegExUtils#replacePattern(CharSequence, String, String)}.
	pub fn replace_pattern(source: &java::lang::String, regex: &java::lang::String, replacement: &java::lang::String) -> java::lang::String {
		return RegExUtils::replace_pattern(source, regex, replacement);
	}

	/// Reverses a String as per {@link StringBuilder#reverse()}.
	/// <p>
	/// A {@code null} String returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.reverse(null)  = null
	/// StringUtils.reverse("")    = ""
	/// StringUtils.reverse("bat") = "tab"
	/// </pre>
	/// @param str the String to reverse, may be null.
	/// @return the reversed String, {@code null} if null String input.
	pub fn reverse(str: &java::lang::String) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		return StringBuilder::new(str).reverse().toString();
	}

	/// Reverses a String that is delimited by a specific character.
	/// <p>
	/// The Strings between the delimiters are not reversed. Thus java.lang.String becomes String.lang.java (if the delimiter is {@code '.'}).
	/// </p>
	/// <pre>
	/// StringUtils.reverseDelimited(null, *)      = null
	/// StringUtils.reverseDelimited("", *)        = ""
	/// StringUtils.reverseDelimited("a.b.c", 'x') = "a.b.c"
	/// StringUtils.reverseDelimited("a.b.c", ".") = "c.b.a"
	/// </pre>
	/// @param str           the String to reverse, may be null.
	/// @param separatorChar the separator character to use.
	/// @return the reversed String, {@code null} if null String input.
	/// @since 2.0
	pub fn reverse_delimited(str: &java::lang::String, separator_char: u16) -> java::lang::String {
		/* final */ let strs: [String; _] = crate::org::apache::commons::lang3::string_utils::StringUtils::split(str, separator_char);
		ArrayUtils::reverse(strs);
		return crate::org::apache::commons::lang3::string_utils::StringUtils::join(strs, separator_char);
	}

	/// Gets the rightmost {@code len} characters of a String.
	/// <p>
	/// If {@code len} characters are not available, or the String is {@code null}, the String will be returned without an exception. An empty String is
	/// returned if len is negative.
	/// </p>
	/// <pre>
	/// StringUtils.right(null, *)    = null
	/// StringUtils.right(*, -ve)     = ""
	/// StringUtils.right("", *)      = ""
	/// StringUtils.right("abc", 0)   = ""
	/// StringUtils.right("abc", 2)   = "bc"
	/// StringUtils.right("abc", 4)   = "abc"
	/// </pre>
	/// @param str the String to get the rightmost characters from, may be null.
	/// @param len the length of the required String.
	/// @return the rightmost characters, {@code null} if null String input.
	pub fn right(str: &java::lang::String, len: i32) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		if len < 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		if str.length() <= len {
			return str;
		}
		return str.substring(str.length() - len);
	}

	/// Right pad a String with spaces (' ').
	/// <p>
	/// The String is padded to the size of {@code size}.
	/// </p>
	/// <pre>
	/// StringUtils.rightPad(null, *)   = null
	/// StringUtils.rightPad("", 3)     = "   "
	/// StringUtils.rightPad("bat", 3)  = "bat"
	/// StringUtils.rightPad("bat", 5)  = "bat  "
	/// StringUtils.rightPad("bat", 1)  = "bat"
	/// StringUtils.rightPad("bat", -1) = "bat"
	/// </pre>
	/// @param str  the String to pad out, may be null.
	/// @param size the size to pad to.
	/// @return right padded String or original String if no padding is necessary, {@code null} if null String input.
	pub fn right_pad(str: &java::lang::String, size: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::right_pad(str, size, ' ');
	}

	/// Right pad a String with a specified character.
	/// <p>
	/// The String is padded to the size of {@code size}.
	/// </p>
	/// <pre>
	/// StringUtils.rightPad(null, *, *)     = null
	/// StringUtils.rightPad("", 3, 'z')     = "zzz"
	/// StringUtils.rightPad("bat", 3, 'z')  = "bat"
	/// StringUtils.rightPad("bat", 5, 'z')  = "batzz"
	/// StringUtils.rightPad("bat", 1, 'z')  = "bat"
	/// StringUtils.rightPad("bat", -1, 'z') = "bat"
	/// </pre>
	/// @param str     the String to pad out, may be null.
	/// @param size    the size to pad to.
	/// @param padChar the character to pad with.
	/// @return right padded String or original String if no padding is necessary, {@code null} if null String input.
	/// @since 2.0
	pub fn right_pad(str: &java::lang::String, size: i32, pad_char: u16) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		/* final */ let pads: i32 = size - str.length();
		if pads <= 0 {
			// returns original String when possible
			return str;
		}
		if pads > crate::org::apache::commons::lang3::string_utils::StringUtils::PAD_LIMIT {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::right_pad(str, size, &String::valueOf(pad_char));
		}
		return str.concat(&crate::org::apache::commons::lang3::string_utils::StringUtils::repeat(pad_char, pads));
	}

	/// Right pad a String with a specified String.
	/// <p>
	/// The String is padded to the size of {@code size}.
	/// </p>
	/// <pre>
	/// StringUtils.rightPad(null, *, *)      = null
	/// StringUtils.rightPad("", 3, "z")      = "zzz"
	/// StringUtils.rightPad("bat", 3, "yz")  = "bat"
	/// StringUtils.rightPad("bat", 5, "yz")  = "batyz"
	/// StringUtils.rightPad("bat", 8, "yz")  = "batyzyzy"
	/// StringUtils.rightPad("bat", 1, "yz")  = "bat"
	/// StringUtils.rightPad("bat", -1, "yz") = "bat"
	/// StringUtils.rightPad("bat", 5, null)  = "bat  "
	/// StringUtils.rightPad("bat", 5, "")    = "bat  "
	/// </pre>
	/// @param str    the String to pad out, may be null.
	/// @param size   the size to pad to.
	/// @param padStr the String to pad with, null or empty treated as single space.
	/// @return right padded String or original String if no padding is necessary, {@code null} if null String input.
	pub fn right_pad(str: &java::lang::String, size: i32, pad_str: &mut java::lang::String) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(pad_str) {
			pad_str = crate::org::apache::commons::lang3::string_utils::StringUtils::SPACE;
		}
		/* final */ let pad_len: i32 = pad_str.length();
		/* final */ let str_len: i32 = str.length();
		/* final */ let pads: i32 = size - str_len;
		if pads <= 0 {
			// returns original String when possible
			return str;
		}
		if pad_len == 1 && pads <= crate::org::apache::commons::lang3::string_utils::StringUtils::PAD_LIMIT {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::right_pad(str, size, &pad_str.charAt(0));
		}
		if pads == pad_len {
			return str.concat(pad_str);
		}
		if pads < pad_len {
			return str.concat(&pad_str.substring(0, pads));
		}
		/* final */ let padding: [Option<char>; pads] = [None; pads];
		/* final */ let pad_chars: [char; _] = pad_str.toCharArray();
		for i in 0..pads {
			padding[i] = pad_chars[i % pad_len];
		}
		return str.concat(String::new(padding));
	}

	/// Rotate (circular shift) a String of {@code shift} characters.
	/// <ul>
	/// <li>If {@code shift > 0}, right circular shift (ex : ABCDEF =&gt; FABCDE)</li>
	/// <li>If {@code shift < 0}, left circular shift (ex : ABCDEF =&gt; BCDEFA)</li>
	/// </ul>
	/// <pre>
	/// StringUtils.rotate(null, *)        = null
	/// StringUtils.rotate("", *)          = ""
	/// StringUtils.rotate("abcdefg", 0)   = "abcdefg"
	/// StringUtils.rotate("abcdefg", 2)   = "fgabcde"
	/// StringUtils.rotate("abcdefg", -2)  = "cdefgab"
	/// StringUtils.rotate("abcdefg", 7)   = "abcdefg"
	/// StringUtils.rotate("abcdefg", -7)  = "abcdefg"
	/// StringUtils.rotate("abcdefg", 9)   = "fgabcde"
	/// StringUtils.rotate("abcdefg", -9)  = "cdefgab"
	/// </pre>
	/// @param str   the String to rotate, may be null.
	/// @param shift number of time to shift (positive : right shift, negative : left shift).
	/// @return the rotated String, or the original String if {@code shift == 0}, or {@code null} if null String input.
	/// @since 3.5
	pub fn rotate(str: &java::lang::String, shift: i32) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		/* final */ let str_len: i32 = str.length();
		if shift == 0 || str_len == 0 || shift % str_len == 0 {
			return str;
		}
		/* final */ let builder: StringBuilder = StringBuilder::new(str_len);
		/* final */ let offset: i32 = -(shift % str_len);
		builder.append(&crate::org::apache::commons::lang3::string_utils::StringUtils::substring(str, offset));
		builder.append(&crate::org::apache::commons::lang3::string_utils::StringUtils::substring(str, 0, offset));
		return builder.toString();
	}

	/// Splits the provided text into an array, using whitespace as the separator. Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// <p>
	/// The separator is not included in the returned String array. Adjacent separators are treated as one separator. For more control over the split use the
	/// StrTokenizer class.
	/// </p>
	/// <p>
	/// A {@code null} input String returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.split(null)       = null
	/// StringUtils.split("")         = []
	/// StringUtils.split("abc def")  = ["abc", "def"]
	/// StringUtils.split("abc  def") = ["abc", "def"]
	/// StringUtils.split(" abc ")    = ["abc"]
	/// </pre>
	/// @param str the String to parse, may be null.
	/// @return an array of parsed Strings, {@code null} if null String input.
	pub fn split(str: &java::lang::String) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::split(str, null, -1);
	}

	/// Splits the provided text into an array, separator specified. This is an alternative to using StringTokenizer.
	/// <p>
	/// The separator is not included in the returned String array. Adjacent separators are treated as one separator. For more control over the split use the
	/// StrTokenizer class.
	/// </p>
	/// <p>
	/// A {@code null} input String returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.split(null, *)         = null
	/// StringUtils.split("", *)           = []
	/// StringUtils.split("a.b.c", '.')    = ["a", "b", "c"]
	/// StringUtils.split("a..b.c", '.')   = ["a", "b", "c"]
	/// StringUtils.split("a:b:c", '.')    = ["a:b:c"]
	/// StringUtils.split("a b c", ' ')    = ["a", "b", "c"]
	/// </pre>
	/// @param str           the String to parse, may be null.
	/// @param separatorChar the character used as the delimiter.
	/// @return an array of parsed Strings, {@code null} if null String input.
	/// @since 2.0
	pub fn split(str: &java::lang::String, separator_char: u16) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::split_worker(str, separator_char, false);
	}

	/// Splits the provided text into an array, separators specified. This is an alternative to using StringTokenizer.
	/// <p>
	/// The separator is not included in the returned String array. Adjacent separators are treated as one separator. For more control over the split use the
	/// StrTokenizer class.
	/// </p>
	/// <p>
	/// A {@code null} input String returns {@code null}. A {@code null} separatorChars splits on whitespace.
	/// </p>
	/// <pre>
	/// StringUtils.split(null, *)         = null
	/// StringUtils.split("", *)           = []
	/// StringUtils.split("abc def", null) = ["abc", "def"]
	/// StringUtils.split("abc def", " ")  = ["abc", "def"]
	/// StringUtils.split("abc  def", " ") = ["abc", "def"]
	/// StringUtils.split("ab:cd:ef", ":") = ["ab", "cd", "ef"]
	/// </pre>
	/// @param str            the String to parse, may be null.
	/// @param separatorChars the characters used as the delimiters, {@code null} splits on whitespace.
	/// @return an array of parsed Strings, {@code null} if null String input.
	pub fn split(str: &java::lang::String, separator_chars: &java::lang::String) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::split_worker(str, separator_chars, -1, false);
	}

	/// Splits the provided text into an array with a maximum length, separators specified.
	/// <p>
	/// The separator is not included in the returned String array. Adjacent separators are treated as one separator.
	/// </p>
	/// <p>
	/// A {@code null} input String returns {@code null}. A {@code null} separatorChars splits on whitespace.
	/// </p>
	/// <p>
	/// If more than {@code max} delimited substrings are found, the last returned string includes all characters after the first {@code max - 1} returned
	/// strings (including separator characters).
	/// </p>
	/// <pre>
	/// StringUtils.split(null, *, *)            = null
	/// StringUtils.split("", *, *)              = []
	/// StringUtils.split("ab cd ef", null, 0)   = ["ab", "cd", "ef"]
	/// StringUtils.split("ab   cd ef", null, 0) = ["ab", "cd", "ef"]
	/// StringUtils.split("ab:cd:ef", ":", 0)    = ["ab", "cd", "ef"]
	/// StringUtils.split("ab:cd:ef", ":", 2)    = ["ab", "cd:ef"]
	/// </pre>
	/// @param str            the String to parse, may be null.
	/// @param separatorChars the characters used as the delimiters, {@code null} splits on whitespace.
	/// @param max            the maximum number of elements to include in the array. A zero or negative value implies no limit.
	/// @return an array of parsed Strings, {@code null} if null String input.
	pub fn split(str: &java::lang::String, separator_chars: &java::lang::String, max: i32) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::split_worker(str, separator_chars, max, false);
	}

	/// Splits a String by Character type as returned by {@code java.lang.Character.getType(char)}. Groups of contiguous characters of the same type are returned
	/// as complete tokens.
	/// <pre>
	/// StringUtils.splitByCharacterType(null)         = null
	/// StringUtils.splitByCharacterType("")           = []
	/// StringUtils.splitByCharacterType("ab de fg")   = ["ab", " ", "de", " ", "fg"]
	/// StringUtils.splitByCharacterType("ab   de fg") = ["ab", "   ", "de", " ", "fg"]
	/// StringUtils.splitByCharacterType("ab:cd:ef")   = ["ab", ":", "cd", ":", "ef"]
	/// StringUtils.splitByCharacterType("number5")    = ["number", "5"]
	/// StringUtils.splitByCharacterType("fooBar")     = ["foo", "B", "ar"]
	/// StringUtils.splitByCharacterType("foo200Bar")  = ["foo", "200", "B", "ar"]
	/// StringUtils.splitByCharacterType("ASFRules")   = ["ASFR", "ules"]
	/// </pre>
	/// @param str the String to split, may be {@code null}.
	/// @return an array of parsed Strings, {@code null} if null String input.
	/// @since 2.4
	pub fn split_by_character_type(str: &java::lang::String) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::split_by_character_type(str, false);
	}

	/// Splits a String by Character type as returned by {@code java.lang.Character.getType(char)}. Groups of contiguous characters of the same type are returned
	/// as complete tokens, with the following exception: if {@code camelCase} is {@code true}, the character of type {@code Character.UPPERCASE_LETTER}, if any,
	/// immediately preceding a token of type {@code Character.LOWERCASE_LETTER} will belong to the following token rather than to the preceding, if any,
	/// {@code Character.UPPERCASE_LETTER} token.
	/// @param str       the String to split, may be {@code null}.
	/// @param camelCase whether to use so-called "camel-case" for letter types.
	/// @return an array of parsed Strings, {@code null} if null String input.
	/// @since 2.4
	fn split_by_character_type(str: &java::lang::String, camel_case: bool) -> &[java::lang::String] {
		if str == null {
			unimplemented!();
		}
		if str.isEmpty() {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY;
		}
		/* final */ let c: [char; _] = str.toCharArray();
		/* final */ let list: List = ArrayList::new();
		let mut token_start: i32 = 0;
		let mut current_type: i32 = Character::getType(c[token_start]);
		for pos in token_start + 1..c.length {
			/* final */ let r#type: i32 = Character::getType(c[pos]);
			if r#type == current_type {
				continue;
			}
			if camel_case && r#type == Character::LOWERCASE_LETTER && current_type == Character::UPPERCASE_LETTER {
				/* final */ let new_token_start: i32 = pos - 1;
				if new_token_start != token_start {
					list.add(String::new(c, token_start, new_token_start - token_start));
					token_start = new_token_start;
				}
			} else {
				list.add(String::new(c, token_start, pos - token_start));
				token_start = pos;
			}
			current_type = r#type;
		}
		list.add(String::new(c, token_start, c.length - token_start));
		return list.toArray(crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY);
	}

	/// Splits a String by Character type as returned by {@code java.lang.Character.getType(char)}. Groups of contiguous characters of the same type are returned
	/// as complete tokens, with the following exception: the character of type {@code Character.UPPERCASE_LETTER}, if any, immediately preceding a token of type
	/// {@code Character.LOWERCASE_LETTER} will belong to the following token rather than to the preceding, if any, {@code Character.UPPERCASE_LETTER} token.
	/// <pre>
	/// StringUtils.splitByCharacterTypeCamelCase(null)         = null
	/// StringUtils.splitByCharacterTypeCamelCase("")           = []
	/// StringUtils.splitByCharacterTypeCamelCase("ab de fg")   = ["ab", " ", "de", " ", "fg"]
	/// StringUtils.splitByCharacterTypeCamelCase("ab   de fg") = ["ab", "   ", "de", " ", "fg"]
	/// StringUtils.splitByCharacterTypeCamelCase("ab:cd:ef")   = ["ab", ":", "cd", ":", "ef"]
	/// StringUtils.splitByCharacterTypeCamelCase("number5")    = ["number", "5"]
	/// StringUtils.splitByCharacterTypeCamelCase("fooBar")     = ["foo", "Bar"]
	/// StringUtils.splitByCharacterTypeCamelCase("foo200Bar")  = ["foo", "200", "Bar"]
	/// StringUtils.splitByCharacterTypeCamelCase("ASFRules")   = ["ASF", "Rules"]
	/// </pre>
	/// @param str the String to split, may be {@code null}.
	/// @return an array of parsed Strings, {@code null} if null String input.
	/// @since 2.4
	pub fn split_by_character_type_camel_case(str: &java::lang::String) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::split_by_character_type(str, true);
	}

	/// Splits the provided text into an array, separator string specified.
	/// <p>
	/// The separator(s) will not be included in the returned String array. Adjacent separators are treated as one separator.
	/// </p>
	/// <p>
	/// A {@code null} input String returns {@code null}. A {@code null} separator splits on whitespace.
	/// </p>
	/// <pre>
	/// StringUtils.splitByWholeSeparator(null, *)               = null
	/// StringUtils.splitByWholeSeparator("", *)                 = []
	/// StringUtils.splitByWholeSeparator("ab de fg", null)      = ["ab", "de", "fg"]
	/// StringUtils.splitByWholeSeparator("ab   de fg", null)    = ["ab", "de", "fg"]
	/// StringUtils.splitByWholeSeparator("ab:cd:ef", ":")       = ["ab", "cd", "ef"]
	/// StringUtils.splitByWholeSeparator("ab-!-cd-!-ef", "-!-") = ["ab", "cd", "ef"]
	/// </pre>
	/// @param str       the String to parse, may be null.
	/// @param separator String containing the String to be used as a delimiter, {@code null} splits on whitespace.
	/// @return an array of parsed Strings, {@code null} if null String was input.
	pub fn split_by_whole_separator(str: &java::lang::String, separator: &java::lang::String) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::split_by_whole_separator_worker(str, separator, -1, false);
	}

	/// Splits the provided text into an array, separator string specified. Returns a maximum of {@code max} substrings.
	/// <p>
	/// The separator(s) will not be included in the returned String array. Adjacent separators are treated as one separator.
	/// </p>
	/// <p>
	/// A {@code null} input String returns {@code null}. A {@code null} separator splits on whitespace.
	/// </p>
	/// <pre>
	/// StringUtils.splitByWholeSeparator(null, *, *)               = null
	/// StringUtils.splitByWholeSeparator("", *, *)                 = []
	/// StringUtils.splitByWholeSeparator("ab de fg", null, 0)      = ["ab", "de", "fg"]
	/// StringUtils.splitByWholeSeparator("ab   de fg", null, 0)    = ["ab", "de", "fg"]
	/// StringUtils.splitByWholeSeparator("ab:cd:ef", ":", 2)       = ["ab", "cd:ef"]
	/// StringUtils.splitByWholeSeparator("ab-!-cd-!-ef", "-!-", 5) = ["ab", "cd", "ef"]
	/// StringUtils.splitByWholeSeparator("ab-!-cd-!-ef", "-!-", 2) = ["ab", "cd-!-ef"]
	/// </pre>
	/// @param str       the String to parse, may be null.
	/// @param separator String containing the String to be used as a delimiter, {@code null} splits on whitespace.
	/// @param max       the maximum number of elements to include in the returned array. A zero or negative value implies no limit.
	/// @return an array of parsed Strings, {@code null} if null String was input.
	pub fn split_by_whole_separator(str: &java::lang::String, separator: &java::lang::String, max: i32) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::split_by_whole_separator_worker(str, separator, max, false);
	}

	/// Splits the provided text into an array, separator string specified.
	/// <p>
	/// The separator is not included in the returned String array. Adjacent separators are treated as separators for empty tokens. For more control over the
	/// split use the StrTokenizer class.
	/// </p>
	/// <p>
	/// A {@code null} input String returns {@code null}. A {@code null} separator splits on whitespace.
	/// </p>
	/// <pre>
	/// StringUtils.splitByWholeSeparatorPreserveAllTokens(null, *)               = null
	/// StringUtils.splitByWholeSeparatorPreserveAllTokens("", *)                 = []
	/// StringUtils.splitByWholeSeparatorPreserveAllTokens("ab de fg", null)      = ["ab", "de", "fg"]
	/// StringUtils.splitByWholeSeparatorPreserveAllTokens("ab   de fg", null)    = ["ab", "", "", "de", "fg"]
	/// StringUtils.splitByWholeSeparatorPreserveAllTokens("ab:cd:ef", ":")       = ["ab", "cd", "ef"]
	/// StringUtils.splitByWholeSeparatorPreserveAllTokens("ab-!-cd-!-ef", "-!-") = ["ab", "cd", "ef"]
	/// </pre>
	/// @param str       the String to parse, may be null.
	/// @param separator String containing the String to be used as a delimiter, {@code null} splits on whitespace.
	/// @return an array of parsed Strings, {@code null} if null String was input.
	/// @since 2.4
	pub fn split_by_whole_separator_preserve_all_tokens(str: &java::lang::String, separator: &java::lang::String) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::split_by_whole_separator_worker(str, separator, -1, true);
	}

	/// Splits the provided text into an array, separator string specified. Returns a maximum of {@code max} substrings.
	/// <p>
	/// The separator is not included in the returned String array. Adjacent separators are treated as separators for empty tokens. For more control over the
	/// split use the StrTokenizer class.
	/// </p>
	/// <p>
	/// A {@code null} input String returns {@code null}. A {@code null} separator splits on whitespace.
	/// </p>
	/// <pre>
	/// StringUtils.splitByWholeSeparatorPreserveAllTokens(null, *, *)               = null
	/// StringUtils.splitByWholeSeparatorPreserveAllTokens("", *, *)                 = []
	/// StringUtils.splitByWholeSeparatorPreserveAllTokens("ab de fg", null, 0)      = ["ab", "de", "fg"]
	/// StringUtils.splitByWholeSeparatorPreserveAllTokens("ab   de fg", null, 0)    = ["ab", "", "", "de", "fg"]
	/// StringUtils.splitByWholeSeparatorPreserveAllTokens("ab:cd:ef", ":", 2)       = ["ab", "cd:ef"]
	/// StringUtils.splitByWholeSeparatorPreserveAllTokens("ab-!-cd-!-ef", "-!-", 5) = ["ab", "cd", "ef"]
	/// StringUtils.splitByWholeSeparatorPreserveAllTokens("ab-!-cd-!-ef", "-!-", 2) = ["ab", "cd-!-ef"]
	/// </pre>
	/// @param str       the String to parse, may be null.
	/// @param separator String containing the String to be used as a delimiter, {@code null} splits on whitespace.
	/// @param max       the maximum number of elements to include in the returned array. A zero or negative value implies no limit.
	/// @return an array of parsed Strings, {@code null} if null String was input.
	/// @since 2.4
	pub fn split_by_whole_separator_preserve_all_tokens(str: &java::lang::String, separator: &java::lang::String, max: i32) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::split_by_whole_separator_worker(str, separator, max, true);
	}

	/// Performs the logic for the {@code splitByWholeSeparatorPreserveAllTokens} methods.
	/// @param str               the String to parse, may be {@code null}.
	/// @param separator         String containing the String to be used as a delimiter, {@code null} splits on whitespace.
	/// @param max               the maximum number of elements to include in the returned array. A zero or negative value implies no limit.
	/// @param preserveAllTokens if {@code true}, adjacent separators are treated as empty token separators; if {@code false}, adjacent separators are treated as
	/// one separator.
	/// @return an array of parsed Strings, {@code null} if null String input.
	/// @since 2.4
	fn split_by_whole_separator_worker(str: &java::lang::String, separator: &java::lang::String, max: i32, preserve_all_tokens: bool) -> &[java::lang::String] {
		if str == null {
			unimplemented!();
		}
		/* final */ let len: i32 = str.length();
		if len == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY;
		}
		if separator == null || crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY.equals(separator) {
			// Split on whitespace.
			return crate::org::apache::commons::lang3::string_utils::StringUtils::split_worker(str, null, max, preserve_all_tokens);
		}
		/* final */ let separator_length: i32 = separator.length();
		/* final */ let substrings: ArrayList = ArrayList::new();
		let mut number_of_substrings: i32 = 0;
		let mut beg: i32 = 0;
		let mut end: i32 = 0;
		while end < len {
			end = str.indexOf(separator, beg);
			if end > -1 {
				if end > beg {
					number_of_substrings += 1;
					if number_of_substrings == max {
						end = len;
						substrings.add(&str.substring(beg));
					} else {
						// The following is OK, because String.substring( beg, end ) excludes
						// the character at the position 'end'.
						substrings.add(&str.substring(beg, end));
						// Set the starting point for the next search.
						// The following is equivalent to beg = end + (separatorLength - 1) + 1,
						// which is the right calculation:
						beg = end + separator_length;
					}
				} else {
					// We found a consecutive occurrence of the separator, so skip it.
					if preserve_all_tokens {
						number_of_substrings += 1;
						if number_of_substrings == max {
							end = len;
							substrings.add(&str.substring(beg));
						} else {
							substrings.add(crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
						}
					}
					beg = end + separator_length;
				}
			} else {
				// String.substring( beg ) goes from 'beg' to the end of the String.
				substrings.add(&str.substring(beg));
				end = len;
			}
		}
		return substrings.toArray(crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY);
	}

	/// Splits the provided text into an array, using whitespace as the separator, preserving all tokens, including empty tokens created by adjacent separators.
	/// This is an alternative to using StringTokenizer. Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// <p>
	/// The separator is not included in the returned String array. Adjacent separators are treated as separators for empty tokens. For more control over the
	/// split use the StrTokenizer class.
	/// </p>
	/// <p>
	/// A {@code null} input String returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.splitPreserveAllTokens(null)       = null
	/// StringUtils.splitPreserveAllTokens("")         = []
	/// StringUtils.splitPreserveAllTokens("abc def")  = ["abc", "def"]
	/// StringUtils.splitPreserveAllTokens("abc  def") = ["abc", "", "def"]
	/// StringUtils.splitPreserveAllTokens(" abc ")    = ["", "abc", ""]
	/// </pre>
	/// @param str the String to parse, may be {@code null}.
	/// @return an array of parsed Strings, {@code null} if null String input.
	/// @since 2.1
	pub fn split_preserve_all_tokens(str: &java::lang::String) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::split_worker(str, null, -1, true);
	}

	/// Splits the provided text into an array, separator specified, preserving all tokens, including empty tokens created by adjacent separators. This is an
	/// alternative to using StringTokenizer.
	/// <p>
	/// The separator is not included in the returned String array. Adjacent separators are treated as separators for empty tokens. For more control over the
	/// split use the StrTokenizer class.
	/// </p>
	/// <p>
	/// A {@code null} input String returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.splitPreserveAllTokens(null, *)         = null
	/// StringUtils.splitPreserveAllTokens("", *)           = []
	/// StringUtils.splitPreserveAllTokens("a.b.c", '.')    = ["a", "b", "c"]
	/// StringUtils.splitPreserveAllTokens("a..b.c", '.')   = ["a", "", "b", "c"]
	/// StringUtils.splitPreserveAllTokens("a:b:c", '.')    = ["a:b:c"]
	/// StringUtils.splitPreserveAllTokens("a\tb\nc", null) = ["a", "b", "c"]
	/// StringUtils.splitPreserveAllTokens("a b c", ' ')    = ["a", "b", "c"]
	/// StringUtils.splitPreserveAllTokens("a b c ", ' ')   = ["a", "b", "c", ""]
	/// StringUtils.splitPreserveAllTokens("a b c  ", ' ')  = ["a", "b", "c", "", ""]
	/// StringUtils.splitPreserveAllTokens(" a b c", ' ')   = ["", "a", "b", "c"]
	/// StringUtils.splitPreserveAllTokens("  a b c", ' ')  = ["", "", "a", "b", "c"]
	/// StringUtils.splitPreserveAllTokens(" a b c ", ' ')  = ["", "a", "b", "c", ""]
	/// </pre>
	/// @param str           the String to parse, may be {@code null}.
	/// @param separatorChar the character used as the delimiter, {@code null} splits on whitespace.
	/// @return an array of parsed Strings, {@code null} if null String input.
	/// @since 2.1
	pub fn split_preserve_all_tokens(str: &java::lang::String, separator_char: u16) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::split_worker(str, separator_char, true);
	}

	/// Splits the provided text into an array, separators specified, preserving all tokens, including empty tokens created by adjacent separators. This is an
	/// alternative to using StringTokenizer.
	/// <p>
	/// The separator is not included in the returned String array. Adjacent separators are treated as separators for empty tokens. For more control over the
	/// split use the StrTokenizer class.
	/// </p>
	/// <p>
	/// A {@code null} input String returns {@code null}. A {@code null} separatorChars splits on whitespace.
	/// </p>
	/// <pre>
	/// StringUtils.splitPreserveAllTokens(null, *)           = null
	/// StringUtils.splitPreserveAllTokens("", *)             = []
	/// StringUtils.splitPreserveAllTokens("abc def", null)   = ["abc", "def"]
	/// StringUtils.splitPreserveAllTokens("abc def", " ")    = ["abc", "def"]
	/// StringUtils.splitPreserveAllTokens("abc  def", " ")   = ["abc", "", "def"]
	/// StringUtils.splitPreserveAllTokens("ab:cd:ef", ":")   = ["ab", "cd", "ef"]
	/// StringUtils.splitPreserveAllTokens("ab:cd:ef:", ":")  = ["ab", "cd", "ef", ""]
	/// StringUtils.splitPreserveAllTokens("ab:cd:ef::", ":") = ["ab", "cd", "ef", "", ""]
	/// StringUtils.splitPreserveAllTokens("ab::cd:ef", ":")  = ["ab", "", "cd", "ef"]
	/// StringUtils.splitPreserveAllTokens(":cd:ef", ":")     = ["", "cd", "ef"]
	/// StringUtils.splitPreserveAllTokens("::cd:ef", ":")    = ["", "", "cd", "ef"]
	/// StringUtils.splitPreserveAllTokens(":cd:ef:", ":")    = ["", "cd", "ef", ""]
	/// </pre>
	/// @param str            the String to parse, may be {@code null}.
	/// @param separatorChars the characters used as the delimiters, {@code null} splits on whitespace.
	/// @return an array of parsed Strings, {@code null} if null String input.
	/// @since 2.1
	pub fn split_preserve_all_tokens(str: &java::lang::String, separator_chars: &java::lang::String) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::split_worker(str, separator_chars, -1, true);
	}

	/// Splits the provided text into an array with a maximum length, separators specified, preserving all tokens, including empty tokens created by adjacent
	/// separators.
	/// <p>
	/// The separator is not included in the returned String array. Adjacent separators are treated as separators for empty tokens. Adjacent separators are
	/// treated as one separator.
	/// </p>
	/// <p>
	/// A {@code null} input String returns {@code null}. A {@code null} separatorChars splits on whitespace.
	/// </p>
	/// <p>
	/// If more than {@code max} delimited substrings are found, the last returned string includes all characters after the first {@code max - 1} returned
	/// strings (including separator characters).
	/// </p>
	/// <pre>
	/// StringUtils.splitPreserveAllTokens(null, *, *)            = null
	/// StringUtils.splitPreserveAllTokens("", *, *)              = []
	/// StringUtils.splitPreserveAllTokens("ab de fg", null, 0)   = ["ab", "de", "fg"]
	/// StringUtils.splitPreserveAllTokens("ab   de fg", null, 0) = ["ab", "", "", "de", "fg"]
	/// StringUtils.splitPreserveAllTokens("ab:cd:ef", ":", 0)    = ["ab", "cd", "ef"]
	/// StringUtils.splitPreserveAllTokens("ab:cd:ef", ":", 2)    = ["ab", "cd:ef"]
	/// StringUtils.splitPreserveAllTokens("ab   de fg", null, 2) = ["ab", "  de fg"]
	/// StringUtils.splitPreserveAllTokens("ab   de fg", null, 3) = ["ab", "", " de fg"]
	/// StringUtils.splitPreserveAllTokens("ab   de fg", null, 4) = ["ab", "", "", "de fg"]
	/// </pre>
	/// @param str            the String to parse, may be {@code null}.
	/// @param separatorChars the characters used as the delimiters, {@code null} splits on whitespace.
	/// @param max            the maximum number of elements to include in the array. A zero or negative value implies no limit.
	/// @return an array of parsed Strings, {@code null} if null String input.
	/// @since 2.1
	pub fn split_preserve_all_tokens(str: &java::lang::String, separator_chars: &java::lang::String, max: i32) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::split_worker(str, separator_chars, max, true);
	}

	/// Performs the logic for the {@code split} and {@code splitPreserveAllTokens} methods that do not return a maximum array length.
	/// @param str               the String to parse, may be {@code null}.
	/// @param separatorChar     the separate character.
	/// @param preserveAllTokens if {@code true}, adjacent separators are treated as empty token separators; if {@code false}, adjacent separators are treated as
	/// one separator.
	/// @return an array of parsed Strings, {@code null} if null String input.
	fn split_worker(str: &java::lang::String, separator_char: u16, preserve_all_tokens: bool) -> &[java::lang::String] {
		// Performance tuned for 2.0 (JDK1.4)
		if str == null {
			unimplemented!();
		}
		/* final */ let len: i32 = str.length();
		if len == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY;
		}
		/* final */ let list: List = ArrayList::new();
		let mut i: i32 = 0;
		let mut start: i32 = 0;
		let mut r#match: bool = false;
		let mut last_match: bool = false;
		while i < len {
			if str.charAt(i) == separator_char {
				if r#match || preserve_all_tokens {
					list.add(&str.substring(start, i));
					r#match = false;
					last_match = true;
				}
				start = { i += 1; i };
				continue;
			}
			last_match = false;
			r#match = true;
			i += 1;
		}
		if r#match || preserve_all_tokens && last_match {
			list.add(&str.substring(start, i));
		}
		return list.toArray(crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY);
	}

	/// Performs the logic for the {@code split} and {@code splitPreserveAllTokens} methods that return a maximum array length.
	/// @param str               the String to parse, may be {@code null}.
	/// @param separatorChars    the separate character.
	/// @param max               the maximum number of elements to include in the array. A zero or negative value implies no limit.
	/// @param preserveAllTokens if {@code true}, adjacent separators are treated as empty token separators; if {@code false}, adjacent separators are treated as
	/// one separator.
	/// @return an array of parsed Strings, {@code null} if null String input.
	fn split_worker(str: &java::lang::String, separator_chars: &java::lang::String, max: i32, preserve_all_tokens: bool) -> &[java::lang::String] {
		// Also, StringTokenizer uses isSpace() not isWhitespace()
		if str == null {
			unimplemented!();
		}
		/* final */ let len: i32 = str.length();
		if len == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY;
		}
		/* final */ let list: List = ArrayList::new();
		let mut size_plus1: i32 = 1;
		let mut i: i32 = 0;
		let mut start: i32 = 0;
		let mut r#match: bool = false;
		let mut last_match: bool = false;
		if separator_chars == null {
			// Null separator means use whitespace
			while i < len {
				if Character::isWhitespace(&str.charAt(i)) {
					if r#match || preserve_all_tokens {
						last_match = true;
						if { let size_plus1_ = size_plus1; size_plus1 += 1; size_plus1_ } == max {
							i = len;
							last_match = false;
						}
						list.add(&str.substring(start, i));
						r#match = false;
					}
					start = { i += 1; i };
					continue;
				}
				last_match = false;
				r#match = true;
				i += 1;
			}
		} else if separator_chars.length() == 1 {
			// Optimize 1 character case
			/* final */ let sep: char = separator_chars.charAt(0);
			while i < len {
				if str.charAt(i) == sep {
					if r#match || preserve_all_tokens {
						last_match = true;
						if { let size_plus1_ = size_plus1; size_plus1 += 1; size_plus1_ } == max {
							i = len;
							last_match = false;
						}
						list.add(&str.substring(start, i));
						r#match = false;
					}
					start = { i += 1; i };
					continue;
				}
				last_match = false;
				r#match = true;
				i += 1;
			}
		} else {
			// standard case
			while i < len {
				if separator_chars.indexOf(&str.charAt(i)) >= 0 {
					if r#match || preserve_all_tokens {
						last_match = true;
						if { let size_plus1_ = size_plus1; size_plus1 += 1; size_plus1_ } == max {
							i = len;
							last_match = false;
						}
						list.add(&str.substring(start, i));
						r#match = false;
					}
					start = { i += 1; i };
					continue;
				}
				last_match = false;
				r#match = true;
				i += 1;
			}
		}
		if r#match || preserve_all_tokens && last_match {
			list.add(&str.substring(start, i));
		}
		return list.toArray(crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY);
	}

	/// Tests if a CharSequence starts with a specified prefix.
	/// <p>
	/// {@code null}s are handled without exceptions. Two {@code null} references are considered to be equal. The comparison is case-sensitive.
	/// </p>
	/// <pre>
	/// StringUtils.startsWith(null, null)      = true
	/// StringUtils.startsWith(null, "abc")     = false
	/// StringUtils.startsWith("abcdef", null)  = false
	/// StringUtils.startsWith("abcdef", "abc") = true
	/// StringUtils.startsWith("ABCDEF", "abc") = false
	/// </pre>
	/// @param str    the CharSequence to check, may be null.
	/// @param prefix the prefix to find, may be null.
	/// @return {@code true} if the CharSequence starts with the prefix, case-sensitive, or both {@code null}.
	/// @see String#startsWith(String)
	/// @since 2.4
	/// @since 3.0 Changed signature from startsWith(String, String) to startsWith(CharSequence, CharSequence)
	/// @deprecated Use {@link Strings#startsWith(CharSequence, CharSequence) Strings.CS.startsWith(CharSequence, CharSequence)}.
	pub fn starts_with(str: &java::lang::CharSequence, prefix: &java::lang::CharSequence) -> bool {
		return crate::org::apache::commons::lang3::strings::CS.starts_with(str, prefix);
	}

	/// Tests if a CharSequence starts with any of the provided case-sensitive prefixes.
	/// <pre>
	/// StringUtils.startsWithAny(null, null)      = false
	/// StringUtils.startsWithAny(null, new String[] {"abc"})  = false
	/// StringUtils.startsWithAny("abcxyz", null)     = false
	/// StringUtils.startsWithAny("abcxyz", new String[] {""}) = true
	/// StringUtils.startsWithAny("abcxyz", new String[] {"abc"}) = true
	/// StringUtils.startsWithAny("abcxyz", new String[] {null, "xyz", "abc"}) = true
	/// StringUtils.startsWithAny("abcxyz", null, "xyz", "ABCX") = false
	/// StringUtils.startsWithAny("ABCXYZ", null, "xyz", "abc") = false
	/// </pre>
	/// @param sequence      the CharSequence to check, may be null.
	/// @param searchStrings the case-sensitive CharSequence prefixes, may be empty or contain {@code null}.
	/// @return {@code true} if the input {@code sequence} is {@code null} AND no {@code searchStrings} are provided, or the input {@code sequence} begins with
	/// any of the provided case-sensitive {@code searchStrings}.
	/// @see StringUtils#startsWith(CharSequence, CharSequence)
	/// @since 2.5
	/// @since 3.0 Changed signature from startsWithAny(String, String[]) to startsWithAny(CharSequence, CharSequence...)
	/// @deprecated Use {@link Strings#startsWithAny(CharSequence, CharSequence...) Strings.CS.startsWithAny(CharSequence, CharSequence...)}.
	pub fn starts_with_any(sequence: &java::lang::CharSequence, search_strings: &[java::lang::CharSequence]) -> bool {
		return crate::org::apache::commons::lang3::strings::CS.starts_with_any(sequence, search_strings);
	}

	/// Case-insensitive check if a CharSequence starts with a specified prefix.
	/// <p>
	/// {@code null}s are handled without exceptions. Two {@code null} references are considered to be equal. The comparison is case insensitive.
	/// </p>
	/// <pre>
	/// StringUtils.startsWithIgnoreCase(null, null)      = true
	/// StringUtils.startsWithIgnoreCase(null, "abc")     = false
	/// StringUtils.startsWithIgnoreCase("abcdef", null)  = false
	/// StringUtils.startsWithIgnoreCase("abcdef", "abc") = true
	/// StringUtils.startsWithIgnoreCase("ABCDEF", "abc") = true
	/// </pre>
	/// @param str    the CharSequence to check, may be null.
	/// @param prefix the prefix to find, may be null.
	/// @return {@code true} if the CharSequence starts with the prefix, case-insensitive, or both {@code null}.
	/// @see String#startsWith(String)
	/// @since 2.4
	/// @since 3.0 Changed signature from startsWithIgnoreCase(String, String) to startsWithIgnoreCase(CharSequence, CharSequence)
	/// @deprecated Use {@link Strings#startsWith(CharSequence, CharSequence) Strings.CI.startsWith(CharSequence, CharSequence)}.
	pub fn starts_with_ignore_case(str: &java::lang::CharSequence, prefix: &java::lang::CharSequence) -> bool {
		return crate::org::apache::commons::lang3::strings::CI.starts_with(str, prefix);
	}

	/// Strips whitespace from the start and end of a String.
	/// <p>
	/// This is similar to {@link #trim(String)} but removes whitespace. Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <p>
	/// A {@code null} input String returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.strip(null)     = null
	/// StringUtils.strip("")       = ""
	/// StringUtils.strip("   ")    = ""
	/// StringUtils.strip("abc")    = "abc"
	/// StringUtils.strip("  abc")  = "abc"
	/// StringUtils.strip("abc  ")  = "abc"
	/// StringUtils.strip(" abc ")  = "abc"
	/// StringUtils.strip(" ab c ") = "ab c"
	/// </pre>
	/// @param str the String to remove whitespace from, may be null.
	/// @return the stripped String, {@code null} if null String input.
	pub fn strip(str: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::strip(str, null);
	}

	/// Strips any of a set of characters from the start and end of a String. This is similar to {@link String#trim()} but allows the characters to be stripped
	/// to be controlled.
	/// <p>
	/// A {@code null} input String returns {@code null}. An empty string ("") input returns the empty string.
	/// </p>
	/// <p>
	/// If the stripChars String is {@code null}, whitespace is stripped as defined by {@link Character#isWhitespace(char)}. Alternatively use
	/// {@link #strip(String)}.
	/// </p>
	/// <pre>
	/// StringUtils.strip(null, *)          = null
	/// StringUtils.strip("", *)            = ""
	/// StringUtils.strip("abc", null)      = "abc"
	/// StringUtils.strip("  abc", null)    = "abc"
	/// StringUtils.strip("abc  ", null)    = "abc"
	/// StringUtils.strip(" abc ", null)    = "abc"
	/// StringUtils.strip("  abcyx", "xyz") = "  abc"
	/// </pre>
	/// @param str        the String to remove characters from, may be null.
	/// @param stripChars the characters to remove, null treated as whitespace.
	/// @return the stripped String, {@code null} if null String input.
	pub fn strip(str: &mut java::lang::String, strip_chars: &java::lang::String) -> java::lang::String {
		str = crate::org::apache::commons::lang3::string_utils::StringUtils::strip_start(str, strip_chars);
		return crate::org::apache::commons::lang3::string_utils::StringUtils::strip_end(str, strip_chars);
	}

	/// Removes diacritics (~= accents) from a string. The case will not be altered.
	/// <p>
	/// For instance, '&agrave;' will be replaced by 'a'.
	/// </p>
	/// <p>
	/// Decomposes ligatures and digraphs per the KD column in the <a href = "https://www.unicode.org/charts/normalization/">Unicode Normalization Chart.</a>
	/// </p>
	/// <pre>
	/// StringUtils.stripAccents(null)         = null
	/// StringUtils.stripAccents("")           = ""
	/// StringUtils.stripAccents("control")    = "control"
	/// StringUtils.stripAccents("&eacute;clair")     = "eclair"
	/// StringUtils.stripAccents("\u1d43\u1d47\u1d9c\u00b9\u00b2\u00b3")     = "abc123"
	/// StringUtils.stripAccents("\u00BC \u00BD \u00BE")      = "1⁄4 1⁄2 3⁄4"
	/// </pre>
	/// <p>
	/// See also <a href="https://www.unicode.org/unicode/reports/tr15/tr15-23.html">Unicode Standard Annex #15 Unicode Normalization Forms</a>.
	/// </p>
	/// @param input String to be stripped.
	/// @return input text with diacritics removed.
	/// @since 3.0
	// See also Lucene's ASCIIFoldingFilter (Lucene 2.9) that replaces accented characters by their unaccented equivalent (and uncommitted bug fix:
	// https://issues.apache.org/jira/browse/LUCENE-1343?focusedCommentId=12858907&page=com.atlassian.jira.plugin.system.issuetabpanels%3Acomment-tabpanel#action_12858907).
	pub fn strip_accents(input: &java::lang::String) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(input) {
			return input;
		}
		/* final */ let decomposed: StringBuilder = StringBuilder::new(&Normalizer::normalize(input, Normalizer::Form::NFKD));
		crate::org::apache::commons::lang3::string_utils::StringUtils::convert_remaining_accent_characters(decomposed);
		return crate::org::apache::commons::lang3::string_utils::STRIP_ACCENTS_PATTERN.matcher(decomposed).replaceAll(crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
	}

	/// Strips whitespace from the start and end of every String in an array. Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// <p>
	/// A new array is returned each time, except for length zero. A {@code null} array will return {@code null}. An empty array will return itself. A
	/// {@code null} array entry will be ignored.
	/// </p>
	/// <pre>
	/// StringUtils.stripAll(null)             = null
	/// StringUtils.stripAll([])               = []
	/// StringUtils.stripAll(["abc", "  abc"]) = ["abc", "abc"]
	/// StringUtils.stripAll(["abc  ", null])  = ["abc", null]
	/// </pre>
	/// @param strs the array to remove whitespace from, may be null.
	/// @return the stripped Strings, {@code null} if null array input.
	pub fn strip_all(strs: &[java::lang::String]) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::strip_all(strs, null);
	}

	/// Strips any of a set of characters from the start and end of every String in an array.
	/// <p>
	/// Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <p>
	/// A new array is returned each time, except for length zero. A {@code null} array will return {@code null}. An empty array will return itself. A
	/// {@code null} array entry will be ignored. A {@code null} stripChars will strip whitespace as defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <pre>
	/// StringUtils.stripAll(null, *)                = null
	/// StringUtils.stripAll([], *)                  = []
	/// StringUtils.stripAll(["abc", "  abc"], null) = ["abc", "abc"]
	/// StringUtils.stripAll(["abc  ", null], null)  = ["abc", null]
	/// StringUtils.stripAll(["abc  ", null], "yz")  = ["abc  ", null]
	/// StringUtils.stripAll(["yabcz", null], "yz")  = ["abc", null]
	/// </pre>
	/// @param strs       the array to remove characters from, may be null.
	/// @param stripChars the characters to remove, null treated as whitespace.
	/// @return the stripped Strings, {@code null} if null array input.
	pub fn strip_all(strs: &[java::lang::String], strip_chars: &java::lang::String) -> &[java::lang::String] {
		/* final */ let strs_len: i32 = ArrayUtils::get_length(strs);
		if strs_len == 0 {
			return strs;
		}
		return ArrayUtils::set_all(&[None; strs_len], |i| crate::org::apache::commons::lang3::string_utils::StringUtils::strip(strs[i], strip_chars));
	}

	/// Strips any of a set of characters from the end of a String.
	/// <p>
	/// A {@code null} input String returns {@code null}. An empty string ("") input returns the empty string.
	/// </p>
	/// <p>
	/// If the stripChars String is {@code null}, whitespace is stripped as defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <pre>
	/// StringUtils.stripEnd(null, *)          = null
	/// StringUtils.stripEnd("", *)            = ""
	/// StringUtils.stripEnd("abc", "")        = "abc"
	/// StringUtils.stripEnd("abc", null)      = "abc"
	/// StringUtils.stripEnd("  abc", null)    = "  abc"
	/// StringUtils.stripEnd("abc  ", null)    = "abc"
	/// StringUtils.stripEnd(" abc ", null)    = " abc"
	/// StringUtils.stripEnd("  abcyx", "xyz") = "  abc"
	/// StringUtils.stripEnd("120.00", ".0")   = "12"
	/// </pre>
	/// @param str        the String to remove characters from, may be null.
	/// @param stripChars the set of characters to remove, null treated as whitespace.
	/// @return the stripped String, {@code null} if null String input.
	pub fn strip_end(str: &java::lang::String, strip_chars: &java::lang::String) -> java::lang::String {
		let mut end: i32 = crate::org::apache::commons::lang3::string_utils::StringUtils::length(str);
		if end == 0 {
			return str;
		}
		if strip_chars == null {
			while end != 0 && Character::isWhitespace(&str.charAt(end - 1)) {
				end -= 1;
			}
		} else if strip_chars.isEmpty() {
			return str;
		} else {
			while end != 0 && strip_chars.indexOf(&str.charAt(end - 1)) != crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
				end -= 1;
			}
		}
		return str.substring(0, end);
	}

	/// Strips any of a set of characters from the start of a String.
	/// <p>
	/// A {@code null} input String returns {@code null}. An empty string ("") input returns the empty string.
	/// </p>
	/// <p>
	/// If the stripChars String is {@code null}, whitespace is stripped as defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <pre>
	/// StringUtils.stripStart(null, *)          = null
	/// StringUtils.stripStart("", *)            = ""
	/// StringUtils.stripStart("abc", "")        = "abc"
	/// StringUtils.stripStart("abc", null)      = "abc"
	/// StringUtils.stripStart("  abc", null)    = "abc"
	/// StringUtils.stripStart("abc  ", null)    = "abc  "
	/// StringUtils.stripStart(" abc ", null)    = "abc "
	/// StringUtils.stripStart("yxabc  ", "xyz") = "abc  "
	/// </pre>
	/// @param str        the String to remove characters from, may be null.
	/// @param stripChars the characters to remove, null treated as whitespace.
	/// @return the stripped String, {@code null} if null String input.
	pub fn strip_start(str: &java::lang::String, strip_chars: &java::lang::String) -> java::lang::String {
		/* final */ let str_len: i32 = crate::org::apache::commons::lang3::string_utils::StringUtils::length(str);
		if str_len == 0 {
			return str;
		}
		let mut start: i32 = 0;
		if strip_chars == null {
			while start != str_len && Character::isWhitespace(&str.charAt(start)) {
				start += 1;
			}
		} else if strip_chars.isEmpty() {
			return str;
		} else {
			while start != str_len && strip_chars.indexOf(&str.charAt(start)) != crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
				start += 1;
			}
		}
		return str.substring(start);
	}

	/// Strips whitespace from the start and end of a String returning an empty String if {@code null} input.
	/// <p>
	/// This is similar to {@link #trimToEmpty(String)} but removes whitespace. Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <pre>
	/// StringUtils.stripToEmpty(null)     = ""
	/// StringUtils.stripToEmpty("")       = ""
	/// StringUtils.stripToEmpty("   ")    = ""
	/// StringUtils.stripToEmpty("abc")    = "abc"
	/// StringUtils.stripToEmpty("  abc")  = "abc"
	/// StringUtils.stripToEmpty("abc  ")  = "abc"
	/// StringUtils.stripToEmpty(" abc ")  = "abc"
	/// StringUtils.stripToEmpty(" ab c ") = "ab c"
	/// </pre>
	/// @param str the String to be stripped, may be null.
	/// @return the trimmed String, or an empty String if {@code null} input.
	/// @since 2.0
	pub fn strip_to_empty(str: &java::lang::String) -> java::lang::String {
		return if str == null { crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY } else { crate::org::apache::commons::lang3::string_utils::StringUtils::strip(str, null) };
	}

	/// Strips whitespace from the start and end of a String returning {@code null} if the String is empty ("") after the strip.
	/// <p>
	/// This is similar to {@link #trimToNull(String)} but removes whitespace. Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// </p>
	/// <pre>
	/// StringUtils.stripToNull(null)     = null
	/// StringUtils.stripToNull("")       = null
	/// StringUtils.stripToNull("   ")    = null
	/// StringUtils.stripToNull("abc")    = "abc"
	/// StringUtils.stripToNull("  abc")  = "abc"
	/// StringUtils.stripToNull("abc  ")  = "abc"
	/// StringUtils.stripToNull(" abc ")  = "abc"
	/// StringUtils.stripToNull(" ab c ") = "ab c"
	/// </pre>
	/// @param str the String to be stripped, may be null.
	/// @return the stripped String, {@code null} if whitespace, empty or null String input.
	/// @since 2.0
	pub fn strip_to_null(str: &mut java::lang::String) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		str = crate::org::apache::commons::lang3::string_utils::StringUtils::strip(str, null);
		// NOSONARLINT str cannot be null here
		return if str.isEmpty() { null } else { str };
	}

	/// Gets a substring from the specified String avoiding exceptions.
	/// <p>
	/// A negative start position can be used to start {@code n} characters from the end of the String.
	/// </p>
	/// <p>
	/// A {@code null} String will return {@code null}. An empty ("") String will return "".
	/// </p>
	/// <pre>
	/// StringUtils.substring(null, *)   = null
	/// StringUtils.substring("", *)     = ""
	/// StringUtils.substring("abc", 0)  = "abc"
	/// StringUtils.substring("abc", 2)  = "c"
	/// StringUtils.substring("abc", 4)  = ""
	/// StringUtils.substring("abc", -2) = "bc"
	/// StringUtils.substring("abc", -4) = "abc"
	/// </pre>
	/// @param str   the String to get the substring from, may be null.
	/// @param start the position to start from, negative means count back from the end of the String by this many characters.
	/// @return substring from start position, {@code null} if null String input.
	pub fn substring(str: &java::lang::String, mut start: i32) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		// handle negatives, which means last n characters
		if start < 0 {
			// remember start is negative
			start = str.length() + start;
		}
		if start < 0 {
			start = 0;
		}
		if start > str.length() {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return str.substring(start);
	}

	/// Gets a substring from the specified String avoiding exceptions.
	/// <p>
	/// A negative start position can be used to start/end {@code n} characters from the end of the String.
	/// </p>
	/// <p>
	/// The returned substring starts with the character in the {@code start} position and ends before the {@code end} position. All position counting is
	/// zero-based -- i.e., to start at the beginning of the string use {@code start = 0}. Negative start and end positions can be used to specify offsets
	/// relative to the end of the String.
	/// </p>
	/// <p>
	/// If {@code start} is not strictly to the left of {@code end}, "" is returned.
	/// </p>
	/// <pre>
	/// StringUtils.substring(null, *, *)    = null
	/// StringUtils.substring("", * ,  *)    = "";
	/// StringUtils.substring("abc", 0, 2)   = "ab"
	/// StringUtils.substring("abc", 2, 0)   = ""
	/// StringUtils.substring("abc", 2, 4)   = "c"
	/// StringUtils.substring("abc", 4, 6)   = ""
	/// StringUtils.substring("abc", 2, 2)   = ""
	/// StringUtils.substring("abc", -2, -1) = "b"
	/// StringUtils.substring("abc", -4, 2)  = "ab"
	/// </pre>
	/// @param str   the String to get the substring from, may be null.
	/// @param start the position to start from, negative means count back from the end of the String by this many characters.
	/// @param end   the position to end at (exclusive), negative means count back from the end of the String by this many characters.
	/// @return substring from start position to end position, {@code null} if null String input.
	pub fn substring(str: &java::lang::String, mut start: i32, mut end: i32) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		// handle negatives
		if end < 0 {
			// remember end is negative
			end = str.length() + end;
		}
		if start < 0 {
			// remember start is negative
			start = str.length() + start;
		}
		// check length next
		if end > str.length() {
			end = str.length();
		}
		// if start is greater than end, return ""
		if start > end {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		if start < 0 {
			start = 0;
		}
		if end < 0 {
			end = 0;
		}
		return str.substring(start, end);
	}

	/// Gets the substring after the first occurrence of a separator. The separator is not returned.
	/// <p>
	/// A {@code null} string input will return {@code null}. An empty ("") string input will return the empty string.
	/// <p>
	/// If nothing is found, the empty string is returned.
	/// </p>
	/// <pre>
	/// StringUtils.substringAfter(null, *)      = null
	/// StringUtils.substringAfter("", *)        = ""
	/// StringUtils.substringAfter("abc", 'a')   = "bc"
	/// StringUtils.substringAfter("abcba", 'b') = "cba"
	/// StringUtils.substringAfter("abc", 'c')   = ""
	/// StringUtils.substringAfter("abc", 'd')   = ""
	/// StringUtils.substringAfter(" abc", 32)   = "abc"
	/// </pre>
	/// @param str       the String to get a substring from, may be null.
	/// @param find the character (Unicode code point) to find.
	/// @return the substring after the first occurrence of the specified character, {@code null} if null String input.
	/// @since 3.11
	pub fn substring_after(str: &java::lang::String, find: i32) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) {
			return str;
		}
		/* final */ let pos: i32 = str.indexOf(find);
		if pos == crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return str.substring(pos + 1);
	}

	/// Gets the substring after the first occurrence of a separator. The separator is not returned.
	/// <p>
	/// A {@code null} string input will return {@code null}. An empty ("") string input will return the empty string. A {@code null} separator will return the
	/// empty string if the input string is not {@code null}.
	/// </p>
	/// <p>
	/// If nothing is found, the empty string is returned.
	/// </p>
	/// <pre>
	/// StringUtils.substringAfter(null, *)      = null
	/// StringUtils.substringAfter("", *)        = ""
	/// StringUtils.substringAfter(*, null)      = ""
	/// StringUtils.substringAfter("abc", "a")   = "bc"
	/// StringUtils.substringAfter("abcba", "b") = "cba"
	/// StringUtils.substringAfter("abc", "c")   = ""
	/// StringUtils.substringAfter("abc", "d")   = ""
	/// StringUtils.substringAfter("abc", "")    = "abc"
	/// </pre>
	/// @param str       the String to get a substring from, may be null.
	/// @param find the String to find, may be null.
	/// @return the substring after the first occurrence of the specified string, {@code null} if null String input.
	/// @since 2.0
	pub fn substring_after(str: &java::lang::String, find: &java::lang::String) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) {
			return str;
		}
		if find == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let pos: i32 = str.indexOf(find);
		if pos == crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return str.substring(pos + find.length());
	}

	/// Gets the substring after the last occurrence of a separator. The separator is not returned.
	/// <p>
	/// A {@code null} string input will return {@code null}. An empty ("") string input will return the empty string.
	/// <p>
	/// If nothing is found, the empty string is returned.
	/// </p>
	/// <pre>
	/// StringUtils.substringAfterLast(null, *)      = null
	/// StringUtils.substringAfterLast("", *)        = ""
	/// StringUtils.substringAfterLast("abc", 'a')   = "bc"
	/// StringUtils.substringAfterLast(" bc", 32)    = "bc"
	/// StringUtils.substringAfterLast("abcba", 'b') = "a"
	/// StringUtils.substringAfterLast("abc", 'c')   = ""
	/// StringUtils.substringAfterLast("a", 'a')     = ""
	/// StringUtils.substringAfterLast("a", 'z')     = ""
	/// </pre>
	/// @param str       the String to get a substring from, may be null.
	/// @param find the character (Unicode code point) to find.
	/// @return the substring after the last occurrence of the specified character, {@code null} if null String input.
	/// @since 3.11
	pub fn substring_after_last(str: &java::lang::String, find: i32) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) {
			return str;
		}
		/* final */ let pos: i32 = str.lastIndexOf(find);
		if pos == crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND || pos == str.length() - 1 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return str.substring(pos + 1);
	}

	/// Gets the substring after the last occurrence of a separator. The separator is not returned.
	/// <p>
	/// A {@code null} string input will return {@code null}. An empty ("") string input will return the empty string. An empty or {@code null} separator will
	/// return the empty string if the input string is not {@code null}.
	/// </p>
	/// <p>
	/// If nothing is found, the empty string is returned.
	/// </p>
	/// <pre>
	/// StringUtils.substringAfterLast(null, *)      = null
	/// StringUtils.substringAfterLast("", *)        = ""
	/// StringUtils.substringAfterLast(*, "")        = ""
	/// StringUtils.substringAfterLast(*, null)      = ""
	/// StringUtils.substringAfterLast("abc", "a")   = "bc"
	/// StringUtils.substringAfterLast("abcba", "b") = "a"
	/// StringUtils.substringAfterLast("abc", "c")   = ""
	/// StringUtils.substringAfterLast("a", "a")     = ""
	/// StringUtils.substringAfterLast("a", "z")     = ""
	/// </pre>
	/// @param str       the String to get a substring from, may be null.
	/// @param find the String to find, may be null.
	/// @return the substring after the last occurrence of the specified string, {@code null} if null String input.
	/// @since 2.0
	pub fn substring_after_last(str: &java::lang::String, find: &java::lang::String) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) {
			return str;
		}
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(find) {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let pos: i32 = str.lastIndexOf(find);
		if pos == crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND || pos == str.length() - find.length() {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return str.substring(pos + find.length());
	}

	/// Gets the substring before the first occurrence of a separator. The separator is not returned.
	/// <p>
	/// A {@code null} string input will return {@code null}. An empty ("") string input will return the empty string.
	/// </p>
	/// <p>
	/// If nothing is found, the string input is returned.
	/// </p>
	/// <pre>
	/// StringUtils.substringBefore(null, *)      = null
	/// StringUtils.substringBefore("", *)        = ""
	/// StringUtils.substringBefore("abc", 'a')   = ""
	/// StringUtils.substringBefore("abcba", 'b') = "a"
	/// StringUtils.substringBefore("abc", 'c')   = "ab"
	/// StringUtils.substringBefore("abc", 'd')   = "abc"
	/// </pre>
	/// @param str       the String to get a substring from, may be null.
	/// @param find the character (Unicode code point) to find.
	/// @return the substring before the first occurrence of the specified character, {@code null} if null String input.
	/// @since 3.12.0
	pub fn substring_before(str: &java::lang::String, find: i32) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) {
			return str;
		}
		/* final */ let pos: i32 = str.indexOf(find);
		if pos == crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
			return str;
		}
		return str.substring(0, pos);
	}

	/// Gets the substring before the first occurrence of a separator. The separator is not returned.
	/// <p>
	/// A {@code null} string input will return {@code null}. An empty ("") string input will return the empty string. A {@code null} separator will return the
	/// input string.
	/// </p>
	/// <p>
	/// If nothing is found, the string input is returned.
	/// </p>
	/// <pre>
	/// StringUtils.substringBefore(null, *)      = null
	/// StringUtils.substringBefore("", *)        = ""
	/// StringUtils.substringBefore("abc", "a")   = ""
	/// StringUtils.substringBefore("abcba", "b") = "a"
	/// StringUtils.substringBefore("abc", "c")   = "ab"
	/// StringUtils.substringBefore("abc", "d")   = "abc"
	/// StringUtils.substringBefore("abc", "")    = ""
	/// StringUtils.substringBefore("abc", null)  = "abc"
	/// </pre>
	/// @param str       the String to get a substring from, may be null.
	/// @param find the String to find, may be null.
	/// @return the substring before the first occurrence of the specified string, {@code null} if null String input.
	/// @since 2.0
	pub fn substring_before(str: &java::lang::String, find: &java::lang::String) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) || find == null {
			return str;
		}
		if find.isEmpty() {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let pos: i32 = str.indexOf(find);
		if pos == crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
			return str;
		}
		return str.substring(0, pos);
	}

	/// Gets the substring before the last occurrence of a separator. The separator is not returned.
	/// <p>
	/// A {@code null} string input will return {@code null}. An empty ("") string input will return the empty string. An empty or {@code null} separator will
	/// return the input string.
	/// </p>
	/// <p>
	/// If nothing is found, the string input is returned.
	/// </p>
	/// <pre>
	/// StringUtils.substringBeforeLast(null, *)      = null
	/// StringUtils.substringBeforeLast("", *)        = ""
	/// StringUtils.substringBeforeLast("abcba", "b") = "abc"
	/// StringUtils.substringBeforeLast("abc", "c")   = "ab"
	/// StringUtils.substringBeforeLast("a", "a")     = ""
	/// StringUtils.substringBeforeLast("a", "z")     = "a"
	/// StringUtils.substringBeforeLast("a", null)    = "a"
	/// StringUtils.substringBeforeLast("a", "")      = "a"
	/// </pre>
	/// @param str       the String to get a substring from, may be null.
	/// @param find the String to find, may be null.
	/// @return the substring before the last occurrence of the specified string, {@code null} if null String input.
	/// @since 2.0
	pub fn substring_before_last(str: &java::lang::String, find: &java::lang::String) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) || crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(find) {
			return str;
		}
		/* final */ let pos: i32 = str.lastIndexOf(find);
		if pos == crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
			return str;
		}
		return str.substring(0, pos);
	}

	/// Gets the String that is nested in between two instances of the same String.
	/// <p>
	/// A {@code null} input String returns {@code null}. A {@code null} tag returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.substringBetween(null, *)            = null
	/// StringUtils.substringBetween("", "")             = ""
	/// StringUtils.substringBetween("", "tag")          = null
	/// StringUtils.substringBetween("tagabctag", null)  = null
	/// StringUtils.substringBetween("tagabctag", "")    = ""
	/// StringUtils.substringBetween("tagabctag", "tag") = "abc"
	/// </pre>
	/// @param str the String containing the substring, may be null.
	/// @param tag the String before and after the substring, may be null.
	/// @return the substring, {@code null} if no match.
	/// @since 2.0
	pub fn substring_between(str: &java::lang::String, tag: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::substring_between(str, tag, tag);
	}

	/// Gets the String that is nested in between two Strings. Only the first match is returned.
	/// <p>
	/// A {@code null} input String returns {@code null}. A {@code null} open/close returns {@code null} (no match). An empty ("") open and close returns an
	/// empty string.
	/// </p>
	/// <pre>
	/// StringUtils.substringBetween("wx[b]yz", "[", "]") = "b"
	/// StringUtils.substringBetween(null, *, *)          = null
	/// StringUtils.substringBetween(*, null, *)          = null
	/// StringUtils.substringBetween(*, *, null)          = null
	/// StringUtils.substringBetween("", "", "")          = ""
	/// StringUtils.substringBetween("", "", "]")         = null
	/// StringUtils.substringBetween("", "[", "]")        = null
	/// StringUtils.substringBetween("yabcz", "", "")     = ""
	/// StringUtils.substringBetween("yabcz", "y", "z")   = "abc"
	/// StringUtils.substringBetween("yabczyabcz", "y", "z")   = "abc"
	/// </pre>
	/// @param str   the String containing the substring, may be null.
	/// @param open  the String before the substring, may be null.
	/// @param close the String after the substring, may be null.
	/// @return the substring, {@code null} if no match.
	/// @since 2.0
	pub fn substring_between(str: &java::lang::String, open: &java::lang::String, close: &java::lang::String) -> java::lang::String {
		if !ObjectUtils::all_not_null(str, open, close) {
			unimplemented!();
		}
		/* final */ let start: i32 = str.indexOf(open);
		if start != crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
			/* final */ let end: i32 = str.indexOf(close, start + open.length());
			if end != crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
				return str.substring(start + open.length(), end);
			}
		}
		unimplemented!();
	}

	/// Searches a String for substrings delimited by a start and end tag, returning all matching substrings in an array.
	/// <p>
	/// A {@code null} input String returns {@code null}. A {@code null} open/close returns {@code null} (no match). An empty ("") open/close returns
	/// {@code null} (no match).
	/// </p>
	/// <pre>
	/// StringUtils.substringsBetween("[a][b][c]", "[", "]") = ["a","b","c"]
	/// StringUtils.substringsBetween(null, *, *)            = null
	/// StringUtils.substringsBetween(*, null, *)            = null
	/// StringUtils.substringsBetween(*, *, null)            = null
	/// StringUtils.substringsBetween("", "[", "]")          = []
	/// </pre>
	/// @param str   the String containing the substrings, null returns null, empty returns empty.
	/// @param open  the String identifying the start of the substring, empty returns null.
	/// @param close the String identifying the end of the substring, empty returns null.
	/// @return a String Array of substrings, or {@code null} if no match.
	/// @since 2.3
	pub fn substrings_between(str: &java::lang::String, open: &java::lang::String, close: &java::lang::String) -> &[java::lang::String] {
		if str == null || crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(open) || crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(close) {
			unimplemented!();
		}
		/* final */ let str_len: i32 = str.length();
		if str_len == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY;
		}
		/* final */ let close_len: i32 = close.length();
		/* final */ let open_len: i32 = open.length();
		/* final */ let list: List = ArrayList::new();
		let mut pos: i32 = 0;
		while pos < str_len - close_len {
			let mut start: i32 = str.indexOf(open, pos);
			if start < 0 {
				break;
			}
			start += open_len;
			/* final */ let end: i32 = str.indexOf(close, start);
			if end < 0 {
				break;
			}
			list.add(&str.substring(start, end));
			pos = end + close_len;
		}
		if list.isEmpty() {
			unimplemented!();
		}
		return list.toArray(crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY);
	}

	/// Swaps the case of a String changing upper and title case to lower case, and lower case to upper case.
	/// <ul>
	/// <li>Upper case character converts to Lower case</li>
	/// <li>Title case character converts to Lower case</li>
	/// <li>Lower case character converts to Upper case</li>
	/// </ul>
	/// <p>
	/// For a word based algorithm, see {@link org.apache.commons.text.WordUtils#swapCase(String)}. A {@code null} input String returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.swapCase(null)                 = null
	/// StringUtils.swapCase("")                   = ""
	/// StringUtils.swapCase("The dog has a BONE") = "tHE DOG HAS A bone"
	/// </pre>
	/// <p>
	/// NOTE: This method changed in Lang version 2.0. It no longer performs a word based algorithm. If you only use ASCII, you will notice no change. That
	/// functionality is available in org.apache.commons.lang3.text.WordUtils.
	/// </p>
	/// @param str the String to swap case, may be null.
	/// @return the changed String, {@code null} if null String input.
	pub fn swap_case(str: &java::lang::String) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) {
			return str;
		}
		/* final */ let str_len: i32 = str.length();
		// cannot be longer than the char array
		/* final */ let new_code_points: [i32; str_len] = [0; str_len];
		let mut out_offset: i32 = 0;
		{
			let mut i: i32 = 0;
			while i < str_len {
				/* final */ let old_codepoint: i32 = str.codePointAt(i);
				/* final */ let mut new_code_point: i32;
				if Character::isUpperCase(old_codepoint) || Character::isTitleCase(old_codepoint) {
					new_code_point = Character::toLowerCase(old_codepoint);
				} else if Character::isLowerCase(old_codepoint) {
					new_code_point = Character::toUpperCase(old_codepoint);
				} else {
					new_code_point = old_codepoint;
				}
				new_code_points[{ let out_offset_ = out_offset; out_offset += 1; out_offset_ }] = new_code_point;
				i += Character::charCount(new_code_point);
			}
		}
		return String::new(new_code_points, 0, out_offset);
	}

	/// Converts a {@link CharSequence} into an array of code points.
	/// <p>
	/// Valid pairs of surrogate code units will be converted into a single supplementary code point. Isolated surrogate code units (i.e. a high surrogate not
	/// followed by a low surrogate or a low surrogate not preceded by a high surrogate) will be returned as-is.
	/// </p>
	/// <pre>
	/// StringUtils.toCodePoints(null)   =  null
	/// StringUtils.toCodePoints("")     =  []  // empty array
	/// </pre>
	/// @param cs the character sequence to convert.
	/// @return an array of code points.
	/// @since 3.6
	pub fn to_code_points(cs: &java::lang::CharSequence) -> &[i32] {
		if cs == null {
			unimplemented!();
		}
		if cs.length() == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_INT_ARRAY;
		}
		return cs.toString().codePoints().toArray();
	}

	/// Converts a {@code byte[]} to a String using the specified character encoding.
	/// @param bytes   the byte array to read from.
	/// @param charset the encoding to use, if null then use the platform default.
	/// @return a new String.
	/// @throws NullPointerException if {@code bytes} is null
	/// @since 3.2
	/// @since 3.3 No longer throws {@link UnsupportedEncodingException}.
	pub fn to_encoded_string(bytes: &[i8], charset: &java::nio::charset::Charset) -> java::lang::String {
		return String::new(bytes, &Charsets::to_charset(charset));
	}

	/// Converts the given source String as a lower-case using the {@link Locale#ROOT} locale in a null-safe manner.
	/// @param source A source String or null.
	/// @return the given source String as a lower-case using the {@link Locale#ROOT} locale or null.
	/// @since 3.10
	pub fn to_root_lower_case(source: &java::lang::String) -> java::lang::String {
		return if source == null { null } else { source.toLowerCase(Locale::ROOT) };
	}

	/// Converts the given source String as an upper-case using the {@link Locale#ROOT} locale in a null-safe manner.
	/// @param source A source String or null.
	/// @return the given source String as an upper-case using the {@link Locale#ROOT} locale or null.
	/// @since 3.10
	pub fn to_root_upper_case(source: &java::lang::String) -> java::lang::String {
		return if source == null { null } else { source.toUpperCase(Locale::ROOT) };
	}

	/// Converts a {@code byte[]} to a String using the specified character encoding.
	/// @param bytes       the byte array to read from.
	/// @param charsetName the encoding to use, if null then use the platform default.
	/// @return a new String.
	/// @throws NullPointerException if the input is null.
	/// @deprecated Use {@link StringUtils#toEncodedString(byte[], Charset)} instead of String constants in your code.
	/// @since 3.1
	pub fn to_string(bytes: &[i8], charset_name: &java::lang::String) -> java::lang::String {
		return String::new(bytes, &Charsets::to_charset(charset_name));
	}

	/// Removes control characters (char &lt;= 32) from both ends of this String, handling {@code null} by returning {@code null}.
	/// <p>
	/// The String is trimmed using {@link String#trim()}. Trim removes start and end characters &lt;= 32. To strip whitespace use {@link #strip(String)}.
	/// </p>
	/// <p>
	/// To trim your choice of characters, use the {@link #strip(String, String)} methods.
	/// </p>
	/// <pre>
	/// StringUtils.trim(null)          = null
	/// StringUtils.trim("")            = ""
	/// StringUtils.trim("     ")       = ""
	/// StringUtils.trim("abc")         = "abc"
	/// StringUtils.trim("    abc    ") = "abc"
	/// </pre>
	/// @param str the String to be trimmed, may be null.
	/// @return the trimmed string, {@code null} if null String input.
	pub fn trim(str: &java::lang::String) -> java::lang::String {
		return if str == null { null } else { str.trim() };
	}

	/// Removes control characters (char &lt;= 32) from both ends of this String returning an empty String ("") if the String is empty ("") after the trim or if
	/// it is {@code null}.
	/// <p>
	/// The String is trimmed using {@link String#trim()}. Trim removes start and end characters &lt;= 32. To strip whitespace use {@link #stripToEmpty(String)}.
	/// <pre>
	/// StringUtils.trimToEmpty(null)          = ""
	/// StringUtils.trimToEmpty("")            = ""
	/// StringUtils.trimToEmpty("     ")       = ""
	/// StringUtils.trimToEmpty("abc")         = "abc"
	/// StringUtils.trimToEmpty("    abc    ") = "abc"
	/// </pre>
	/// @param str the String to be trimmed, may be null.
	/// @return the trimmed String, or an empty String if {@code null} input.
	/// @since 2.0
	pub fn trim_to_empty(str: &java::lang::String) -> java::lang::String {
		return if str == null { crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY } else { str.trim() };
	}

	/// Removes control characters (char &lt;= 32) from both ends of this String returning {@code null} if the String is empty ("") after the trim or if it is
	/// {@code null}.
	/// <p>
	/// The String is trimmed using {@link String#trim()}. Trim removes start and end characters &lt;= 32. To strip whitespace use {@link #stripToNull(String)}.
	/// <pre>
	/// StringUtils.trimToNull(null)          = null
	/// StringUtils.trimToNull("")            = null
	/// StringUtils.trimToNull("     ")       = null
	/// StringUtils.trimToNull("abc")         = "abc"
	/// StringUtils.trimToNull("    abc    ") = "abc"
	/// </pre>
	/// @param str the String to be trimmed, may be null.
	/// @return the trimmed String, {@code null} if only chars &lt;= 32, empty or null String input.
	/// @since 2.0
	pub fn trim_to_null(str: &java::lang::String) -> java::lang::String {
		/* final */ let ts: String = crate::org::apache::commons::lang3::string_utils::StringUtils::trim(str);
		return if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(ts) { null } else { ts };
	}

	/// Truncates a String. This will turn "Now is the time for all good men" into "Now is the time for".
	/// <p>
	/// Specifically:
	/// </p>
	/// <ul>
	/// <li>If {@code str} is less than {@code maxWidth} characters long, return it.</li>
	/// <li>Else truncate it to {@code substring(str, 0, maxWidth)}.</li>
	/// <li>If {@code maxWidth} is less than {@code 0}, throw an {@link IllegalArgumentException}.</li>
	/// <li>In no case will it return a String of length greater than {@code maxWidth}.</li>
	/// </ul>
	/// <pre>
	/// StringUtils.truncate(null, 0)       = null
	/// StringUtils.truncate(null, 2)       = null
	/// StringUtils.truncate("", 4)         = ""
	/// StringUtils.truncate("abcdefg", 4)  = "abcd"
	/// StringUtils.truncate("abcdefg", 6)  = "abcdef"
	/// StringUtils.truncate("abcdefg", 7)  = "abcdefg"
	/// StringUtils.truncate("abcdefg", 8)  = "abcdefg"
	/// StringUtils.truncate("abcdefg", -1) = throws an IllegalArgumentException
	/// </pre>
	/// @param str      the String to truncate, may be null.
	/// @param maxWidth maximum length of result String, must be positive.
	/// @return truncated String, {@code null} if null String input.
	/// @throws IllegalArgumentException If {@code maxWidth} is less than {@code 0}.
	/// @since 3.5
	pub fn truncate(str: &java::lang::String, max_width: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::string_utils::StringUtils::truncate(str, 0, max_width)?;
	}

	/// Truncates a String. This will turn "Now is the time for all good men" into "is the time for all".
	/// <p>
	/// Works like {@code truncate(String, int)}, but allows you to specify a "left edge" offset.
	/// <p>
	/// Specifically:
	/// </p>
	/// <ul>
	/// <li>If {@code str} is less than {@code maxWidth} characters long, return it.</li>
	/// <li>Else truncate it to {@code substring(str, offset, maxWidth)}.</li>
	/// <li>If {@code maxWidth} is less than {@code 0}, throw an {@link IllegalArgumentException}.</li>
	/// <li>If {@code offset} is less than {@code 0}, throw an {@link IllegalArgumentException}.</li>
	/// <li>In no case will it return a String of length greater than {@code maxWidth}.</li>
	/// </ul>
	/// <pre>
	/// StringUtils.truncate(null, 0, 0) = null
	/// StringUtils.truncate(null, 2, 4) = null
	/// StringUtils.truncate("", 0, 10) = ""
	/// StringUtils.truncate("", 2, 10) = ""
	/// StringUtils.truncate("abcdefghij", 0, 3) = "abc"
	/// StringUtils.truncate("abcdefghij", 5, 6) = "fghij"
	/// StringUtils.truncate("raspberry peach", 10, 15) = "peach"
	/// StringUtils.truncate("abcdefghijklmno", 0, 10) = "abcdefghij"
	/// StringUtils.truncate("abcdefghijklmno", -1, 10) = throws an IllegalArgumentException
	/// StringUtils.truncate("abcdefghijklmno", Integer.MIN_VALUE, 10) = throws an IllegalArgumentException
	/// StringUtils.truncate("abcdefghijklmno", Integer.MIN_VALUE, Integer.MAX_VALUE) = throws an IllegalArgumentException
	/// StringUtils.truncate("abcdefghijklmno", 0, Integer.MAX_VALUE) = "abcdefghijklmno"
	/// StringUtils.truncate("abcdefghijklmno", 1, 10) = "bcdefghijk"
	/// StringUtils.truncate("abcdefghijklmno", 2, 10) = "cdefghijkl"
	/// StringUtils.truncate("abcdefghijklmno", 3, 10) = "defghijklm"
	/// StringUtils.truncate("abcdefghijklmno", 4, 10) = "efghijklmn"
	/// StringUtils.truncate("abcdefghijklmno", 5, 10) = "fghijklmno"
	/// StringUtils.truncate("abcdefghijklmno", 5, 5) = "fghij"
	/// StringUtils.truncate("abcdefghijklmno", 5, 3) = "fgh"
	/// StringUtils.truncate("abcdefghijklmno", 10, 3) = "klm"
	/// StringUtils.truncate("abcdefghijklmno", 10, Integer.MAX_VALUE) = "klmno"
	/// StringUtils.truncate("abcdefghijklmno", 13, 1) = "n"
	/// StringUtils.truncate("abcdefghijklmno", 13, Integer.MAX_VALUE) = "no"
	/// StringUtils.truncate("abcdefghijklmno", 14, 1) = "o"
	/// StringUtils.truncate("abcdefghijklmno", 14, Integer.MAX_VALUE) = "o"
	/// StringUtils.truncate("abcdefghijklmno", 15, 1) = ""
	/// StringUtils.truncate("abcdefghijklmno", 15, Integer.MAX_VALUE) = ""
	/// StringUtils.truncate("abcdefghijklmno", Integer.MAX_VALUE, Integer.MAX_VALUE) = ""
	/// StringUtils.truncate("abcdefghij", 3, -1) = throws an IllegalArgumentException
	/// StringUtils.truncate("abcdefghij", -2, 4) = throws an IllegalArgumentException
	/// </pre>
	/// @param str      the String to truncate, may be null.
	/// @param offset   left edge of source String.
	/// @param maxWidth maximum length of result String, must be positive.
	/// @return truncated String, {@code null} if null String input.
	/// @throws IllegalArgumentException If {@code offset} or {@code maxWidth} is less than {@code 0}.
	/// @since 3.5
	pub fn truncate(str: &java::lang::String, offset: i32, max_width: i32) -> java::lang::String {
		if offset < 0 {
			return Err(IllegalArgumentException::new("offset cannot be negative"));
		}
		if max_width < 0 {
			return Err(IllegalArgumentException::new("maxWidth cannot be negative"));
		}
		if str == null {
			unimplemented!();
		}
		if offset > str.length() {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		if str.length() > max_width {
			/* final */ let ix: i32 = Math::min(offset + max_width, &str.length());
			return str.substring(offset, ix);
		}
		return str.substring(offset);
	}

	/// Uncapitalizes a String, changing the first character to lower case as per {@link Character#toLowerCase(int)}. No other characters are changed.
	/// <p>
	/// For a word based algorithm, see {@link org.apache.commons.text.WordUtils#uncapitalize(String)}. A {@code null} input String returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.uncapitalize(null)  = null
	/// StringUtils.uncapitalize("")    = ""
	/// StringUtils.uncapitalize("cat") = "cat"
	/// StringUtils.uncapitalize("Cat") = "cat"
	/// StringUtils.uncapitalize("CAT") = "cAT"
	/// </pre>
	/// @param str the String to uncapitalize, may be null.
	/// @return the uncapitalized String, {@code null} if null String input.
	/// @see org.apache.commons.text.WordUtils#uncapitalize(String)
	/// @see #capitalize(String)
	/// @since 2.0
	pub fn uncapitalize(str: &java::lang::String) -> java::lang::String {
		/* final */ let str_len: i32 = crate::org::apache::commons::lang3::string_utils::StringUtils::length(str);
		if str_len == 0 {
			return str;
		}
		/* final */ let first_code_point: i32 = str.codePointAt(0);
		/* final */ let new_code_point: i32 = Character::toLowerCase(first_code_point);
		if first_code_point == new_code_point {
			// already uncapitalized
			return str;
		}
		/* final */ let new_code_points: [i32; _] = str.codePoints().toArray();
		// copy the first code point
		new_code_points[0] = new_code_point;
		return String::new(new_code_points, 0, new_code_points.length);
	}

	/// Unwraps a given string from a character.
	/// <pre>
	/// StringUtils.unwrap(null, null)         = null
	/// StringUtils.unwrap(null, '\0')         = null
	/// StringUtils.unwrap(null, '1')          = null
	/// StringUtils.unwrap("a", 'a')           = "a"
	/// StringUtils.unwrap("aa", 'a')           = ""
	/// StringUtils.unwrap("\'abc\'", '\'')    = "abc"
	/// StringUtils.unwrap("AABabcBAA", 'A')   = "ABabcBA"
	/// StringUtils.unwrap("A", '#')           = "A"
	/// StringUtils.unwrap("#A", '#')          = "#A"
	/// StringUtils.unwrap("A#", '#')          = "A#"
	/// </pre>
	/// @param str      the String to be unwrapped, can be null.
	/// @param wrapChar the character used to unwrap.
	/// @return unwrapped String or the original string if it is not quoted properly with the wrapChar.
	/// @since 3.6
	pub fn unwrap(str: &java::lang::String, wrap_char: u16) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) || wrap_char == crate::org::apache::commons::lang3::char_utils::CharUtils::NUL || str.length() == 1 {
			return str;
		}
		if str.charAt(0) == wrap_char && str.charAt(str.length() - 1) == wrap_char {
			/* final */ let start_index: i32 = 0;
			/* final */ let end_index: i32 = str.length() - 1;
			return str.substring(start_index + 1, end_index);
		}
		return str;
	}

	/// Unwraps a given string from another string.
	/// <pre>
	/// StringUtils.unwrap(null, null)         = null
	/// StringUtils.unwrap(null, "")           = null
	/// StringUtils.unwrap(null, "1")          = null
	/// StringUtils.unwrap("a", "a")           = "a"
	/// StringUtils.unwrap("aa", "a")          = ""
	/// StringUtils.unwrap("\'abc\'", "\'")    = "abc"
	/// StringUtils.unwrap("\"abc\"", "\"")    = "abc"
	/// StringUtils.unwrap("AABabcBAA", "AA")  = "BabcB"
	/// StringUtils.unwrap("A", "#")           = "A"
	/// StringUtils.unwrap("#A", "#")          = "#A"
	/// StringUtils.unwrap("A#", "#")          = "A#"
	/// </pre>
	/// @param str       the String to be unwrapped, can be null.
	/// @param wrapToken the String used to unwrap.
	/// @return unwrapped String or the original string if it is not quoted properly with the wrapToken.
	/// @since 3.6
	pub fn unwrap(str: &java::lang::String, wrap_token: &java::lang::String) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) || crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(wrap_token) || str.length() < 2 * wrap_token.length() {
			return str;
		}
		if crate::org::apache::commons::lang3::strings::CS.starts_with(str, wrap_token) && crate::org::apache::commons::lang3::strings::CS.ends_with(str, wrap_token) {
			return str.substring(&wrap_token.length(), &str.lastIndexOf(wrap_token));
		}
		return str;
	}

	/// Converts a String to upper case as per {@link String#toUpperCase()}.
	/// <p>
	/// A {@code null} input String returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.upperCase(null)  = null
	/// StringUtils.upperCase("")    = ""
	/// StringUtils.upperCase("aBc") = "ABC"
	/// </pre>
	/// <p>
	/// <strong>Note:</strong> As described in the documentation for {@link String#toUpperCase()}, the result of this method is affected by the current locale.
	/// For platform-independent case transformations, the method {@link #upperCase(String, Locale)} should be used with a specific locale (e.g.
	/// {@link Locale#ENGLISH}).
	/// </p>
	/// @param str the String to upper case, may be null.
	/// @return the upper-cased String, {@code null} if null String input.
	pub fn upper_case(str: &java::lang::String) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		return str.toUpperCase();
	}

	/// Converts a String to upper case as per {@link String#toUpperCase(Locale)}.
	/// <p>
	/// A {@code null} input String returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.upperCase(null, Locale.ENGLISH)  = null
	/// StringUtils.upperCase("", Locale.ENGLISH)    = ""
	/// StringUtils.upperCase("aBc", Locale.ENGLISH) = "ABC"
	/// </pre>
	/// @param str    the String to upper case, may be null.
	/// @param locale the locale that defines the case transformation rules, must not be null.
	/// @return the upper-cased String, {@code null} if null String input.
	/// @since 2.5
	pub fn upper_case(str: &java::lang::String, locale: &java::util::Locale) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		return str.toUpperCase(&LocaleUtils::to_locale(locale));
	}

	/// Returns the string representation of the {@code char} array or null.
	/// @param value the character array.
	/// @return a String or null.
	/// @see String#valueOf(char[])
	/// @since 3.9
	pub fn value_of(value: &[u16]) -> java::lang::String {
		return if value == null { null } else { String::valueOf(value) };
	}

	/// Wraps a string with a char.
	/// <pre>
	/// StringUtils.wrap(null, *)        = null
	/// StringUtils.wrap("", *)          = ""
	/// StringUtils.wrap("ab", '\0')     = "ab"
	/// StringUtils.wrap("ab", 'x')      = "xabx"
	/// StringUtils.wrap("ab", '\'')     = "'ab'"
	/// StringUtils.wrap("\"ab\"", '\"') = "\"\"ab\"\""
	/// </pre>
	/// @param str      the string to be wrapped, may be {@code null}.
	/// @param wrapWith the char that will wrap {@code str}.
	/// @return the wrapped string, or {@code null} if {@code str == null}.
	/// @since 3.4
	pub fn wrap(str: &java::lang::String, wrap_with: u16) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) || wrap_with == crate::org::apache::commons::lang3::char_utils::CharUtils::NUL {
			return str;
		}
		return wrap_with + str + wrap_with;
	}

	/// Wraps a String with another String.
	/// <p>
	/// A {@code null} input String returns {@code null}.
	/// </p>
	/// <pre>
	/// StringUtils.wrap(null, *)         = null
	/// StringUtils.wrap("", *)           = ""
	/// StringUtils.wrap("ab", null)      = "ab"
	/// StringUtils.wrap("ab", "x")       = "xabx"
	/// StringUtils.wrap("ab", "\"")      = "\"ab\""
	/// StringUtils.wrap("\"ab\"", "\"")  = "\"\"ab\"\""
	/// StringUtils.wrap("ab", "'")       = "'ab'"
	/// StringUtils.wrap("'abcd'", "'")   = "''abcd''"
	/// StringUtils.wrap("\"abcd\"", "'") = "'\"abcd\"'"
	/// StringUtils.wrap("'abcd'", "\"")  = "\"'abcd'\""
	/// </pre>
	/// @param str      the String to be wrapper, may be null.
	/// @param wrapWith the String that will wrap str.
	/// @return wrapped String, {@code null} if null String input.
	/// @since 3.4
	pub fn wrap(str: &java::lang::String, wrap_with: &java::lang::String) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) || crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(wrap_with) {
			return str;
		}
		return wrap_with.concat(str).concat(wrap_with);
	}

	/// Wraps a string with a char if that char is missing from the start or end of the given string.
	/// <p>
	/// A new {@link String} will not be created if {@code str} is already wrapped.
	/// </p>
	/// <pre>
	/// StringUtils.wrapIfMissing(null, *)        = null
	/// StringUtils.wrapIfMissing("", *)          = ""
	/// StringUtils.wrapIfMissing("ab", '\0')     = "ab"
	/// StringUtils.wrapIfMissing("ab", 'x')      = "xabx"
	/// StringUtils.wrapIfMissing("ab", '\'')     = "'ab'"
	/// StringUtils.wrapIfMissing("\"ab\"", '\"') = "\"ab\""
	/// StringUtils.wrapIfMissing("/", '/')  = "/"
	/// StringUtils.wrapIfMissing("a/b/c", '/')  = "/a/b/c/"
	/// StringUtils.wrapIfMissing("/a/b/c", '/')  = "/a/b/c/"
	/// StringUtils.wrapIfMissing("a/b/c/", '/')  = "/a/b/c/"
	/// </pre>
	/// @param str      the string to be wrapped, may be {@code null}.
	/// @param wrapWith the char that will wrap {@code str}.
	/// @return the wrapped string, or {@code null} if {@code str == null}.
	/// @since 3.5
	pub fn wrap_if_missing(str: &java::lang::String, wrap_with: u16) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) || wrap_with == crate::org::apache::commons::lang3::char_utils::CharUtils::NUL {
			return str;
		}
		/* final */ let wrap_start: bool = str.charAt(0) != wrap_with;
		/* final */ let wrap_end: bool = str.charAt(str.length() - 1) != wrap_with;
		if !wrap_start && !wrap_end {
			return str;
		}
		/* final */ let builder: StringBuilder = StringBuilder::new(str.length() + 2);
		if wrap_start {
			builder.append(wrap_with);
		}
		builder.append(str);
		if wrap_end {
			builder.append(wrap_with);
		}
		return builder.toString();
	}

	/// Wraps a string with a string if that string is missing from the start or end of the given string.
	/// <p>
	/// A new {@link String} will not be created if {@code str} is already wrapped.
	/// </p>
	/// <pre>
	/// StringUtils.wrapIfMissing(null, *)         = null
	/// StringUtils.wrapIfMissing("", *)           = ""
	/// StringUtils.wrapIfMissing("ab", null)      = "ab"
	/// StringUtils.wrapIfMissing("ab", "x")       = "xabx"
	/// StringUtils.wrapIfMissing("ab", "\"")      = "\"ab\""
	/// StringUtils.wrapIfMissing("\"ab\"", "\"")  = "\"ab\""
	/// StringUtils.wrapIfMissing("ab", "'")       = "'ab'"
	/// StringUtils.wrapIfMissing("'abcd'", "'")   = "'abcd'"
	/// StringUtils.wrapIfMissing("\"abcd\"", "'") = "'\"abcd\"'"
	/// StringUtils.wrapIfMissing("'abcd'", "\"")  = "\"'abcd'\""
	/// StringUtils.wrapIfMissing("/", "/")  = "/"
	/// StringUtils.wrapIfMissing("a/b/c", "/")  = "/a/b/c/"
	/// StringUtils.wrapIfMissing("/a/b/c", "/")  = "/a/b/c/"
	/// StringUtils.wrapIfMissing("a/b/c/", "/")  = "/a/b/c/"
	/// </pre>
	/// @param str      the string to be wrapped, may be {@code null}.
	/// @param wrapWith the string that will wrap {@code str}.
	/// @return the wrapped string, or {@code null} if {@code str == null}.
	/// @since 3.5
	pub fn wrap_if_missing(str: &java::lang::String, wrap_with: &java::lang::String) -> java::lang::String {
		if crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(str) || crate::org::apache::commons::lang3::string_utils::StringUtils::is_empty(wrap_with) {
			return str;
		}
		/* final */ let wrap_start: bool = !str.startsWith(wrap_with);
		/* final */ let wrap_end: bool = !str.endsWith(wrap_with);
		if !wrap_start && !wrap_end {
			return str;
		}
		/* final */ let builder: StringBuilder = StringBuilder::new(str.length() + wrap_with.length() + wrap_with.length());
		if wrap_start {
			builder.append(wrap_with);
		}
		builder.append(str);
		if wrap_end {
			builder.append(wrap_with);
		}
		return builder.toString();
	}

	pub fn new() -> crate::org::apache::commons::lang3::string_utils::StringUtils {
		let mut self_ = StringUtils;
	// empty
		self_
	}
}

static STRIP_ACCENTS_PATTERN: java::util::regex::Pattern = Pattern::compile("\\p{InCombiningDiacriticalMarks}+");