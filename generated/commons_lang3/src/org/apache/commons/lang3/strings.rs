use crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
use crate::org::apache::commons::lang3::builder::abstract_supplier::AbstractSupplier;
use crate::org::apache::commons::lang3::function::to_boolean_bi_function::ToBooleanBiFunction;

/// String operations where you choose case-sensitive {@link #CS} vs. case-insensitive {@link #CI} through a singleton instance.
/// @see CharSequenceUtils
/// @see StringUtils
/// @since 3.18.0
pub struct Strings {
	ignore_case: bool,
	null_is_less: bool,
}

impl Strings {
	/// Constructs a new {@link Builder} instance.
	/// @return a new {@link Builder} instance.
	pub fn builder() -> crate::org::apache::commons::lang3::strings::Builder {
		return Builder::new();
	}

	/// Tests if the CharSequence contains any of the CharSequences in the given array.
	/// <p>
	/// A {@code null} {@code cs} CharSequence will return {@code false}. A {@code null} or zero length search array will return {@code false}.
	/// </p>
	/// @param cs                  The CharSequence to check, may be null
	/// @param searchCharSequences The array of CharSequences to search for, may be null. Individual CharSequences may be null as well.
	/// @return {@code true} if any of the search CharSequences are found, {@code false} otherwise
	fn contains_any(test: &crate::org::apache::commons::lang3::function::to_boolean_bi_function::ToBooleanBiFunction, cs: &java::lang::CharSequence, search_char_sequences: &[java::lang::CharSequence]) -> bool {
		if StringUtils::is_empty(cs) || ArrayUtils::is_empty(search_char_sequences) {
			return false;
		}
		for /* final */ search_char_sequence in search_char_sequences {
			if test.apply_as_boolean(cs, search_char_sequence) {
				return true;
			}
		}
		return false;
	}

	/// Tests for equality in a null-safe manner.
	/// See JDK-8015417.
	fn eq(o1: &java::lang::Object, o2: &java::lang::Object) -> bool {
		return if o1 == null { o2 == null } else { o1.equals(o2) };
	}

	fn new(ignore_case: bool, null_is_less: bool) -> crate::org::apache::commons::lang3::strings::Strings {
		let mut self_ = Strings {
			ignore_case: false,
			null_is_less: false,
		};

		self_.ignoreCase = ignore_case;
		self_.nullIsLess = null_is_less;
		self_
	}

	/// Appends the suffix to the end of the string if the string does not already end with the suffix.
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.appendIfMissing(null, null)      = null
	/// Strings.CS.appendIfMissing("abc", null)     = "abc"
	/// Strings.CS.appendIfMissing("", "xyz"        = "xyz"
	/// Strings.CS.appendIfMissing("abc", "xyz")    = "abcxyz"
	/// Strings.CS.appendIfMissing("abcxyz", "xyz") = "abcxyz"
	/// Strings.CS.appendIfMissing("abcXYZ", "xyz") = "abcXYZxyz"
	/// </pre>
	/// <p>
	/// With additional suffixes:
	/// </p>
	/// <pre>
	/// Strings.CS.appendIfMissing(null, null, null)       = null
	/// Strings.CS.appendIfMissing("abc", null, null)      = "abc"
	/// Strings.CS.appendIfMissing("", "xyz", null)        = "xyz"
	/// Strings.CS.appendIfMissing("abc", "xyz", new CharSequence[]{null}) = "abcxyz"
	/// Strings.CS.appendIfMissing("abc", "xyz", "")       = "abc"
	/// Strings.CS.appendIfMissing("abc", "xyz", "mno")    = "abcxyz"
	/// Strings.CS.appendIfMissing("abcxyz", "xyz", "mno") = "abcxyz"
	/// Strings.CS.appendIfMissing("abcmno", "xyz", "mno") = "abcmno"
	/// Strings.CS.appendIfMissing("abcXYZ", "xyz", "mno") = "abcXYZxyz"
	/// Strings.CS.appendIfMissing("abcMNO", "xyz", "mno") = "abcMNOxyz"
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.appendIfMissing(null, null)      = null
	/// Strings.CI.appendIfMissing("abc", null)     = "abc"
	/// Strings.CI.appendIfMissing("", "xyz")       = "xyz"
	/// Strings.CI.appendIfMissing("abc", "xyz")    = "abcxyz"
	/// Strings.CI.appendIfMissing("abcxyz", "xyz") = "abcxyz"
	/// Strings.CI.appendIfMissing("abcXYZ", "xyz") = "abcXYZ"
	/// </pre>
	/// <p>
	/// With additional suffixes:
	/// </p>
	/// <pre>
	/// Strings.CI.appendIfMissing(null, null, null)       = null
	/// Strings.CI.appendIfMissing("abc", null, null)      = "abc"
	/// Strings.CI.appendIfMissing("", "xyz", null)        = "xyz"
	/// Strings.CI.appendIfMissing("abc", "xyz", new CharSequence[]{null}) = "abcxyz"
	/// Strings.CI.appendIfMissing("abc", "xyz", "")       = "abc"
	/// Strings.CI.appendIfMissing("abc", "xyz", "mno")    = "abcxyz"
	/// Strings.CI.appendIfMissing("abcxyz", "xyz", "mno") = "abcxyz"
	/// Strings.CI.appendIfMissing("abcmno", "xyz", "mno") = "abcmno"
	/// Strings.CI.appendIfMissing("abcXYZ", "xyz", "mno") = "abcXYZ"
	/// Strings.CI.appendIfMissing("abcMNO", "xyz", "mno") = "abcMNO"
	/// </pre>
	/// @param str      The string.
	/// @param suffix   The suffix to append to the end of the string.
	/// @param suffixes Additional suffixes that are valid terminators (optional).
	/// @return A new String if suffix was appended, the same string otherwise.
	pub fn append_if_missing(&self, str: &java::lang::String, suffix: &java::lang::CharSequence, suffixes: &[java::lang::CharSequence]) -> java::lang::String {
		if str == null || StringUtils::is_empty(suffix) || self.ends_with(str, suffix) {
			return str;
		}
		if ArrayUtils::is_not_empty(suffixes) {
			for /* final */ s in suffixes {
				if self.ends_with(str, s) {
					return str;
				}
			}
		}
		return str + suffix;
	}

	/// Compare two Strings lexicographically, like {@link String#compareTo(String)}.
	/// <p>
	/// The return values are:
	/// </p>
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
	/// {@code null} value is considered less than non-{@code null} value. Two {@code null} references are considered equal.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>{@code
	/// Strings.CS.compare(null, null)   = 0
	/// Strings.CS.compare(null , "a")   < 0
	/// Strings.CS.compare("a", null)   > 0
	/// Strings.CS.compare("abc", "abc") = 0
	/// Strings.CS.compare("a", "b")     < 0
	/// Strings.CS.compare("b", "a")     > 0
	/// Strings.CS.compare("a", "B")     > 0
	/// Strings.CS.compare("ab", "abc")  < 0
	/// }</pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>{@code
	/// Strings.CI.compare(null, null)   = 0
	/// Strings.CI.compare(null , "a")   < 0
	/// Strings.CI.compare("a", null)    > 0
	/// Strings.CI.compare("abc", "abc") = 0
	/// Strings.CI.compare("abc", "ABC") = 0
	/// Strings.CI.compare("a", "b")     < 0
	/// Strings.CI.compare("b", "a")     > 0
	/// Strings.CI.compare("a", "B")     < 0
	/// Strings.CI.compare("A", "b")     < 0
	/// Strings.CI.compare("ab", "ABC")  < 0
	/// }</pre>
	/// @see String#compareTo(String)
	/// @param str1 the String to compare from
	/// @param str2 the String to compare to
	/// @return &lt; 0, 0, &gt; 0, if {@code str1} is respectively less, equal or greater than {@code str2}
	pub fn compare(&self, str1: &java::lang::String, str2: &java::lang::String) -> i32 {}

	/// Tests if CharSequence contains a search CharSequence, handling {@code null}. This method uses {@link String#indexOf(String)} if possible.
	/// <p>
	/// A {@code null} CharSequence will return {@code false}.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.contains(null, *)     = false
	/// Strings.CS.contains(*, null)     = false
	/// Strings.CS.contains("", "")      = true
	/// Strings.CS.contains("abc", "")   = true
	/// Strings.CS.contains("abc", "a")  = true
	/// Strings.CS.contains("abc", "z")  = false
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.contains(null, *)    = false
	/// Strings.CI.contains(*, null)    = false
	/// Strings.CI.contains("", "")     = true
	/// Strings.CI.contains("abc", "")  = true
	/// Strings.CI.contains("abc", "a") = true
	/// Strings.CI.contains("abc", "z") = false
	/// Strings.CI.contains("abc", "A") = true
	/// Strings.CI.contains("abc", "Z") = false
	/// </pre>
	/// @param seq       the CharSequence to check, may be null
	/// @param searchSeq the CharSequence to find, may be null
	/// @return true if the CharSequence contains the search CharSequence, false if not or {@code null} string input
	pub fn contains(&self, seq: &java::lang::CharSequence, search_seq: &java::lang::CharSequence) -> bool {}

	/// Tests if the CharSequence contains any of the CharSequences in the given array.
	/// <p>
	/// A {@code null} {@code cs} CharSequence will return {@code false}. A {@code null} or zero length search array will return {@code false}.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.containsAny(null, *)            = false
	/// Strings.CS.containsAny("", *)              = false
	/// Strings.CS.containsAny(*, null)            = false
	/// Strings.CS.containsAny(*, [])              = false
	/// Strings.CS.containsAny("abcd", "ab", null) = true
	/// Strings.CS.containsAny("abcd", "ab", "cd") = true
	/// Strings.CS.containsAny("abc", "d", "abc")  = true
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.containsAny(null, *)            = false
	/// Strings.CI.containsAny("", *)              = false
	/// Strings.CI.containsAny(*, null)            = false
	/// Strings.CI.containsAny(*, [])              = false
	/// Strings.CI.containsAny("abcd", "ab", null) = true
	/// Strings.CI.containsAny("abcd", "ab", "cd") = true
	/// Strings.CI.containsAny("abc", "d", "abc")  = true
	/// Strings.CI.containsAny("abc", "D", "ABC")  = true
	/// Strings.CI.containsAny("ABC", "d", "abc")  = true
	/// </pre>
	/// @param cs                  The CharSequence to check, may be null
	/// @param searchCharSequences The array of CharSequences to search for, may be null. Individual CharSequences may be null as well.
	/// @return {@code true} if any of the search CharSequences are found, {@code false} otherwise
	pub fn contains_any(&self, cs: &java::lang::CharSequence, search_char_sequences: &[java::lang::CharSequence]) -> bool {
		return crate::org::apache::commons::lang3::strings::Strings::contains_any(self::contains, cs, search_char_sequences);
	}

	/// Tests if a CharSequence ends with a specified suffix.
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.endsWith(null, null)      = true
	/// Strings.CS.endsWith(null, "def")     = false
	/// Strings.CS.endsWith("abcdef", null)  = false
	/// Strings.CS.endsWith("abcdef", "def") = true
	/// Strings.CS.endsWith("ABCDEF", "def") = false
	/// Strings.CS.endsWith("ABCDEF", "cde") = false
	/// Strings.CS.endsWith("ABCDEF", "")    = true
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.endsWith(null, null)      = true
	/// Strings.CI.endsWith(null, "def")     = false
	/// Strings.CI.endsWith("abcdef", null)  = false
	/// Strings.CI.endsWith("abcdef", "def") = true
	/// Strings.CI.endsWith("ABCDEF", "def") = true
	/// Strings.CI.endsWith("ABCDEF", "cde") = false
	/// </pre>
	/// @param str    the CharSequence to check, may be null.
	/// @param suffix the suffix to find, may be null.
	/// @return {@code true} if the CharSequence starts with the prefix or both {@code null}.
	/// @see String#endsWith(String)
	pub fn ends_with(&self, str: &java::lang::CharSequence, suffix: &java::lang::CharSequence) -> bool {
		if str == null || suffix == null {
			return str == suffix;
		}
		/* final */ let suf_len: i32 = suffix.length();
		if suf_len > str.length() {
			return false;
		}
		return CharSequenceUtils::region_matches(str, self.ignore_case, str.length() - suf_len, suffix, 0, suf_len);
	}

	/// Tests if a CharSequence ends with any of the provided suffixes.
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.endsWithAny(null, null)                  = false
	/// Strings.CS.endsWithAny(null, new String[] {"abc"})  = false
	/// Strings.CS.endsWithAny("abcxyz", null)              = false
	/// Strings.CS.endsWithAny("abcxyz", new String[] {""}) = true
	/// Strings.CS.endsWithAny("abcxyz", new String[] {"xyz"}) = true
	/// Strings.CS.endsWithAny("abcxyz", new String[] {null, "xyz", "abc"}) = true
	/// Strings.CS.endsWithAny("abcXYZ", "def", "XYZ")      = true
	/// Strings.CS.endsWithAny("abcXYZ", "def", "xyz")      = false
	/// </pre>
	/// @param sequence      the CharSequence to check, may be null
	/// @param searchStrings the CharSequence suffixes to find, may be empty or contain {@code null}
	/// @see Strings#endsWith(CharSequence, CharSequence)
	/// @return {@code true} if the input {@code sequence} is {@code null} AND no {@code searchStrings} are provided, or the input {@code sequence} ends in any
	/// of the provided {@code searchStrings}.
	pub fn ends_with_any(&self, sequence: &java::lang::CharSequence, search_strings: &[java::lang::CharSequence]) -> bool {
		if StringUtils::is_empty(sequence) || ArrayUtils::is_empty(search_strings) {
			return false;
		}
		for /* final */ search_string in search_strings {
			if self.ends_with(sequence, search_string) {
				return true;
			}
		}
		return false;
	}

	/// Compares two CharSequences, returning {@code true} if they represent equal sequences of characters.
	/// <p>
	/// {@code null}s are handled without exceptions. Two {@code null} references are considered to be equal.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.equals(null, null)   = true
	/// Strings.CS.equals(null, "abc")  = false
	/// Strings.CS.equals("abc", null)  = false
	/// Strings.CS.equals("abc", "abc") = true
	/// Strings.CS.equals("abc", "ABC") = false
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.equals(null, null)   = true
	/// Strings.CI.equals(null, "abc")  = false
	/// Strings.CI.equals("abc", null)  = false
	/// Strings.CI.equals("abc", "abc") = true
	/// Strings.CI.equals("abc", "ABC") = true
	/// </pre>
	/// @param cs1 the first CharSequence, may be {@code null}
	/// @param cs2 the second CharSequence, may be {@code null}
	/// @return {@code true} if the CharSequences are equal (case-sensitive), or both {@code null}
	/// @see Object#equals(Object)
	/// @see String#compareTo(String)
	/// @see String#equalsIgnoreCase(String)
	pub fn equals(&self, cs1: &java::lang::CharSequence, cs2: &java::lang::CharSequence) -> bool {}

	/// Compares two CharSequences, returning {@code true} if they represent equal sequences of characters.
	/// <p>
	/// {@code null}s are handled without exceptions. Two {@code null} references are considered to be equal.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.equals(null, null)   = true
	/// Strings.CS.equals(null, "abc")  = false
	/// Strings.CS.equals("abc", null)  = false
	/// Strings.CS.equals("abc", "abc") = true
	/// Strings.CS.equals("abc", "ABC") = false
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.equals(null, null)   = true
	/// Strings.CI.equals(null, "abc")  = false
	/// Strings.CI.equals("abc", null)  = false
	/// Strings.CI.equals("abc", "abc") = true
	/// Strings.CI.equals("abc", "ABC") = true
	/// </pre>
	/// @param str1 the first CharSequence, may be {@code null}
	/// @param str2 the second CharSequence, may be {@code null}
	/// @return {@code true} if the CharSequences are equal (case-sensitive), or both {@code null}
	/// @see Object#equals(Object)
	/// @see String#compareTo(String)
	/// @see String#equalsIgnoreCase(String)
	pub fn equals(&self, str1: &java::lang::String, str2: &java::lang::String) -> bool {}

	/// Compares given {@code string} to a CharSequences vararg of {@code searchStrings}, returning {@code true} if the {@code string} is equal to any of the
	/// {@code searchStrings}.
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.equalsAny(null, (CharSequence[]) null) = false
	/// Strings.CS.equalsAny(null, null, null)    = true
	/// Strings.CS.equalsAny(null, "abc", "def")  = false
	/// Strings.CS.equalsAny("abc", null, "def")  = false
	/// Strings.CS.equalsAny("abc", "abc", "def") = true
	/// Strings.CS.equalsAny("abc", "ABC", "DEF") = false
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.equalsAny(null, (CharSequence[]) null) = false
	/// Strings.CI.equalsAny(null, null, null)    = true
	/// Strings.CI.equalsAny(null, "abc", "def")  = false
	/// Strings.CI.equalsAny("abc", null, "def")  = false
	/// Strings.CI.equalsAny("abc", "abc", "def") = true
	/// Strings.CI.equalsAny("abc", "ABC", "DEF") = true
	/// </pre>
	/// @param string        to compare, may be {@code null}.
	/// @param searchStrings a vararg of strings, may be {@code null}.
	/// @return {@code true} if the string is equal (case-sensitive) to any other element of {@code searchStrings}; {@code false} if {@code searchStrings} is
	/// null or contains no matches.
	pub fn equals_any(&self, string: &java::lang::CharSequence, search_strings: &[java::lang::CharSequence]) -> bool {
		if ArrayUtils::is_not_empty(search_strings) {
			for /* final */ next in search_strings {
				if self.equals(string, next) {
					return true;
				}
			}
		}
		return false;
	}

	/// Finds the first index within a CharSequence, handling {@code null}. This method uses {@link String#indexOf(String, int)} if possible.
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.indexOf(null, *)          = -1
	/// Strings.CS.indexOf(*, null)          = -1
	/// Strings.CS.indexOf("", "")           = 0
	/// Strings.CS.indexOf("", *)            = -1 (except when * = "")
	/// Strings.CS.indexOf("aabaabaa", "a")  = 0
	/// Strings.CS.indexOf("aabaabaa", "b")  = 2
	/// Strings.CS.indexOf("aabaabaa", "ab") = 1
	/// Strings.CS.indexOf("aabaabaa", "")   = 0
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.indexOf(null, *)          = -1
	/// Strings.CI.indexOf(*, null)          = -1
	/// Strings.CI.indexOf("", "")           = 0
	/// Strings.CI.indexOf(" ", " ")         = 0
	/// Strings.CI.indexOf("aabaabaa", "a")  = 0
	/// Strings.CI.indexOf("aabaabaa", "b")  = 2
	/// Strings.CI.indexOf("aabaabaa", "ab") = 1
	/// </pre>
	/// @param seq       the CharSequence to check, may be null
	/// @param searchSeq the CharSequence to find, may be null
	/// @return the first index of the search CharSequence, -1 if no match or {@code null} string input
	pub fn index_of(&self, seq: &java::lang::CharSequence, search_seq: &java::lang::CharSequence) -> i32 {
		return self.index_of(seq, search_seq, 0);
	}

	/// Finds the first index within a CharSequence, handling {@code null}. This method uses {@link String#indexOf(String, int)} if possible.
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}. A negative start position is treated as zero. An empty ("") search CharSequence always matches. A
	/// start position greater than the string length only matches an empty search CharSequence.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.indexOf(null, *, *)          = -1
	/// Strings.CS.indexOf(*, null, *)          = -1
	/// Strings.CS.indexOf("", "", 0)           = 0
	/// Strings.CS.indexOf("", *, 0)            = -1 (except when * = "")
	/// Strings.CS.indexOf("aabaabaa", "a", 0)  = 0
	/// Strings.CS.indexOf("aabaabaa", "b", 0)  = 2
	/// Strings.CS.indexOf("aabaabaa", "ab", 0) = 1
	/// Strings.CS.indexOf("aabaabaa", "b", 3)  = 5
	/// Strings.CS.indexOf("aabaabaa", "b", 9)  = -1
	/// Strings.CS.indexOf("aabaabaa", "b", -1) = 2
	/// Strings.CS.indexOf("aabaabaa", "", 2)   = 2
	/// Strings.CS.indexOf("abc", "", 9)        = 3
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.indexOf(null, *, *)          = -1
	/// Strings.CI.indexOf(*, null, *)          = -1
	/// Strings.CI.indexOf("", "", 0)           = 0
	/// Strings.CI.indexOf("aabaabaa", "A", 0)  = 0
	/// Strings.CI.indexOf("aabaabaa", "B", 0)  = 2
	/// Strings.CI.indexOf("aabaabaa", "AB", 0) = 1
	/// Strings.CI.indexOf("aabaabaa", "B", 3)  = 5
	/// Strings.CI.indexOf("aabaabaa", "B", 9)  = -1
	/// Strings.CI.indexOf("aabaabaa", "B", -1) = 2
	/// Strings.CI.indexOf("aabaabaa", "", 2)   = 2
	/// Strings.CI.indexOf("abc", "", 9)        = -1
	/// </pre>
	/// @param seq       the CharSequence to check, may be null
	/// @param searchSeq the CharSequence to find, may be null
	/// @param startPos  the start position, negative treated as zero
	/// @return the first index of the search CharSequence (always &ge; startPos), -1 if no match or {@code null} string input
	pub fn index_of(&self, seq: &java::lang::CharSequence, search_seq: &java::lang::CharSequence, start_pos: i32) -> i32 {}

	/// Tests whether to ignore case.
	/// @return whether to ignore case.
	pub fn is_case_sensitive(&self) -> bool {
		return !self.ignore_case;
	}

	/// Tests whether null is less when comparing.
	/// @return whether null is less when comparing.
	fn is_null_is_less(&self) -> bool {
		return self.null_is_less;
	}

	/// Finds the last index within a CharSequence, handling {@code null}. This method uses {@link String#lastIndexOf(String)} if possible.
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.lastIndexOf(null, *)          = -1
	/// Strings.CS.lastIndexOf(*, null)          = -1
	/// Strings.CS.lastIndexOf("", "")           = 0
	/// Strings.CS.lastIndexOf("aabaabaa", "a")  = 7
	/// Strings.CS.lastIndexOf("aabaabaa", "b")  = 5
	/// Strings.CS.lastIndexOf("aabaabaa", "ab") = 4
	/// Strings.CS.lastIndexOf("aabaabaa", "")   = 8
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.lastIndexOf(null, *)          = -1
	/// Strings.CI.lastIndexOf(*, null)          = -1
	/// Strings.CI.lastIndexOf("aabaabaa", "A")  = 7
	/// Strings.CI.lastIndexOf("aabaabaa", "B")  = 5
	/// Strings.CI.lastIndexOf("aabaabaa", "AB") = 4
	/// </pre>
	/// @param str       the CharSequence to check, may be null
	/// @param searchStr the CharSequence to find, may be null
	/// @return the last index of the search String, -1 if no match or {@code null} string input
	pub fn last_index_of(&self, str: &java::lang::CharSequence, search_str: &java::lang::CharSequence) -> i32 {
		if str == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		return self.last_index_of(str, search_str, &str.length());
	}

	/// Finds the last index within a CharSequence, handling {@code null}. This method uses {@link String#lastIndexOf(String, int)} if possible.
	/// <p>
	/// A {@code null} CharSequence will return {@code -1}. A negative start position returns {@code -1}. An empty ("") search CharSequence always matches unless
	/// the start position is negative. A start position greater than the string length searches the whole string. The search starts at the startPos and works
	/// backwards; matches starting after the start position are ignored.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.lastIndexOf(null, *, *)          = -1
	/// Strings.CS.lastIndexOf(*, null, *)          = -1
	/// Strings.CS.lastIndexOf("aabaabaa", "a", 8)  = 7
	/// Strings.CS.lastIndexOf("aabaabaa", "b", 8)  = 5
	/// Strings.CS.lastIndexOf("aabaabaa", "ab", 8) = 4
	/// Strings.CS.lastIndexOf("aabaabaa", "b", 9)  = 5
	/// Strings.CS.lastIndexOf("aabaabaa", "b", -1) = -1
	/// Strings.CS.lastIndexOf("aabaabaa", "a", 0)  = 0
	/// Strings.CS.lastIndexOf("aabaabaa", "b", 0)  = -1
	/// Strings.CS.lastIndexOf("aabaabaa", "b", 1)  = -1
	/// Strings.CS.lastIndexOf("aabaabaa", "b", 2)  = 2
	/// Strings.CS.lastIndexOf("aabaabaa", "ba", 2)  = 2
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.lastIndexOf(null, *, *)          = -1
	/// Strings.CI.lastIndexOf(*, null, *)          = -1
	/// Strings.CI.lastIndexOf("aabaabaa", "A", 8)  = 7
	/// Strings.CI.lastIndexOf("aabaabaa", "B", 8)  = 5
	/// Strings.CI.lastIndexOf("aabaabaa", "AB", 8) = 4
	/// Strings.CI.lastIndexOf("aabaabaa", "B", 9)  = 5
	/// Strings.CI.lastIndexOf("aabaabaa", "B", -1) = -1
	/// Strings.CI.lastIndexOf("aabaabaa", "A", 0)  = 0
	/// Strings.CI.lastIndexOf("aabaabaa", "B", 0)  = -1
	/// </pre>
	/// @param seq       the CharSequence to check, may be null
	/// @param searchSeq the CharSequence to find, may be null
	/// @param startPos  the start position, negative treated as zero
	/// @return the last index of the search CharSequence (always &le; startPos), -1 if no match or {@code null} string input
	pub fn last_index_of(&self, seq: &java::lang::CharSequence, search_seq: &java::lang::CharSequence, start_pos: i32) -> i32 {}

	/// Prepends the prefix to the start of the string if the string does not already start with any of the prefixes.
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.prependIfMissing(null, null) = null
	/// Strings.CS.prependIfMissing("abc", null) = "abc"
	/// Strings.CS.prependIfMissing("", "xyz") = "xyz"
	/// Strings.CS.prependIfMissing("abc", "xyz") = "xyzabc"
	/// Strings.CS.prependIfMissing("xyzabc", "xyz") = "xyzabc"
	/// Strings.CS.prependIfMissing("XYZabc", "xyz") = "xyzXYZabc"
	/// </pre>
	/// <p>
	/// With additional prefixes,
	/// </p>
	/// <pre>
	/// Strings.CS.prependIfMissing(null, null, null) = null
	/// Strings.CS.prependIfMissing("abc", null, null) = "abc"
	/// Strings.CS.prependIfMissing("", "xyz", null) = "xyz"
	/// Strings.CS.prependIfMissing("abc", "xyz", new CharSequence[]{null}) = "xyzabc"
	/// Strings.CS.prependIfMissing("abc", "xyz", "") = "abc"
	/// Strings.CS.prependIfMissing("abc", "xyz", "mno") = "xyzabc"
	/// Strings.CS.prependIfMissing("xyzabc", "xyz", "mno") = "xyzabc"
	/// Strings.CS.prependIfMissing("mnoabc", "xyz", "mno") = "mnoabc"
	/// Strings.CS.prependIfMissing("XYZabc", "xyz", "mno") = "xyzXYZabc"
	/// Strings.CS.prependIfMissing("MNOabc", "xyz", "mno") = "xyzMNOabc"
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.prependIfMissing(null, null) = null
	/// Strings.CI.prependIfMissing("abc", null) = "abc"
	/// Strings.CI.prependIfMissing("", "xyz") = "xyz"
	/// Strings.CI.prependIfMissing("abc", "xyz") = "xyzabc"
	/// Strings.CI.prependIfMissing("xyzabc", "xyz") = "xyzabc"
	/// Strings.CI.prependIfMissing("XYZabc", "xyz") = "XYZabc"
	/// </pre>
	/// <p>
	/// With additional prefixes,
	/// </p>
	/// <pre>
	/// Strings.CI.prependIfMissing(null, null, null) = null
	/// Strings.CI.prependIfMissing("abc", null, null) = "abc"
	/// Strings.CI.prependIfMissing("", "xyz", null) = "xyz"
	/// Strings.CI.prependIfMissing("abc", "xyz", new CharSequence[]{null}) = "xyzabc"
	/// Strings.CI.prependIfMissing("abc", "xyz", "") = "abc"
	/// Strings.CI.prependIfMissing("abc", "xyz", "mno") = "xyzabc"
	/// Strings.CI.prependIfMissing("xyzabc", "xyz", "mno") = "xyzabc"
	/// Strings.CI.prependIfMissing("mnoabc", "xyz", "mno") = "mnoabc"
	/// Strings.CI.prependIfMissing("XYZabc", "xyz", "mno") = "XYZabc"
	/// Strings.CI.prependIfMissing("MNOabc", "xyz", "mno") = "MNOabc"
	/// </pre>
	/// @param str      The string.
	/// @param prefix   The prefix to prepend to the start of the string.
	/// @param prefixes Additional prefixes that are valid.
	/// @return A new String if prefix was prepended, the same string otherwise.
	pub fn prepend_if_missing(&self, str: &java::lang::String, prefix: &java::lang::CharSequence, prefixes: &[java::lang::CharSequence]) -> java::lang::String {
		if str == null || StringUtils::is_empty(prefix) || self.starts_with(str, prefix) {
			return str;
		}
		if ArrayUtils::is_not_empty(prefixes) {
			for /* final */ p in prefixes {
				if self.starts_with(str, p) {
					return str;
				}
			}
		}
		return prefix + str;
	}

	/// Removes all occurrences of a substring from within the source string.
	/// <p>
	/// A {@code null} source string will return {@code null}. An empty ("") source string will return the empty string. A {@code null} remove string will return
	/// the source string. An empty ("") remove string will return the source string.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.remove(null, *)        = null
	/// Strings.CS.remove("", *)          = ""
	/// Strings.CS.remove(*, null)        = *
	/// Strings.CS.remove(*, "")          = *
	/// Strings.CS.remove("queued", "ue") = "qd"
	/// Strings.CS.remove("queued", "zz") = "queued"
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.remove(null, *)        = null
	/// Strings.CI.remove("", *)          = ""
	/// Strings.CI.remove(*, null)        = *
	/// Strings.CI.remove(*, "")          = *
	/// Strings.CI.remove("queued", "ue") = "qd"
	/// Strings.CI.remove("queued", "zz") = "queued"
	/// Strings.CI.remove("quEUed", "UE") = "qd"
	/// Strings.CI.remove("queued", "zZ") = "queued"
	/// </pre>
	/// @param str    the source String to search, may be null
	/// @param remove the String to search for and remove, may be null
	/// @return the substring with the string removed if found, {@code null} if null String input
	pub fn remove(&self, str: &java::lang::String, remove: &java::lang::String) -> java::lang::String {
		return self.replace(str, remove, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, -1);
	}

	/// Case-insensitive removal of a substring if it is at the end of a source string, otherwise returns the source string.
	/// <p>
	/// A {@code null} source string will return {@code null}. An empty ("") source string will return the empty string. A {@code null} search string will return
	/// the source string.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.removeEnd(null, *)      = null
	/// Strings.CS.removeEnd("", *)        = ""
	/// Strings.CS.removeEnd(*, null)      = *
	/// Strings.CS.removeEnd("www.domain.com", ".com.")  = "www.domain.com"
	/// Strings.CS.removeEnd("www.domain.com", ".com")   = "www.domain"
	/// Strings.CS.removeEnd("www.domain.com", "domain") = "www.domain.com"
	/// Strings.CS.removeEnd("abc", "")    = "abc"
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.removeEnd(null, *)      = null
	/// Strings.CI.removeEnd("", *)        = ""
	/// Strings.CI.removeEnd(*, null)      = *
	/// Strings.CI.removeEnd("www.domain.com", ".com.")  = "www.domain.com"
	/// Strings.CI.removeEnd("www.domain.com", ".com")   = "www.domain"
	/// Strings.CI.removeEnd("www.domain.com", "domain") = "www.domain.com"
	/// Strings.CI.removeEnd("abc", "")    = "abc"
	/// Strings.CI.removeEnd("www.domain.com", ".COM") = "www.domain")
	/// Strings.CI.removeEnd("www.domain.COM", ".com") = "www.domain")
	/// </pre>
	/// @param str    the source String to search, may be null
	/// @param remove the String to search for (case-insensitive) and remove, may be null
	/// @return the substring with the string removed if found, {@code null} if null String input
	pub fn remove_end(&self, str: &java::lang::String, remove: &java::lang::CharSequence) -> java::lang::String {
		if StringUtils::is_empty(str) || StringUtils::is_empty(remove) {
			return str;
		}
		if self.ends_with(str, remove) {
			return str.substring(0, str.length() - remove.length());
		}
		return str;
	}

	/// Case-insensitive removal of a substring if it is at the beginning of a source string, otherwise returns the source string.
	/// <p>
	/// A {@code null} source string will return {@code null}. An empty ("") source string will return the empty string. A {@code null} search string will return
	/// the source string.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.removeStart(null, *)      = null
	/// Strings.CS.removeStart("", *)        = ""
	/// Strings.CS.removeStart(*, null)      = *
	/// Strings.CS.removeStart("www.domain.com", "www.")   = "domain.com"
	/// Strings.CS.removeStart("domain.com", "www.")       = "domain.com"
	/// Strings.CS.removeStart("www.domain.com", "domain") = "www.domain.com"
	/// Strings.CS.removeStart("abc", "")    = "abc"
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.removeStart(null, *)      = null
	/// Strings.CI.removeStart("", *)        = ""
	/// Strings.CI.removeStart(*, null)      = *
	/// Strings.CI.removeStart("www.domain.com", "www.")   = "domain.com"
	/// Strings.CI.removeStart("www.domain.com", "WWW.")   = "domain.com"
	/// Strings.CI.removeStart("domain.com", "www.")       = "domain.com"
	/// Strings.CI.removeStart("www.domain.com", "domain") = "www.domain.com"
	/// Strings.CI.removeStart("abc", "")    = "abc"
	/// </pre>
	/// @param str    the source String to search, may be null
	/// @param remove the String to search for (case-insensitive) and remove, may be null
	/// @return the substring with the string removed if found, {@code null} if null String input
	pub fn remove_start(&self, str: &java::lang::String, remove: &java::lang::CharSequence) -> java::lang::String {
		if str != null && self.starts_with(str, remove) {
			return str.substring(&StringUtils::length(remove));
		}
		return str;
	}

	/// Case insensitively replaces all occurrences of a String within another String.
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.replace(null, *, *)        = null
	/// Strings.CS.replace("", *, *)          = ""
	/// Strings.CS.replace("any", null, *)    = "any"
	/// Strings.CS.replace("any", *, null)    = "any"
	/// Strings.CS.replace("any", "", *)      = "any"
	/// Strings.CS.replace("aba", "a", null)  = "aba"
	/// Strings.CS.replace("aba", "a", "")    = "b"
	/// Strings.CS.replace("aba", "a", "z")   = "zbz"
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.replace(null, *, *)        = null
	/// Strings.CI.replace("", *, *)          = ""
	/// Strings.CI.replace("any", null, *)    = "any"
	/// Strings.CI.replace("any", *, null)    = "any"
	/// Strings.CI.replace("any", "", *)      = "any"
	/// Strings.CI.replace("aba", "a", null)  = "aba"
	/// Strings.CI.replace("abA", "A", "")    = "b"
	/// Strings.CI.replace("aba", "A", "z")   = "zbz"
	/// </pre>
	/// @see #replace(String text, String searchString, String replacement, int max)
	/// @param text         text to search and replace in, may be null
	/// @param searchString the String to search for (case-insensitive), may be null
	/// @param replacement  the String to replace it with, may be null
	/// @return the text with any replacements processed, {@code null} if null String input
	pub fn replace(&self, text: &java::lang::String, search_string: &java::lang::String, replacement: &java::lang::String) -> java::lang::String {
		return self.replace(text, search_string, replacement, -1);
	}

	/// Replaces a String with another String inside a larger String, for the first {@code max} values of the search String.
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.replace(null, *, *, *)         = null
	/// Strings.CS.replace("", *, *, *)           = ""
	/// Strings.CS.replace("any", null, *, *)     = "any"
	/// Strings.CS.replace("any", *, null, *)     = "any"
	/// Strings.CS.replace("any", "", *, *)       = "any"
	/// Strings.CS.replace("any", *, *, 0)        = "any"
	/// Strings.CS.replace("abaa", "a", null, -1) = "abaa"
	/// Strings.CS.replace("abaa", "a", "", -1)   = "b"
	/// Strings.CS.replace("abaa", "a", "z", 0)   = "abaa"
	/// Strings.CS.replace("abaa", "a", "z", 1)   = "zbaa"
	/// Strings.CS.replace("abaa", "a", "z", 2)   = "zbza"
	/// Strings.CS.replace("abaa", "a", "z", -1)  = "zbzz"
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.replace(null, *, *, *)         = null
	/// Strings.CI.replace("", *, *, *)           = ""
	/// Strings.CI.replace("any", null, *, *)     = "any"
	/// Strings.CI.replace("any", *, null, *)     = "any"
	/// Strings.CI.replace("any", "", *, *)       = "any"
	/// Strings.CI.replace("any", *, *, 0)        = "any"
	/// Strings.CI.replace("abaa", "a", null, -1) = "abaa"
	/// Strings.CI.replace("abaa", "a", "", -1)   = "b"
	/// Strings.CI.replace("abaa", "a", "z", 0)   = "abaa"
	/// Strings.CI.replace("abaa", "A", "z", 1)   = "zbaa"
	/// Strings.CI.replace("abAa", "a", "z", 2)   = "zbza"
	/// Strings.CI.replace("abAa", "a", "z", -1)  = "zbzz"
	/// </pre>
	/// @param text         text to search and replace in, may be null
	/// @param searchString the String to search for (case-insensitive), may be null
	/// @param replacement  the String to replace it with, may be null
	/// @param max          maximum number of values to replace, or {@code -1} if no maximum
	/// @return the text with any replacements processed, {@code null} if null String input
	pub fn replace(&self, text: &java::lang::String, search_string: &mut java::lang::String, replacement: &java::lang::String, mut max: i32) -> java::lang::String {
		if StringUtils::is_empty(text) || StringUtils::is_empty(search_string) || replacement == null || max == 0 {
			return text;
		}
		if self.ignore_case {
			search_string = search_string.toLowerCase();
		}
		let mut start: i32 = 0;
		let mut end: i32 = self.index_of(text, search_string, start);
		if end == crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
			return text;
		}
		/* final */ let repl_length: i32 = search_string.length();
		let mut increase: i32 = Math::max(replacement.length() - repl_length, 0);
		increase *= if max < 0 { 16 } else { Math::min(max, 64) };
		/* final */ let buf: StringBuilder = StringBuilder::new(text.length() + increase);
		while end != crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND {
			buf.append(text, start, end).append(replacement);
			start = end + repl_length;
			if { max -= 1; max } == 0 {
				break;
			}
			end = self.index_of(text, search_string, start);
		}
		buf.append(text, start, &text.length());
		return buf.toString();
	}

	/// Replaces a String with another String inside a larger String, once.
	/// <p>
	/// A {@code null} reference passed to this method is a no-op.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.replaceOnce(null, *, *)        = null
	/// Strings.CS.replaceOnce("", *, *)          = ""
	/// Strings.CS.replaceOnce("any", null, *)    = "any"
	/// Strings.CS.replaceOnce("any", *, null)    = "any"
	/// Strings.CS.replaceOnce("any", "", *)      = "any"
	/// Strings.CS.replaceOnce("aba", "a", null)  = "aba"
	/// Strings.CS.replaceOnce("aba", "a", "")    = "ba"
	/// Strings.CS.replaceOnce("aba", "a", "z")   = "zba"
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.replaceOnce(null, *, *)        = null
	/// Strings.CI.replaceOnce("", *, *)          = ""
	/// Strings.CI.replaceOnce("any", null, *)    = "any"
	/// Strings.CI.replaceOnce("any", *, null)    = "any"
	/// Strings.CI.replaceOnce("any", "", *)      = "any"
	/// Strings.CI.replaceOnce("aba", "a", null)  = "aba"
	/// Strings.CI.replaceOnce("aba", "a", "")    = "ba"
	/// Strings.CI.replaceOnce("aba", "a", "z")   = "zba"
	/// Strings.CI.replaceOnce("FoOFoofoo", "foo", "") = "Foofoo"
	/// </pre>
	/// @see #replace(String text, String searchString, String replacement, int max)
	/// @param text         text to search and replace in, may be null
	/// @param searchString the String to search for, may be null
	/// @param replacement  the String to replace with, may be null
	/// @return the text with any replacements processed, {@code null} if null String input
	pub fn replace_once(&self, text: &java::lang::String, search_string: &java::lang::String, replacement: &java::lang::String) -> java::lang::String {
		return self.replace(text, search_string, replacement, 1);
	}

	/// Tests if a CharSequence starts with a specified prefix.
	/// <p>
	/// {@code null}s are handled without exceptions. Two {@code null} references are considered to be equal.
	/// </p>
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.startsWith(null, null)      = true
	/// Strings.CS.startsWith(null, "abc")     = false
	/// Strings.CS.startsWith("abcdef", null)  = false
	/// Strings.CS.startsWith("abcdef", "abc") = true
	/// Strings.CS.startsWith("ABCDEF", "abc") = false
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.startsWith(null, null)      = true
	/// Strings.CI.startsWith(null, "abc")     = false
	/// Strings.CI.startsWith("abcdef", null)  = false
	/// Strings.CI.startsWith("abcdef", "abc") = true
	/// Strings.CI.startsWith("ABCDEF", "abc") = true
	/// </pre>
	/// @see String#startsWith(String)
	/// @param str    the CharSequence to check, may be null
	/// @param prefix the prefix to find, may be null
	/// @return {@code true} if the CharSequence starts with the prefix, case-sensitive, or both {@code null}
	pub fn starts_with(&self, str: &java::lang::CharSequence, prefix: &java::lang::CharSequence) -> bool {
		if str == null || prefix == null {
			return str == prefix;
		}
		/* final */ let pre_len: i32 = prefix.length();
		if pre_len > str.length() {
			return false;
		}
		return CharSequenceUtils::region_matches(str, self.ignore_case, 0, prefix, 0, pre_len);
	}

	/// Tests if a CharSequence starts with any of the provided prefixes.
	/// <p>
	/// Case-sensitive examples
	/// </p>
	/// <pre>
	/// Strings.CS.startsWithAny(null, null)      = false
	/// Strings.CS.startsWithAny(null, new String[] {"abc"})  = false
	/// Strings.CS.startsWithAny("abcxyz", null)     = false
	/// Strings.CS.startsWithAny("abcxyz", new String[] {""}) = true
	/// Strings.CS.startsWithAny("abcxyz", new String[] {"abc"}) = true
	/// Strings.CS.startsWithAny("abcxyz", new String[] {null, "xyz", "abc"}) = true
	/// Strings.CS.startsWithAny("abcxyz", null, "xyz", "ABCX") = false
	/// Strings.CS.startsWithAny("ABCXYZ", null, "xyz", "abc") = false
	/// </pre>
	/// <p>
	/// Case-insensitive examples
	/// </p>
	/// <pre>
	/// Strings.CI.startsWithAny(null, null)      = false
	/// Strings.CI.startsWithAny(null, new String[] {"aBc"})  = false
	/// Strings.CI.startsWithAny("AbCxYz", null)     = false
	/// Strings.CI.startsWithAny("AbCxYz", new String[] {""}) = true
	/// Strings.CI.startsWithAny("AbCxYz", new String[] {"aBc"}) = true
	/// Strings.CI.startsWithAny("AbCxYz", new String[] {null, "XyZ", "aBc"}) = true
	/// Strings.CI.startsWithAny("abcxyz", null, "xyz", "ABCX") = true
	/// Strings.CI.startsWithAny("ABCXYZ", null, "xyz", "abc") = true
	/// </pre>
	/// @param sequence      the CharSequence to check, may be null
	/// @param searchStrings the CharSequence prefixes, may be empty or contain {@code null}
	/// @see Strings#startsWith(CharSequence, CharSequence)
	/// @return {@code true} if the input {@code sequence} is {@code null} AND no {@code searchStrings} are provided, or the input {@code sequence} begins with
	/// any of the provided {@code searchStrings}.
	pub fn starts_with_any(&self, sequence: &java::lang::CharSequence, search_strings: &[java::lang::CharSequence]) -> bool {
		if StringUtils::is_empty(sequence) || ArrayUtils::is_empty(search_strings) {
			return false;
		}
		for /* final */ search_string in search_strings {
			if self.starts_with(sequence, search_string) {
				return true;
			}
		}
		return false;
	}
}

pub static CI: crate::org::apache::commons::lang3::strings::Strings = CiStrings::new(true);

pub static CS: crate::org::apache::commons::lang3::strings::Strings = CsStrings::new(true);

/// Builds {@link Strings} instances.
pub struct Builder {
	base: crate::org::apache::commons::lang3::builder::abstract_supplier::AbstractSupplier,
	ignore_case: bool,
	null_is_less: bool,
}

impl Builder {
	fn new() -> crate::org::apache::commons::lang3::strings::Builder {
		let mut self_ = Builder {
			base: crate::org::apache::commons::lang3::builder::abstract_supplier::AbstractSupplier::new(),
			ignore_case: false,
			null_is_less: false,
		};
	// empty
		self_
	}

	/// Gets a new {@link Strings} instance.
	pub fn get(&self) -> crate::org::apache::commons::lang3::strings::Strings {
		return if self.ignore_case { CiStrings::new(self.null_is_less) } else { CsStrings::new(self.null_is_less) };
	}

	/// Sets the ignoreCase property for new Strings instances.
	/// @param ignoreCase the ignoreCase property for new Strings instances.
	/// @return {@code this} instance.
	pub fn set_ignore_case(&mut self, ignore_case: bool) -> crate::org::apache::commons::lang3::strings::Builder {
		self.ignoreCase = ignore_case;
		return self.as_this();
	}

	/// Sets the nullIsLess property for new Strings instances.
	/// @param nullIsLess the nullIsLess property for new Strings instances.
	/// @return {@code this} instance.
	pub fn set_null_is_less(&mut self, null_is_less: bool) -> crate::org::apache::commons::lang3::strings::Builder {
		self.nullIsLess = null_is_less;
		return self.as_this();
	}
}

impl crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for Builder {}

/// Case-insensitive extension.
struct CiStrings {
	base: crate::org::apache::commons::lang3::strings::Strings,
}

impl CiStrings {
	fn new(null_is_less: bool) -> crate::org::apache::commons::lang3::strings::CiStrings {
		let mut self_ = CiStrings {
			base: Strings::new(true, null_is_less),
		};
		self_
	}

	pub fn compare(&self, s1: &java::lang::String, s2: &java::lang::String) -> i32 {
		if s1 == s2 {
			// Both null or same object
			return 0;
		}
		if s1 == null {
			return if self.is_null_is_less() { -1 } else { 1 };
		}
		if s2 == null {
			return if self.is_null_is_less() { 1 } else { -1 };
		}
		return s1.compareToIgnoreCase(s2);
	}

	pub fn contains(&self, str: &java::lang::CharSequence, search_str: &java::lang::CharSequence) -> bool {
		if str == null || search_str == null {
			return false;
		}
		/* final */ let len: i32 = search_str.length();
		/* final */ let max: i32 = str.length() - len;
		{
			let mut i: i32 = 0;
			while i <= max {
				if CharSequenceUtils::region_matches(str, true, i, search_str, 0, len) {
					return true;
				}
				i += 1;
			}
		}
		return false;
	}

	pub fn equals(&self, cs1: &java::lang::CharSequence, cs2: &java::lang::CharSequence) -> bool {
		if cs1 == cs2 {
			return true;
		}
		if cs1 == null || cs2 == null {
			return false;
		}
		if cs1.length() != cs2.length() {
			return false;
		}
		return CharSequenceUtils::region_matches(cs1, true, 0, cs2, 0, &cs1.length());
	}

	pub fn equals(&self, s1: &java::lang::String, s2: &java::lang::String) -> bool {
		return if s1 == null { s2 == null } else { s1.equalsIgnoreCase(s2) };
	}

	pub fn index_of(&self, str: &java::lang::CharSequence, search_str: &java::lang::CharSequence, mut start_pos: i32) -> i32 {
		if str == null || search_str == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		if start_pos < 0 {
			start_pos = 0;
		}
		/* final */ let end_limit: i32 = str.length() - search_str.length() + 1;
		if start_pos > end_limit {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		if search_str.length() == 0 {
			return start_pos;
		}
		for i in start_pos..end_limit {
			if CharSequenceUtils::region_matches(str, true, i, search_str, 0, &search_str.length()) {
				return i;
			}
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
	}

	pub fn last_index_of(&self, str: &java::lang::CharSequence, search_str: &java::lang::CharSequence, mut start_pos: i32) -> i32 {
		if str == null || search_str == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		/* final */ let search_str_length: i32 = search_str.length();
		/* final */ let str_length: i32 = str.length();
		if start_pos > str_length - search_str_length {
			start_pos = str_length - search_str_length;
		}
		if start_pos < 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
		}
		if search_str_length == 0 {
			return start_pos;
		}
		{
			let mut i: i32 = start_pos;
			while i >= 0 {
				if CharSequenceUtils::region_matches(str, true, i, search_str, 0, search_str_length) {
					return i;
				}
				i -= 1;
			}
		}
		return crate::org::apache::commons::lang3::string_utils::StringUtils::INDEX_NOT_FOUND;
	}
}

/// Case-sentive extension.
struct CsStrings {
	base: crate::org::apache::commons::lang3::strings::Strings,
}

impl CsStrings {
	fn new(null_is_less: bool) -> crate::org::apache::commons::lang3::strings::CsStrings {
		let mut self_ = CsStrings {
			base: Strings::new(false, null_is_less),
		};
		self_
	}

	pub fn compare(&self, s1: &java::lang::String, s2: &java::lang::String) -> i32 {
		if s1 == s2 {
			// Both null or same object
			return 0;
		}
		if s1 == null {
			return if self.is_null_is_less() { -1 } else { 1 };
		}
		if s2 == null {
			return if self.is_null_is_less() { 1 } else { -1 };
		}
		return s1.compareTo(s2);
	}

	pub fn contains(&self, seq: &java::lang::CharSequence, search_seq: &java::lang::CharSequence) -> bool {
		return CharSequenceUtils::index_of(seq, search_seq, 0) >= 0;
	}

	pub fn equals(&self, cs1: &java::lang::CharSequence, cs2: &java::lang::CharSequence) -> bool {
		if cs1 == cs2 {
			return true;
		}
		if cs1 == null || cs2 == null {
			return false;
		}
		if cs1.length() != cs2.length() {
			return false;
		}
		if java::lang::instance_of::<String>(cs1) && java::lang::instance_of::<String>(cs2) {
			return cs1.equals(cs2);
		}
		// Step-wise comparison
		/* final */ let length: i32 = cs1.length();
		for i in 0..length {
			if cs1.charAt(i) != cs2.charAt(i) {
				return false;
			}
		}
		return true;
	}

	pub fn equals(&self, s1: &java::lang::String, s2: &java::lang::String) -> bool {
		return crate::org::apache::commons::lang3::strings::Strings::eq(s1, s2);
	}

	pub fn index_of(&self, seq: &java::lang::CharSequence, search_seq: &java::lang::CharSequence, start_pos: i32) -> i32 {
		return CharSequenceUtils::index_of(seq, search_seq, start_pos);
	}

	pub fn last_index_of(&self, seq: &java::lang::CharSequence, search_seq: &java::lang::CharSequence, start_pos: i32) -> i32 {
		return CharSequenceUtils::last_index_of(seq, search_seq, start_pos);
	}
}