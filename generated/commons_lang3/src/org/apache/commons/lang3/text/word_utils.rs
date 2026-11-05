use java::util::regex::Matcher;
use java::util::regex::Pattern;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::string_utils::StringUtils;

/// Operations on Strings that contain words.
/// <p>This class tries to handle {@code null} input gracefully.
/// An exception will not be thrown for a {@code null} input.
/// Each method documents its behavior in more detail.</p>
/// @since 2.0
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/WordUtils.html">
/// WordUtils</a>.
pub struct WordUtils;

impl WordUtils {
	/// Capitalizes all the whitespace separated words in a String.
	/// Only the first character of each word is changed. To convert the
	/// rest of each word to lowercase at the same time,
	/// use {@link #capitalizeFully(String)}.
	/// <p>Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// A {@code null} input String returns {@code null}.
	/// Capitalization uses the Unicode title case, normally equivalent to
	/// upper case.</p>
	/// <pre>
	/// WordUtils.capitalize(null)        = null
	/// WordUtils.capitalize("")          = ""
	/// WordUtils.capitalize("i am FINE") = "I Am FINE"
	/// </pre>
	/// @param str  the String to capitalize, may be null.
	/// @return capitalized String, {@code null} if null String input.
	/// @see #uncapitalize(String)
	/// @see #capitalizeFully(String)
	pub fn capitalize(str: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::text::word_utils::WordUtils::capitalize(str, null);
	}

	/// Capitalizes all the delimiter separated words in a String.
	/// Only the first character of each word is changed. To convert the
	/// rest of each word to lowercase at the same time,
	/// use {@link #capitalizeFully(String, char[])}.
	/// <p>The delimiters represent a set of characters understood to separate words.
	/// The first string character and the first non-delimiter character after a
	/// delimiter will be capitalized.</p>
	/// <p>A {@code null} input String returns {@code null}.
	/// Capitalization uses the Unicode title case, normally equivalent to
	/// upper case.</p>
	/// <pre>
	/// WordUtils.capitalize(null, *)            = null
	/// WordUtils.capitalize("", *)              = ""
	/// WordUtils.capitalize(*, new char[0])     = *
	/// WordUtils.capitalize("i am fine", null)  = "I Am Fine"
	/// WordUtils.capitalize("i aM.fine", {'.'}) = "I aM.Fine"
	/// </pre>
	/// @param str  the String to capitalize, may be null.
	/// @param delimiters  set of characters to determine capitalization, null means whitespace.
	/// @return capitalized String, {@code null} if null String input.
	/// @see #uncapitalize(String)
	/// @see #capitalizeFully(String)
	/// @since 2.1
	pub fn capitalize(str: &java::lang::String, delimiters: &[u16]) -> java::lang::String {
		/* final */ let delim_len: i32 = if delimiters == null { -1 } else { delimiters.length };
		if StringUtils::is_empty(str) || delim_len == 0 {
			return str;
		}
		/* final */ let buffer: [char; _] = str.toCharArray();
		let mut capitalize_next: bool = true;
		for i in 0..buffer.length {
			/* final */ let ch: char = buffer[i];
			if crate::org::apache::commons::lang3::text::word_utils::WordUtils::is_delimiter(ch, delimiters) {
				capitalize_next = true;
			} else if capitalize_next {
				buffer[i] = Character::toTitleCase(ch);
				capitalize_next = false;
			}
		}
		return String::new(buffer);
	}

	/// Converts all the whitespace separated words in a String into capitalized words,
	/// that is each word is made up of a titlecase character and then a series of
	/// lowercase characters.
	/// <p>Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// A {@code null} input String returns {@code null}.
	/// Capitalization uses the Unicode title case, normally equivalent to
	/// upper case.</p>
	/// <pre>
	/// WordUtils.capitalizeFully(null)        = null
	/// WordUtils.capitalizeFully("")          = ""
	/// WordUtils.capitalizeFully("i am FINE") = "I Am Fine"
	/// </pre>
	/// @param str  the String to capitalize, may be null.
	/// @return capitalized String, {@code null} if null String input.
	pub fn capitalize_fully(str: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::text::word_utils::WordUtils::capitalize_fully(str, null);
	}

	/// Converts all the delimiter separated words in a String into capitalized words,
	/// that is each word is made up of a titlecase character and then a series of
	/// lowercase characters.
	/// <p>The delimiters represent a set of characters understood to separate words.
	/// The first string character and the first non-delimiter character after a
	/// delimiter will be capitalized.</p>
	/// <p>A {@code null} input String returns {@code null}.
	/// Capitalization uses the Unicode title case, normally equivalent to
	/// upper case.</p>
	/// <pre>
	/// WordUtils.capitalizeFully(null, *)            = null
	/// WordUtils.capitalizeFully("", *)              = ""
	/// WordUtils.capitalizeFully(*, null)            = *
	/// WordUtils.capitalizeFully(*, new char[0])     = *
	/// WordUtils.capitalizeFully("i aM.fine", {'.'}) = "I am.Fine"
	/// </pre>
	/// @param str  the String to capitalize, may be null.
	/// @param delimiters  set of characters to determine capitalization, null means whitespace.
	/// @return capitalized String, {@code null} if null String input.
	/// @since 2.1
	pub fn capitalize_fully(str: &java::lang::String, delimiters: &[u16]) -> java::lang::String {
		/* final */ let delim_len: i32 = if delimiters == null { -1 } else { delimiters.length };
		if StringUtils::is_empty(str) || delim_len == 0 {
			return str;
		}
		return crate::org::apache::commons::lang3::text::word_utils::WordUtils::capitalize(&str.toLowerCase(), delimiters);
	}

	/// Checks if the String contains all words in the given array.
	/// <p>
	/// A {@code null} String will return {@code false}. A {@code null}, zero
	/// length search array or if one element of array is null will return {@code false}.
	/// </p>
	/// <pre>
	/// WordUtils.containsAllWords(null, *)            = false
	/// WordUtils.containsAllWords("", *)              = false
	/// WordUtils.containsAllWords(*, null)            = false
	/// WordUtils.containsAllWords(*, [])              = false
	/// WordUtils.containsAllWords("abcd", "ab", "cd") = false
	/// WordUtils.containsAllWords("abc def", "def", "abc") = true
	/// </pre>
	/// @param word The CharSequence to check, may be null.
	/// @param words The array of String words to search for, may be null.
	/// @return {@code true} if all search words are found, {@code false} otherwise.
	/// @since 3.5
	pub fn contains_all_words(word: &java::lang::CharSequence, words: &[java::lang::CharSequence]) -> bool {
		if StringUtils::is_empty(word) || ArrayUtils::is_empty(words) {
			return false;
		}
		for /* final */ w in words {
			if StringUtils::is_blank(w) {
				return false;
			}
			/* final */ let p: Pattern = Pattern::compile(".*\\b" + Pattern::quote(&w.toString()) + "\\b.*");
			if !p.matcher(word).matches() {
				return false;
			}
		}
		return true;
	}

	/// Extracts the initial characters from each word in the String.
	/// <p>All first characters after whitespace are returned as a new string.
	/// Their case is not changed.</p>
	/// <p>Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// A {@code null} input String returns {@code null}.</p>
	/// <pre>
	/// WordUtils.initials(null)             = null
	/// WordUtils.initials("")               = ""
	/// WordUtils.initials("Ben John Lee")   = "BJL"
	/// WordUtils.initials("Ben J.Lee")      = "BJ"
	/// </pre>
	/// @param str  the String to get initials from, may be null.
	/// @return String of initial letters, {@code null} if null String input.
	/// @see #initials(String,char[])
	/// @since 2.2
	pub fn initials(str: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::text::word_utils::WordUtils::initials(str, null);
	}

	/// Extracts the initial characters from each word in the String.
	/// <p>All first characters after the defined delimiters are returned as a new string.
	/// Their case is not changed.</p>
	/// <p>If the delimiters array is null, then Whitespace is used.
	/// Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// A {@code null} input String returns {@code null}.
	/// An empty delimiter array returns an empty String.</p>
	/// <pre>
	/// WordUtils.initials(null, *)                = null
	/// WordUtils.initials("", *)                  = ""
	/// WordUtils.initials("Ben John Lee", null)   = "BJL"
	/// WordUtils.initials("Ben J.Lee", null)      = "BJ"
	/// WordUtils.initials("Ben J.Lee", [' ','.']) = "BJL"
	/// WordUtils.initials(*, new char[0])         = ""
	/// </pre>
	/// @param str  the String to get initials from, may be null.
	/// @param delimiters  set of characters to determine words, null means whitespace.
	/// @return String of initial characters, {@code null} if null String input.
	/// @see #initials(String)
	/// @since 2.2
	pub fn initials(str: &java::lang::String, delimiters: &[u16]) -> java::lang::String {
		if StringUtils::is_empty(str) {
			return str;
		}
		if delimiters != null && delimiters.length == 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let str_len: i32 = str.length();
		/* final */ let buf: [Option<char>; str_len / 2 + 1] = [None; str_len / 2 + 1];
		let mut count: i32 = 0;
		let mut last_was_gap: bool = true;
		for i in 0..str_len {
			/* final */ let ch: char = str.charAt(i);
			if crate::org::apache::commons::lang3::text::word_utils::WordUtils::is_delimiter(ch, delimiters) {
				last_was_gap = true;
				// ignore ch
				continue;
			}
			if last_was_gap {
				buf[{ let count_ = count; count += 1; count_ }] = ch;
				last_was_gap = false;
			}
		}
		return String::new(buf, 0, count);
	}

	/// Tests if the character is a delimiter.
	/// @param ch  the character to check.
	/// @param delimiters  the delimiters.
	/// @return true if it is a delimiter.
	fn is_delimiter(ch: u16, delimiters: &[u16]) -> bool {
		return if delimiters == null { Character::isWhitespace(ch) } else { ArrayUtils::contains(delimiters, ch) };
	}

	/// Swaps the case of a String using a word based algorithm.
	/// <ul>
	/// <li>Upper case character converts to Lower case</li>
	/// <li>Title case character converts to Lower case</li>
	/// <li>Lower case character after Whitespace or at start converts to Title case</li>
	/// <li>Other Lower case character converts to Upper case</li>
	/// </ul>
	/// <p>Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// A {@code null} input String returns {@code null}.</p>
	/// <pre>
	/// StringUtils.swapCase(null)                 = null
	/// StringUtils.swapCase("")                   = ""
	/// StringUtils.swapCase("The dog has a BONE") = "tHE DOG HAS A bone"
	/// </pre>
	/// @param str  the String to swap case, may be null.
	/// @return A new String, {@code null} if null String input.
	pub fn swap_case(str: &java::lang::String) -> java::lang::String {
		if StringUtils::is_empty(str) {
			return str;
		}
		/* final */ let buffer: [char; _] = str.toCharArray();
		let mut whitespace: bool = true;
		for i in 0..buffer.length {
			/* final */ let ch: char = buffer[i];
			if Character::isUpperCase(ch) || Character::isTitleCase(ch) {
				buffer[i] = Character::toLowerCase(ch);
				whitespace = false;
			} else if Character::isLowerCase(ch) {
				if whitespace {
					buffer[i] = Character::toTitleCase(ch);
					whitespace = false;
				} else {
					buffer[i] = Character::toUpperCase(ch);
				}
			} else {
				whitespace = Character::isWhitespace(ch);
			}
		}
		return String::new(buffer);
	}

	/// Uncapitalizes all the whitespace separated words in a String.
	/// Only the first character of each word is changed.
	/// <p>Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// A {@code null} input String returns {@code null}.</p>
	/// <pre>
	/// WordUtils.uncapitalize(null)        = null
	/// WordUtils.uncapitalize("")          = ""
	/// WordUtils.uncapitalize("I Am FINE") = "i am fINE"
	/// </pre>
	/// @param str  the String to uncapitalize, may be null.
	/// @return uncapitalized String, {@code null} if null String input.
	/// @see #capitalize(String)
	pub fn uncapitalize(str: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::text::word_utils::WordUtils::uncapitalize(str, null);
	}

	/// Uncapitalizes all the whitespace separated words in a String.
	/// Only the first character of each word is changed.
	/// <p>The delimiters represent a set of characters understood to separate words.
	/// The first string character and the first non-delimiter character after a
	/// delimiter will be uncapitalized.</p>
	/// <p>Whitespace is defined by {@link Character#isWhitespace(char)}.
	/// A {@code null} input String returns {@code null}.</p>
	/// <pre>
	/// WordUtils.uncapitalize(null, *)            = null
	/// WordUtils.uncapitalize("", *)              = ""
	/// WordUtils.uncapitalize(*, null)            = *
	/// WordUtils.uncapitalize(*, new char[0])     = *
	/// WordUtils.uncapitalize("I AM.FINE", {'.'}) = "i AM.fINE"
	/// </pre>
	/// @param str  the String to uncapitalize, may be null.
	/// @param delimiters  set of characters to determine uncapitalization, null means whitespace.
	/// @return uncapitalized String, {@code null} if null String input.
	/// @see #capitalize(String)
	/// @since 2.1
	pub fn uncapitalize(str: &java::lang::String, delimiters: &[u16]) -> java::lang::String {
		/* final */ let delim_len: i32 = if delimiters == null { -1 } else { delimiters.length };
		if StringUtils::is_empty(str) || delim_len == 0 {
			return str;
		}
		/* final */ let buffer: [char; _] = str.toCharArray();
		let mut uncapitalize_next: bool = true;
		for i in 0..buffer.length {
			/* final */ let ch: char = buffer[i];
			if crate::org::apache::commons::lang3::text::word_utils::WordUtils::is_delimiter(ch, delimiters) {
				uncapitalize_next = true;
			} else if uncapitalize_next {
				buffer[i] = Character::toLowerCase(ch);
				uncapitalize_next = false;
			}
		}
		return String::new(buffer);
	}

	/// Wraps a single line of text, identifying words by {@code ' '}.
	/// <p>New lines will be separated by the system property line separator.
	/// Very long words, such as URLs will <em>not</em> be wrapped.</p>
	/// <p>Leading spaces on a new line are stripped.
	/// Trailing spaces are not stripped.</p>
	/// <table border="1">
	/// <caption>Examples</caption>
	/// <tr>
	/// <th>input</th>
	/// <th>wrapLength</th>
	/// <th>result</th>
	/// </tr>
	/// <tr>
	/// <td>null</td>
	/// <td>*</td>
	/// <td>null</td>
	/// </tr>
	/// <tr>
	/// <td>""</td>
	/// <td>*</td>
	/// <td>""</td>
	/// </tr>
	/// <tr>
	/// <td>"Here is one line of text that is going to be wrapped after 20 columns."</td>
	/// <td>20</td>
	/// <td>"Here is one line of\ntext that is going\nto be wrapped after\n20 columns."</td>
	/// </tr>
	/// <tr>
	/// <td>"Click here to jump to the commons website - https://commons.apache.org"</td>
	/// <td>20</td>
	/// <td>"Click here to jump\nto the commons\nwebsite -\nhttps://commons.apache.org"</td>
	/// </tr>
	/// <tr>
	/// <td>"Click here, https://commons.apache.org, to jump to the commons website"</td>
	/// <td>20</td>
	/// <td>"Click here,\nhttps://commons.apache.org,\nto jump to the\ncommons website"</td>
	/// </tr>
	/// </table>
	/// (assuming that '\n' is the systems line separator)
	/// @param str  the String to be word wrapped, may be null.
	/// @param wrapLength  the column to wrap the words at, less than 1 is treated as 1.
	/// @return a line with newlines inserted, {@code null} if null input.
	pub fn wrap(str: &java::lang::String, wrap_length: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::text::word_utils::WordUtils::wrap(str, wrap_length, null, false);
	}

	/// Wraps a single line of text, identifying words by {@code ' '}.
	/// <p>Leading spaces on a new line are stripped.
	/// Trailing spaces are not stripped.</p>
	/// <table border="1">
	/// <caption>Examples</caption>
	/// <tr>
	/// <th>input</th>
	/// <th>wrapLength</th>
	/// <th>newLineString</th>
	/// <th>wrapLongWords</th>
	/// <th>result</th>
	/// </tr>
	/// <tr>
	/// <td>null</td>
	/// <td>*</td>
	/// <td>*</td>
	/// <td>true/false</td>
	/// <td>null</td>
	/// </tr>
	/// <tr>
	/// <td>""</td>
	/// <td>*</td>
	/// <td>*</td>
	/// <td>true/false</td>
	/// <td>""</td>
	/// </tr>
	/// <tr>
	/// <td>"Here is one line of text that is going to be wrapped after 20 columns."</td>
	/// <td>20</td>
	/// <td>"\n"</td>
	/// <td>true/false</td>
	/// <td>"Here is one line of\ntext that is going\nto be wrapped after\n20 columns."</td>
	/// </tr>
	/// <tr>
	/// <td>"Here is one line of text that is going to be wrapped after 20 columns."</td>
	/// <td>20</td>
	/// <td>"&lt;br /&gt;"</td>
	/// <td>true/false</td>
	/// <td>"Here is one line of&lt;br /&gt;text that is going&lt;br /&gt;to be wrapped after&lt;br /&gt;20 columns."</td>
	/// </tr>
	/// <tr>
	/// <td>"Here is one line of text that is going to be wrapped after 20 columns."</td>
	/// <td>20</td>
	/// <td>null</td>
	/// <td>true/false</td>
	/// <td>"Here is one line of" + systemNewLine + "text that is going" + systemNewLine + "to be wrapped after" + systemNewLine + "20 columns."</td>
	/// </tr>
	/// <tr>
	/// <td>"Click here to jump to the commons website - https://commons.apache.org"</td>
	/// <td>20</td>
	/// <td>"\n"</td>
	/// <td>false</td>
	/// <td>"Click here to jump\nto the commons\nwebsite -\nhttps://commons.apache.org"</td>
	/// </tr>
	/// <tr>
	/// <td>"Click here to jump to the commons website - https://commons.apache.org"</td>
	/// <td>20</td>
	/// <td>"\n"</td>
	/// <td>true</td>
	/// <td>"Click here to jump\nto the commons\nwebsite -\nhttps://commons.apach\ne.org"</td>
	/// </tr>
	/// </table>
	/// @param str  the String to be word wrapped, may be null.
	/// @param wrapLength  the column to wrap the words at, less than 1 is treated as 1.
	/// @param newLineStr  the string to insert for a new line,
	/// {@code null} uses the system property line separator.
	/// @param wrapLongWords  true if long words (such as URLs) should be wrapped.
	/// @return a line with newlines inserted, {@code null} if null input.
	pub fn wrap(str: &java::lang::String, wrap_length: i32, new_line_str: &java::lang::String, wrap_long_words: bool) -> java::lang::String {
		return crate::org::apache::commons::lang3::text::word_utils::WordUtils::wrap(str, wrap_length, new_line_str, wrap_long_words, " ");
	}

	/// Wraps a single line of text, identifying words by {@code wrapOn}.
	/// <p>Leading spaces on a new line are stripped.
	/// Trailing spaces are not stripped.</p>
	/// <table border="1">
	/// <caption>Examples</caption>
	/// <tr>
	/// <th>input</th>
	/// <th>wrapLength</th>
	/// <th>newLineString</th>
	/// <th>wrapLongWords</th>
	/// <th>wrapOn</th>
	/// <th>result</th>
	/// </tr>
	/// <tr>
	/// <td>null</td>
	/// <td>*</td>
	/// <td>*</td>
	/// <td>true/false</td>
	/// <td>*</td>
	/// <td>null</td>
	/// </tr>
	/// <tr>
	/// <td>""</td>
	/// <td>*</td>
	/// <td>*</td>
	/// <td>true/false</td>
	/// <td>*</td>
	/// <td>""</td>
	/// </tr>
	/// <tr>
	/// <td>"Here is one line of text that is going to be wrapped after 20 columns."</td>
	/// <td>20</td>
	/// <td>"\n"</td>
	/// <td>true/false</td>
	/// <td>" "</td>
	/// <td>"Here is one line of\ntext that is going\nto be wrapped after\n20 columns."</td>
	/// </tr>
	/// <tr>
	/// <td>"Here is one line of text that is going to be wrapped after 20 columns."</td>
	/// <td>20</td>
	/// <td>"&lt;br /&gt;"</td>
	/// <td>true/false</td>
	/// <td>" "</td>
	/// <td>"Here is one line of&lt;br /&gt;text that is going&lt;br /&gt;to be wrapped after&lt;br /&gt;20 columns."</td>
	/// </tr>
	/// <tr>
	/// <td>"Here is one line of text that is going to be wrapped after 20 columns."</td>
	/// <td>20</td>
	/// <td>null</td>
	/// <td>true/false</td>
	/// <td>" "</td>
	/// <td>"Here is one line of" + systemNewLine + "text that is going" + systemNewLine + "to be wrapped after" + systemNewLine + "20 columns."</td>
	/// </tr>
	/// <tr>
	/// <td>"Click here to jump to the commons website - https://commons.apache.org"</td>
	/// <td>20</td>
	/// <td>"\n"</td>
	/// <td>false</td>
	/// <td>" "</td>
	/// <td>"Click here to jump\nto the commons\nwebsite -\nhttps://commons.apache.org"</td>
	/// </tr>
	/// <tr>
	/// <td>"Click here to jump to the commons website - https://commons.apache.org"</td>
	/// <td>20</td>
	/// <td>"\n"</td>
	/// <td>true</td>
	/// <td>" "</td>
	/// <td>"Click here to jump\nto the commons\nwebsite -\nhttps://commons.apach\ne.org"</td>
	/// </tr>
	/// <tr>
	/// <td>"flammable/inflammable"</td>
	/// <td>20</td>
	/// <td>"\n"</td>
	/// <td>true</td>
	/// <td>"/"</td>
	/// <td>"flammable\ninflammable"</td>
	/// </tr>
	/// </table>
	/// @param str  the String to be word wrapped, may be null.
	/// @param wrapLength  the column to wrap the words at, less than 1 is treated as 1.
	/// @param newLineStr  the string to insert for a new line,
	/// {@code null} uses the system property line separator.
	/// @param wrapLongWords  true if long words (such as URLs) should be wrapped.
	/// @param wrapOn regex expression to be used as a breakable characters,
	/// if blank string is provided a space character will be used.
	/// @return a line with newlines inserted, {@code null} if null input.
	pub fn wrap(str: &java::lang::String, mut wrap_length: i32, new_line_str: &mut java::lang::String, wrap_long_words: bool, wrap_on: &mut java::lang::String) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		if new_line_str == null {
			new_line_str = System::lineSeparator();
		}
		if wrap_length < 1 {
			wrap_length = 1;
		}
		if StringUtils::is_blank(wrap_on) {
			wrap_on = " ";
		}
		/* final */ let pattern_to_wrap_on: Pattern = Pattern::compile(wrap_on);
		/* final */ let input_line_length: i32 = str.length();
		let mut offset: i32 = 0;
		/* final */ let wrapped_line: StringBuilder = StringBuilder::new(input_line_length + 32);
		while offset < input_line_length {
			let mut space_to_wrap_at: i32 = -1;
			let mut matcher: Matcher = pattern_to_wrap_on.matcher(&str.substring(offset, &Math::min(Math::min(Integer::MAX_VALUE, offset + wrap_length + 1) as i32, input_line_length)));
			if matcher.find() {
				if matcher.start() == 0 {
					offset += matcher.end();
					continue;
				}
				space_to_wrap_at = matcher.start() + offset;
			}
			// only last line without leading spaces is left
			if input_line_length - offset <= wrap_length {
				break;
			}
			while matcher.find() {
				space_to_wrap_at = matcher.start() + offset;
			}
			if space_to_wrap_at >= offset {
				// normal case
				wrapped_line.append(str, offset, space_to_wrap_at);
				wrapped_line.append(new_line_str);
				offset = space_to_wrap_at + 1;
			} else // really long word or URL
			if wrap_long_words {
				// wrap really long word one line at a time
				wrapped_line.append(str, offset, wrap_length + offset);
				wrapped_line.append(new_line_str);
				offset += wrap_length;
			} else {
				// do not wrap really long word, just extend beyond limit
				matcher = pattern_to_wrap_on.matcher(&str.substring(offset + wrap_length));
				if matcher.find() {
					space_to_wrap_at = matcher.start() + offset + wrap_length;
				}
				if space_to_wrap_at >= 0 {
					wrapped_line.append(str, offset, space_to_wrap_at);
					wrapped_line.append(new_line_str);
					offset = space_to_wrap_at + 1;
				} else {
					wrapped_line.append(str, offset, &str.length());
					offset = input_line_length;
				}
			}
		}
		// Whatever is left in line is short enough to just pass through
		wrapped_line.append(str, offset, &str.length());
		return wrapped_line.toString();
	}

	pub fn new() -> crate::org::apache::commons::lang3::text::word_utils::WordUtils {
		let mut self_ = WordUtils;
		self_
	}
}