use java::io::IOException;
use java::io::StringWriter;
use java::io::Writer;
use java::util::HashMap;
use java::util::HashSet;

/// Adapted from apache commons-lang3 project.
/// <p>
/// Unescapes escaped chars in strings.
pub struct StringEscapeUtils;

impl StringEscapeUtils {
	fn new() -> crate::com::github::javaparser::utils::string_escape_utils::StringEscapeUtils {
		let mut self_ = StringEscapeUtils;
		self_
	}

	/// <p>Escapes the characters in a {@code String} using Java String rules.</p>
	/// <p>
	/// <p>Deals correctly with quotes and control-chars (tab, backslash, cr, ff, etc.) </p>
	/// <p>
	/// <p>So a tab becomes the characters {@code '\\'} and
	/// {@code 't'}.</p>
	/// <p>
	/// <p>The only difference between Java strings and JavaScript strings
	/// is that in JavaScript, a single quote and forward-slash (/) are escaped.</p>
	/// <p>
	/// <p>Example:</p>
	/// <pre>
	/// input string: He didn't say, "Stop!"
	/// output string: He didn't say, \"Stop!\"
	/// </pre>
	/// @param input String to escape values in, may be null
	/// @return String with escaped values, {@code null} if null string input
	pub fn escape_java(input: &java::lang::String) -> java::lang::String {
		return crate::com::github::javaparser::utils::string_escape_utils::ESCAPE_JAVA.translate(input)?;
	}

	/// <p>Unescapes any Java literals found in the {@code String}.
	/// For example, it will turn a sequence of {@code '\'} and
	/// {@code 'n'} into a newline character, unless the {@code '\'}
	/// is preceded by another {@code '\'}.</p>
	/// <p>
	/// This can be replaced by String::translateEscapes in JDK 13
	/// @param input the {@code String} to unescape, may be null
	/// @return a new unescaped {@code String}, {@code null} if null string input
	pub fn unescape_java(input: &java::lang::String) -> java::lang::String {
		return crate::com::github::javaparser::utils::string_escape_utils::UNESCAPE_JAVA.translate(input)?;
	}

	pub fn unescape_java_text_block(input: &java::lang::String) -> java::lang::String {
		return crate::com::github::javaparser::utils::string_escape_utils::UNESCAPE_JAVA_TEXT_BLOCK.translate(input)?;
	}
}

static JAVA_CTRL_CHARS_UNESCAPE: crate::com::github::javaparser::utils::string_escape_utils::LookupTranslator = LookupTranslator::new(&[&["\\b", "\b"], &["\\n", "\n"], &["\\t", "\t"], &["\\f", "\f"], &["\\r", "\r"]]);

static JAVA_CTRL_CHARS_ESCAPE: crate::com::github::javaparser::utils::string_escape_utils::LookupTranslator = LookupTranslator::new(&[&["\b", "\\b"], &["\n", "\\n"], &["\t", "\\t"], &["\f", "\\f"], &["\r", "\\r"]]);

static ESCAPE_JAVA: crate::com::github::javaparser::utils::string_escape_utils::CharSequenceTranslator = AggregateTranslator::new(LookupTranslator::new(&[&["\"", "\\\""], &["\\", "\\\\"]]), crate::com::github::javaparser::utils::string_escape_utils::JAVA_CTRL_CHARS_ESCAPE);

static UNESCAPE_JAVA: crate::com::github::javaparser::utils::string_escape_utils::CharSequenceTranslator = AggregateTranslator::new(OctalUnescaper::new(), UnicodeUnescaper::new(), crate::com::github::javaparser::utils::string_escape_utils::JAVA_CTRL_CHARS_UNESCAPE, LookupTranslator::new(&[&["\\\\", "\\"], &["\\\"", "\""], &["\\'", "'"], &["\\", ""]]));

static UNESCAPE_JAVA_TEXT_BLOCK: crate::com::github::javaparser::utils::string_escape_utils::CharSequenceTranslator = AggregateTranslator::new(OctalUnescaper::new(), UnicodeUnescaper::new(), crate::com::github::javaparser::utils::string_escape_utils::JAVA_CTRL_CHARS_UNESCAPE, LookupTranslator::new(&[&["\\\\", "\\"], &["\\\"", "\""], &["\\'", "'"], &["\\", ""], &["\\s", " "], &["\\\n", ""]]));

/// Adapted from apache commons-lang3 project.
/// <p>
/// An API for translating text.
/// Its core use is to escape and unescape text. Because escaping and unescaping
/// is completely contextual, the API does not present two separate signatures.
/// @since 3.0
struct CharSequenceTranslator;

impl CharSequenceTranslator {
	/// Translate a set of codepoints, represented by an int index into a CharSequence,
	/// into another set of codepoints. The number of codepoints consumed must be returned,
	/// and the only IOExceptions thrown must be from interacting with the Writer so that
	/// the top level API may reliably ignore StringWriter IOExceptions.
	/// @param input CharSequence that is being translated
	/// @param index int representing the current point of translation
	/// @param out Writer to translate the text to
	/// @return int count of codepoints consumed
	/// @throws IOException if and only if the Writer produces an IOException
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {}

	/// Helper for non-Writer usage.
	/// @param input CharSequence to be translated
	/// @return String output of translation
	fn translate(&self, input: &java::lang::CharSequence) -> java::lang::String {
		if input == null {
			unimplemented!();
		}
		let r0 = 'try0: {
			/* final */ let writer: StringWriter = StringWriter::new(input.length() * 2);
			if let Err(e) = self.translate(input, writer) {
				return Err(e);
			};
			return writer.toString();
			break 'try0 Ok(());
		};
		match r0 {
			Err(ioe) if java::lang::instance_of::<IOException>(ioe) => {
				// this should never ever happen while writing to a StringWriter
				break 'try0 Err(RuntimeException::new(ioe));
			},
			Err(_) => (),
			Ok(_) => {
				return writer.toString();
			}
		}
	}

	/// Translate an input onto a Writer. This is intentionally final as its algorithm is
	/// tightly coupled with the abstract method of this class.
	/// @param input CharSequence that is being translated
	/// @param out Writer to translate the text to
	/// @throws IOException if and only if the Writer produces an IOException
	fn translate(&self, input: &java::lang::CharSequence, out: &java::io::Writer) /* thrown(java.io.IOException | java.lang.IllegalArgumentException) */ {
		if out == null {
			return Err(IllegalArgumentException::new("The Writer must not be null"));
		}
		if input == null {
			return;
		}
		let mut pos: i32 = 0;
		/* final */ let len: i32 = input.length();
		while pos < len {
			/* final */ let consumed: i32 = self.translate(input, pos, out)?;
			if consumed == 0 {
				// inlined implementation of Character.toChars(Character.codePointAt(input, pos))
				// avoids allocating temp char arrays and duplicate checks
				let c1: char = input.charAt(pos);
				out.write(c1);
				pos += 1;
				if Character::isHighSurrogate(c1) && pos < len {
					let c2: char = input.charAt(pos);
					if Character::isLowSurrogate(c2) {
						out.write(c2);
						pos += 1;
					}
				}
				continue;
			}
			// and they just took care of a surrogate pair
			for pt in 0..consumed {
				pos += Character::charCount(&Character::codePointAt(input, pos));
			}
		}
	}
}

/// Adapted from apache commons-lang3 project.
/// <p>
/// Translates a value using a lookup table.
/// @since 3.0
struct LookupTranslator {
	base: CharSequenceTranslator,
	lookup_map: java::util::HashMap,
	prefix_set: java::util::HashSet,
	shortest: i32,
	longest: i32,
}

impl LookupTranslator {
	fn new(lookup: &[&[java::lang::CharSequence]]) -> crate::com::github::javaparser::utils::string_escape_utils::LookupTranslator {
		let mut self_ = LookupTranslator {
			base: CharSequenceTranslator::new(),
			lookup_map: null,
			prefix_set: null,
			shortest: 0,
			longest: 0,
		};

		self_.lookup_map = HashMap::new();
		self_.prefix_set = HashSet::new();
		let mut _shortest: i32 = Integer::MAX_VALUE;
		let mut _longest: i32 = 0;
		if lookup != null {
			for /* final */ seq in lookup {
				self_.lookupMap.put(&seq[0].toString(), &seq[1].toString());
				self_.prefixSet.add(&seq[0].charAt(0));
				/* final */ let sz: i32 = seq[0].length();
				if sz < _shortest {
					_shortest = sz;
				}
				if sz > _longest {
					_longest = sz;
				}
			}
		}
		self_.shortest = _shortest;
		self_.longest = _longest;
		self_
	}

	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		// check if translation exists for the input at position index
		if self.prefix_set.contains(&input.charAt(index)) {
			let mut max: i32 = self.longest;
			if index + self.longest > input.length() {
				max = input.length() - index;
			}
			// implement greedy algorithm by trying maximum match first
			{
				let mut i: i32 = max;
				while i >= self.shortest {
					/* final */ let sub_seq: CharSequence = input.subSequence(index, index + i);
					/* final */ let result: String = self.lookup_map.get(&sub_seq.toString());
					if result != null {
						out.write(result);
						return i;
					}
					i -= 1;
				}
			}
		}
		return 0;
	}
}

/// Adapted from apache commons-lang3 project.
/// <p>
/// Executes a sequence of translators one after the other. Execution ends whenever
/// the first translator consumes codepoints from the input.
/// @since 3.0
struct AggregateTranslator {
	base: CharSequenceTranslator,
	translators: &[crate::com::github::javaparser::utils::string_escape_utils::CharSequenceTranslator],
}

impl AggregateTranslator {
	fn new(translators: &[crate::com::github::javaparser::utils::string_escape_utils::CharSequenceTranslator]) -> crate::com::github::javaparser::utils::string_escape_utils::AggregateTranslator {
		let mut self_ = AggregateTranslator {
			base: CharSequenceTranslator::new(),
			translators: null,
		};

		self_.translators = if translators == null { null } else { translators.clone() };
		self_
	}

	/// The first translator to consume codepoints from the input is the 'winner'.
	/// Execution stops with the number of consumed codepoints being returned.
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		for /* final */ translator in self.translators {
			/* final */ let consumed: i32 = translator.translate(input, index, out)?;
			if consumed != 0 {
				return consumed;
			}
		}
		return 0;
	}
}

/// Adapted from apache commons-lang3 project.
/// <p>
/// Translate escaped octal Strings back to their octal values.
/// <p>
/// For example, "\45" should go back to being the specific value (a %).
/// <p>
/// Note that this currently only supports the viable range of octal for Java; namely
/// 1 to 377. This is because parsing Java is the main use case.
/// @since 3.0
struct OctalUnescaper {
	base: CharSequenceTranslator,
}

impl OctalUnescaper {
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		// how many characters left, ignoring the first \
		/* final */ let remaining: i32 = input.length() - index - 1;
		/* final */ let builder: StringBuilder = StringBuilder::new();
		if input.charAt(index) == '\\' && remaining > 0 && self.is_octal_digit(&input.charAt(index + 1)) {
			/* final */ let next: i32 = index + 1;
			/* final */ let next2: i32 = index + 2;
			/* final */ let next3: i32 = index + 3;
			// we know this is good as we checked it in the if block above
			builder.append(&input.charAt(next));
			if remaining > 1 && self.is_octal_digit(&input.charAt(next2)) {
				builder.append(&input.charAt(next2));
				if remaining > 2 && self.is_zero_to_three(&input.charAt(next)) && self.is_octal_digit(&input.charAt(next3)) {
					builder.append(&input.charAt(next3));
				}
			}
			out.write(&Integer::parseInt(&builder.toString(), 8));
			return 1 + builder.length();
		}
		return 0;
	}

	/// Checks if the given char is an octal digit. Octal digits are the character representations of the digits 0 to
	/// 7.
	/// @param ch the char to check
	/// @return true if the given char is the character representation of one of the digits from 0 to 7
	fn is_octal_digit(&self, ch: u16) -> bool {
		return ch >= '0' && ch <= '7';
	}

	/// Checks if the given char is the character representation of one of the digit from 0 to 3.
	/// @param ch the char to check
	/// @return true if the given char is the character representation of one of the digits from 0 to 3
	fn is_zero_to_three(&self, ch: u16) -> bool {
		return ch >= '0' && ch <= '3';
	}
}

/// Adapted from apache commons-lang3 project.
/// <p>
/// Translates escaped Unicode values of the form \\u+\d\d\d\d back to
/// Unicode. It supports multiple 'u' characters and will work with or
/// without the +.
/// @since 3.0
struct UnicodeUnescaper {
	base: CharSequenceTranslator,
}

impl UnicodeUnescaper {
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		if input.charAt(index) == '\\' && index + 1 < input.length() && input.charAt(index + 1) == 'u' {
			// consume optional additional 'u' chars
			let mut i: i32 = 2;
			while index + i < input.length() && input.charAt(index + i) == 'u' {
				i += 1;
			}
			if index + i < input.length() && input.charAt(index + i) == '+' {
				i += 1;
			}
			if index + i + 4 <= input.length() {
				// Get 4 hex digits
				/* final */ let unicode: CharSequence = input.subSequence(index + i, index + i + 4);
				let r0 = 'try0: {
					/* final */ let value: i32 = Integer::parseInt(&unicode.toString(), 16);
					out.write(value as char);
					break 'try0 Ok(());
				};
				match r0 {
					Err(nfe) if java::lang::instance_of::<NumberFormatException>(nfe) => {
						break 'try0 Err(IllegalArgumentException::new("Unable to parse unicode value: " + unicode, nfe));
					},
					Err(_) => (),
					Ok(_) => (),
				}
				return i + 4;
			}
			return Err(IllegalArgumentException::new("Less than 4 hex digits in unicode value: '" + input.subSequence(index, &input.length()) + "' due to end of CharSequence"));
		}
		return 0;
	}
}