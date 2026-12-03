use java::util::Arrays;
use crate::org::apache::commons::lang3::array_sorter::ArraySorter;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::string_utils::StringUtils;

/// A matcher class that can be queried to determine if a character array
/// portion matches.
/// <p>
/// This class comes complete with various factory methods.
/// If these do not suffice, you can subclass and implement your own matcher.
/// </p>
/// @since 2.2
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/matcher/StringMatcherFactory.html">
/// StringMatcherFactory</a>.
pub struct StrMatcher;

impl StrMatcher {
	/// Creates a matcher from a character.
	/// @param ch  the character to match, must not be null.
	/// @return a new Matcher for the given char.
	pub fn char_matcher(ch: u16) -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return CharMatcher::new(ch);
	}

	/// Creates a matcher from a set of characters.
	/// @param chars  the characters to match, null or empty matches nothing.
	/// @return a new matcher for the given char[].
	pub fn char_set_matcher(chars: &[u16]) -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		if ArrayUtils::is_empty(chars) {
			return crate::org::apache::commons::lang3::text::str_matcher::NONE_MATCHER;
		}
		if chars.length == 1 {
			return CharMatcher::new(chars[0]);
		}
		return CharSetMatcher::new(chars);
	}

	/// Creates a matcher from a string representing a set of characters.
	/// @param chars  the characters to match, null or empty matches nothing.
	/// @return a new Matcher for the given characters.
	pub fn char_set_matcher(chars: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		if StringUtils::is_empty(chars) {
			return crate::org::apache::commons::lang3::text::str_matcher::NONE_MATCHER;
		}
		if chars.length() == 1 {
			return CharMatcher::new(&chars.charAt(0));
		}
		return CharSetMatcher::new(&chars.toCharArray());
	}

	/// Gets the matcher for the comma character.
	/// @return the matcher for a comma.
	pub fn comma_matcher() -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return crate::org::apache::commons::lang3::text::str_matcher::COMMA_MATCHER;
	}

	/// Gets the matcher for the double quote character.
	/// @return the matcher for a double quote.
	pub fn double_quote_matcher() -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return crate::org::apache::commons::lang3::text::str_matcher::DOUBLE_QUOTE_MATCHER;
	}

	/// Gets the matcher for no characters.
	/// @return the matcher that matches nothing.
	pub fn none_matcher() -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return crate::org::apache::commons::lang3::text::str_matcher::NONE_MATCHER;
	}

	/// Gets the matcher for the single or double quote character.
	/// @return the matcher for a single or double quote.
	pub fn quote_matcher() -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return crate::org::apache::commons::lang3::text::str_matcher::QUOTE_MATCHER;
	}

	/// Gets the matcher for the single quote character.
	/// @return the matcher for a single quote.
	pub fn single_quote_matcher() -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return crate::org::apache::commons::lang3::text::str_matcher::SINGLE_QUOTE_MATCHER;
	}

	/// Gets the matcher for the space character.
	/// @return the matcher for a space.
	pub fn space_matcher() -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return crate::org::apache::commons::lang3::text::str_matcher::SPACE_MATCHER;
	}

	/// Gets the matcher for the same characters as StringTokenizer,
	/// namely space, tab, newline and form-feed.
	/// @return the split matcher.
	pub fn split_matcher() -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return crate::org::apache::commons::lang3::text::str_matcher::SPLIT_MATCHER;
	}

	/// Creates a matcher for a string.
	/// @param str  the string to match, null or empty matches nothing.
	/// @return a new Matcher for the given String.
	pub fn string_matcher(str: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		if StringUtils::is_empty(str) {
			return crate::org::apache::commons::lang3::text::str_matcher::NONE_MATCHER;
		}
		return StringMatcher::new(str);
	}

	/// Gets the matcher for the tab character.
	/// @return the matcher for a tab.
	pub fn tab_matcher() -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return crate::org::apache::commons::lang3::text::str_matcher::TAB_MATCHER;
	}

	/// Gets the matcher to String trim() whitespace characters.
	/// @return the trim matcher.
	pub fn trim_matcher() -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		return crate::org::apache::commons::lang3::text::str_matcher::TRIM_MATCHER;
	}

	fn new() -> crate::org::apache::commons::lang3::text::str_matcher::StrMatcher {
		let mut self_ = StrMatcher;
		self_
	}

	/// Tests whether the number of matching characters, zero for no match.
	/// <p>
	/// This method is called to check for a match.
	/// The parameter {@code pos} represents the current position to be
	/// checked in the string {@code buffer} (a character array which must
	/// not be changed).
	/// The API guarantees that {@code pos} is a valid index for {@code buffer}.
	/// </p>
	/// <p>
	/// The matching code may check one character or many.
	/// It may check characters preceding {@code pos} as well as those after.
	/// </p>
	/// <p>
	/// It must return zero for no match, or a positive number if a match was found.
	/// The number indicates the number of characters that matched.
	/// </p>
	/// @param buffer  the text content to match against, do not change.
	/// @param pos  the starting position for the match, valid for buffer.
	/// @return the number of matching characters, zero for no match.
	/// @since 2.4
	pub fn is_match(&self, buffer: &[u16], pos: i32) -> i32 {
		return self.is_match(buffer, pos, 0, buffer.length);
	}

	/// Tests whether the number of matching characters, zero for no match.
	/// <p>
	/// This method is called to check for a match.
	/// The parameter {@code pos} represents the current position to be
	/// checked in the string {@code buffer} (a character array which must
	/// not be changed).
	/// The API guarantees that {@code pos} is a valid index for {@code buffer}.
	/// </p>
	/// <p>
	/// The character array may be larger than the active area to be matched.
	/// Only values in the buffer between the specified indices may be accessed.
	/// </p>
	/// <p>
	/// The matching code may check one character or many.
	/// It may check characters preceding {@code pos} as well as those
	/// after, so long as no checks exceed the bounds specified.
	/// </p>
	/// <p>
	/// It must return zero for no match, or a positive number if a match was found.
	/// The number indicates the number of characters that matched.
	/// </p>
	/// @param buffer  the text content to match against, do not change.
	/// @param pos  the starting position for the match, valid for buffer.
	/// @param bufferStart  the first active index in the buffer, valid for buffer.
	/// @param bufferEnd  the end index (exclusive) of the active buffer, valid for buffer.
	/// @return the number of matching characters, zero for no match.
	pub fn is_match(&self, buffer: &[u16], pos: i32, buffer_start: i32, buffer_end: i32) -> i32 {}
}

static COMMA_MATCHER: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher = CharMatcher::new(',');

static TAB_MATCHER: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher = CharMatcher::new('\t');

static SPACE_MATCHER: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher = CharMatcher::new(' ');

static SPLIT_MATCHER: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher = CharSetMatcher::new(&" \t\n\r\f".toCharArray());

static TRIM_MATCHER: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher = TrimMatcher::new();

static SINGLE_QUOTE_MATCHER: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher = CharMatcher::new('\'');

static DOUBLE_QUOTE_MATCHER: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher = CharMatcher::new('"');

static QUOTE_MATCHER: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher = CharSetMatcher::new(&"'\"".toCharArray());

static NONE_MATCHER: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher = NoMatcher::new();

/// Class used to define a character for matching purposes.
struct CharMatcher {
	base: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher,
	ch: u16,
}

impl CharMatcher {
	fn new(ch: u16) -> crate::org::apache::commons::lang3::text::str_matcher::CharMatcher {
		let mut self_ = CharMatcher {
			base: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher::new(),
			ch: 0,
		};

		self_.ch = ch;
		self_
	}

	/// Tests whether or not the given character matches.
	/// @param buffer  the text content to match against, do not change.
	/// @param pos  the starting position for the match, valid for buffer.
	/// @param bufferStart  the first active index in the buffer, valid for buffer.
	/// @param bufferEnd  the end index of the active buffer, valid for buffer.
	/// @return the number of matching characters, zero for no match.
	pub fn is_match(&self, buffer: &[u16], pos: i32, buffer_start: i32, buffer_end: i32) -> i32 {
		return if self.ch == buffer[pos] { 1 } else { 0 };
	}
}

/// Class used to define a set of characters for matching purposes.
struct CharSetMatcher {
	base: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher,
	chars: &[u16],
}

impl CharSetMatcher {
	fn new(chars: &[u16]) -> crate::org::apache::commons::lang3::text::str_matcher::CharSetMatcher {
		let mut self_ = CharSetMatcher {
			base: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher::new(),
			chars: null,
		};

		self_.chars = ArraySorter::sort(&chars.clone());
		self_
	}

	/// Returns whether or not the given character matches.
	/// @param buffer  the text content to match against, do not change.
	/// @param pos  the starting position for the match, valid for buffer.
	/// @param bufferStart  the first active index in the buffer, valid for buffer.
	/// @param bufferEnd  the end index of the active buffer, valid for buffer.
	/// @return the number of matching characters, zero for no match.
	pub fn is_match(&self, buffer: &[u16], pos: i32, buffer_start: i32, buffer_end: i32) -> i32 {
		return if Arrays::binarySearch(self.chars, buffer[pos]) >= 0 { 1 } else { 0 };
	}
}

/// Class used to match no characters.
struct NoMatcher {
	base: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher,
}

impl NoMatcher {
	fn new() -> crate::org::apache::commons::lang3::text::str_matcher::NoMatcher {
		let mut self_ = NoMatcher {
			base: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher::new(),
		};
		self_
	}

	/// Always returns {@code false}.
	/// @param buffer  the text content to match against, do not change.
	/// @param pos  the starting position for the match, valid for buffer.
	/// @param bufferStart  the first active index in the buffer, valid for buffer.
	/// @param bufferEnd  the end index of the active buffer, valid for buffer.
	/// @return the number of matching characters, zero for no match.
	pub fn is_match(&self, buffer: &[u16], pos: i32, buffer_start: i32, buffer_end: i32) -> i32 {
		return 0;
	}
}

/// Class used to define a set of characters for matching purposes.
struct StringMatcher {
	base: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher,
	chars: &[u16],
}

impl StringMatcher {
	fn new(str: &java::lang::String) -> crate::org::apache::commons::lang3::text::str_matcher::StringMatcher {
		let mut self_ = StringMatcher {
			base: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher::new(),
			chars: null,
		};

		self_.chars = str.toCharArray();
		self_
	}

	/// Tests whether or not the given text matches the stored string.
	/// @param buffer  the text content to match against, do not change.
	/// @param pos  the starting position for the match, valid for buffer.
	/// @param bufferStart  the first active index in the buffer, valid for buffer.
	/// @param bufferEnd  the end index of the active buffer, valid for buffer.
	/// @return the number of matching characters, zero for no match.
	pub fn is_match(&self, buffer: &[u16], mut pos: i32, buffer_start: i32, buffer_end: i32) -> i32 {
		/* final */ let len: i32 = self.chars.length;
		if pos + len > buffer_end {
			return 0;
		}
		{
			let mut i: i32 = 0;
			while i < self.chars.length {
				if self.chars[i] != buffer[pos] {
					return 0;
				}
				i += 1;
				pos += 1;
			}
		}
		return len;
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.base.toString() + ' ' + Arrays::toString(self.chars);
	}
}

/// Class used to match whitespace as per trim().
struct TrimMatcher {
	base: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher,
}

impl TrimMatcher {
	fn new() -> crate::org::apache::commons::lang3::text::str_matcher::TrimMatcher {
		let mut self_ = TrimMatcher {
			base: crate::org::apache::commons::lang3::text::str_matcher::StrMatcher::new(),
		};
		self_
	}

	/// Tests whether or not the given character matches.
	/// @param buffer  the text content to match against, do not change.
	/// @param pos  the starting position for the match, valid for buffer.
	/// @param bufferStart  the first active index in the buffer, valid for buffer.
	/// @param bufferEnd  the end index of the active buffer, valid for buffer.
	/// @return the number of matching characters, zero for no match.
	pub fn is_match(&self, buffer: &[u16], pos: i32, buffer_start: i32, buffer_end: i32) -> i32 {
		return if buffer[pos] <= 32 { 1 } else { 0 };
	}
}