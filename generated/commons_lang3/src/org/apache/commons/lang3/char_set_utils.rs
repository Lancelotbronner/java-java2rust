use crate::org::apache::commons::lang3::stream::streams::Streams;

/// Operations on {@link CharSet} instances.
/// <p>This class handles {@code null} input gracefully.
/// An exception will not be thrown for a {@code null} input.
/// Each method documents its behavior in more detail.</p>
/// <p>#ThreadSafe#</p>
/// @see CharSet
/// @since 1.0
pub struct CharSetUtils;

impl CharSetUtils {
	/// Takes an argument in set-syntax, see evaluateSet,
	/// and identifies whether any of the characters are present in the specified string.
	/// <pre>
	/// CharSetUtils.containsAny(null, *)        = false
	/// CharSetUtils.containsAny("", *)          = false
	/// CharSetUtils.containsAny(*, null)        = false
	/// CharSetUtils.containsAny(*, "")          = false
	/// CharSetUtils.containsAny("hello", "k-p") = true
	/// CharSetUtils.containsAny("hello", "a-d") = false
	/// </pre>
	/// @see CharSet#getInstance(String...) for set-syntax.
	/// @param str  String to look for characters in, may be null
	/// @param set  String[] set of characters to identify, may be null
	/// @return whether or not the characters in the set are in the primary string
	/// @since 3.2
	pub fn contains_any(str: &java::lang::String, set: &[java::lang::String]) -> bool {
		if StringUtils::is_empty(str) || crate::org::apache::commons::lang3::char_set_utils::CharSetUtils::deep_empty(set) {
			return false;
		}
		/* final */ let chars: CharSet = CharSet::get_instance(set);
		for /* final */ c in str.toCharArray() {
			if chars.contains(c) {
				return true;
			}
		}
		return false;
	}

	/// Takes an argument in set-syntax, see evaluateSet,
	/// and returns the number of characters present in the specified string.
	/// <pre>
	/// CharSetUtils.count(null, *)        = 0
	/// CharSetUtils.count("", *)          = 0
	/// CharSetUtils.count(*, null)        = 0
	/// CharSetUtils.count(*, "")          = 0
	/// CharSetUtils.count("hello", "k-p") = 3
	/// CharSetUtils.count("hello", "a-e") = 1
	/// </pre>
	/// @see CharSet#getInstance(String...) for set-syntax.
	/// @param str  String to count characters in, may be null
	/// @param set  String[] set of characters to count, may be null
	/// @return the character count, zero if null string input
	pub fn count(str: &java::lang::String, set: &[java::lang::String]) -> i32 {
		if StringUtils::is_empty(str) || crate::org::apache::commons::lang3::char_set_utils::CharSetUtils::deep_empty(set) {
			return 0;
		}
		/* final */ let chars: CharSet = CharSet::get_instance(set);
		let mut count: i32 = 0;
		for /* final */ c in str.toCharArray() {
			if chars.contains(c) {
				count += 1;
			}
		}
		return count;
	}

	/// Determines whether or not all the Strings in an array are
	/// empty or not.
	/// @param strings String[] whose elements are being checked for emptiness
	/// @return whether or not the String is empty
	fn deep_empty(strings: &[java::lang::String]) -> bool {
		return Streams::of(strings).allMatch(StringUtils::isEmpty);
	}

	/// Takes an argument in set-syntax, see evaluateSet,
	/// and deletes any of characters present in the specified string.
	/// <pre>
	/// CharSetUtils.delete(null, *)        = null
	/// CharSetUtils.delete("", *)          = ""
	/// CharSetUtils.delete(*, null)        = *
	/// CharSetUtils.delete(*, "")          = *
	/// CharSetUtils.delete("hello", "hl")  = "eo"
	/// CharSetUtils.delete("hello", "le")  = "ho"
	/// </pre>
	/// @see CharSet#getInstance(String...) for set-syntax.
	/// @param str  String to delete characters from, may be null
	/// @param set  String[] set of characters to delete, may be null
	/// @return the modified String, {@code null} if null string input
	pub fn delete(str: &java::lang::String, set: &[java::lang::String]) -> java::lang::String {
		if StringUtils::is_empty(str) || crate::org::apache::commons::lang3::char_set_utils::CharSetUtils::deep_empty(set) {
			return str;
		}
		return crate::org::apache::commons::lang3::char_set_utils::CharSetUtils::modify(str, set, false);
	}

	/// Takes an argument in set-syntax, see evaluateSet,
	/// and keeps any of characters present in the specified string.
	/// <pre>
	/// CharSetUtils.keep(null, *)        = null
	/// CharSetUtils.keep("", *)          = ""
	/// CharSetUtils.keep(*, null)        = ""
	/// CharSetUtils.keep(*, "")          = ""
	/// CharSetUtils.keep("hello", "hl")  = "hll"
	/// CharSetUtils.keep("hello", "le")  = "ell"
	/// </pre>
	/// @see CharSet#getInstance(String...) for set-syntax.
	/// @param str  String to keep characters from, may be null
	/// @param set  String[] set of characters to keep, may be null
	/// @return the modified String, {@code null} if null string input
	/// @since 2.0
	pub fn keep(str: &java::lang::String, set: &[java::lang::String]) -> java::lang::String {
		if str == null {
			unimplemented!();
		}
		if str.isEmpty() || crate::org::apache::commons::lang3::char_set_utils::CharSetUtils::deep_empty(set) {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return crate::org::apache::commons::lang3::char_set_utils::CharSetUtils::modify(str, set, true);
	}

	/// Implements delete and keep.
	/// @param str String to modify characters within
	/// @param set String[] set of characters to modify
	/// @param expect whether to evaluate on match, or non-match
	/// @return the modified String, not null
	fn modify(str: &java::lang::String, set: &[java::lang::String], expect: bool) -> java::lang::String {
		/* final */ let chars: CharSet = CharSet::get_instance(set);
		/* final */ let buffer: StringBuilder = StringBuilder::new(&str.length());
		/* final */ let chrs: [char; _] = str.toCharArray();
		for /* final */ chr in chrs {
			if chars.contains(chr) == expect {
				buffer.append(chr);
			}
		}
		return buffer.toString();
	}

	/// Squeezes any repetitions of a character that is mentioned in the
	/// supplied set.
	/// <pre>
	/// CharSetUtils.squeeze(null, *)        = null
	/// CharSetUtils.squeeze("", *)          = ""
	/// CharSetUtils.squeeze(*, null)        = *
	/// CharSetUtils.squeeze(*, "")          = *
	/// CharSetUtils.squeeze("hello", "k-p") = "helo"
	/// CharSetUtils.squeeze("hello", "a-e") = "hello"
	/// </pre>
	/// @see CharSet#getInstance(String...) for set-syntax.
	/// @param str  the string to squeeze, may be null
	/// @param set  the character set to use for manipulation, may be null
	/// @return the modified String, {@code null} if null string input
	pub fn squeeze(str: &java::lang::String, set: &[java::lang::String]) -> java::lang::String {
		if StringUtils::is_empty(str) || crate::org::apache::commons::lang3::char_set_utils::CharSetUtils::deep_empty(set) {
			return str;
		}
		/* final */ let chars: CharSet = CharSet::get_instance(set);
		/* final */ let buffer: StringBuilder = StringBuilder::new(&str.length());
		/* final */ let chrs: [char; _] = str.toCharArray();
		/* final */ let sz: i32 = chrs.length;
		let mut last_char: char = chrs[0];
		let mut ch: char;
		let mut in_chars: Character = null;
		let mut not_in_chars: Character = null;
		buffer.append(last_char);
		for i in 1..sz {
			ch = chrs[i];
			if ch == last_char {
				if in_chars != null && ch == in_chars {
					continue;
				}
				if not_in_chars == null || ch != not_in_chars {
					if chars.contains(ch) {
						in_chars = ch;
						continue;
					}
					not_in_chars = ch;
				}
			}
			buffer.append(ch);
			last_char = ch;
		}
		return buffer.toString();
	}

	pub fn new() -> crate::org::apache::commons::lang3::char_set_utils::CharSetUtils {
		let mut self_ = CharSetUtils;
		self_
	}
}