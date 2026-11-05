use java::io::IOException;
use java::io::Writer;

/// Translates escaped Unicode values of the form \\u+\d\d\d\d back to
/// Unicode. It supports multiple 'u' characters and will work with or
/// without the +.
/// @since 3.0
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/translate/UnicodeUnescaper.html">
/// UnicodeUnescaper</a>.
pub trait UnicodeUnescaper: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator {}

pub struct UnicodeUnescaper {
	base: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator,
}

impl crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator for UnicodeUnescaper {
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
	/// Helper method to create a merger of this translator with another set of
	/// translators. Useful in customizing the standard functionality.
	/// @param translators CharSequenceTranslator array of translators to merge with this one.
	/// @return CharSequenceTranslator merging this translator with the others.
	fn with(&self, translators: &[crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator]) -> crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator {
		/* final */ let new_array: [Option<CharSequenceTranslator>; translators.length + 1] = [None; translators.length + 1];
		new_array[0] = self;
		return AggregateTranslator::new(&ArrayUtils::arraycopy(translators, 0, new_array, 1, translators.length));
	}
}

impl crate::org::apache::commons::lang3::text::translate::unicode_unescaper::UnicodeUnescaper for UnicodeUnescaper {

}

impl UnicodeUnescaper {
	pub fn new() -> crate::org::apache::commons::lang3::text::translate::unicode_unescaper::UnicodeUnescaper {
		let mut self_ = UnicodeUnescaper {
			base: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator::new(),
		};
	// empty
		self_
	}
}