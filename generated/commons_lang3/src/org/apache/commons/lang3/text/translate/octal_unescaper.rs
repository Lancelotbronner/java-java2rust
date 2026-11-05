use java::io::IOException;
use java::io::Writer;
use crate::org::apache::commons::lang3::char_utils::CharUtils;

/// Translate escaped octal Strings back to their octal values.
/// For example, "\45" should go back to being the specific value (a %).
/// Note that this currently only supports the viable range of octal for Java; namely
/// 1 to 377. This is because parsing Java is the main use case.
/// @since 3.0
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/translate/OctalUnescaper.html">
/// OctalUnescaper</a>.
pub trait OctalUnescaper: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator {
	/// Checks if the given char is the character representation of one of the digit from 0 to 3.
	/// @param ch the char to check.
	/// @return true if the given char is the character representation of one of the digits from 0 to 3.
	fn is_zero_to_three(&self, ch: u16) -> bool;
}

pub struct OctalUnescaper {
	base: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator,
}

impl crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator for OctalUnescaper {
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		// how many characters left, ignoring the first \
		/* final */ let remaining: i32 = input.length() - index - 1;
		/* final */ let builder: StringBuilder = StringBuilder::new();
		if input.charAt(index) == '\\' && remaining > 0 && CharUtils::is_octal(&input.charAt(index + 1)) {
			/* final */ let next: i32 = index + 1;
			/* final */ let next2: i32 = index + 2;
			/* final */ let next3: i32 = index + 3;
			// we know this is good as we checked it in the if block above
			builder.append(&input.charAt(next));
			if remaining > 1 && CharUtils::is_octal(&input.charAt(next2)) {
				builder.append(&input.charAt(next2));
				if remaining > 2 && self.is_zero_to_three(&input.charAt(next)) && CharUtils::is_octal(&input.charAt(next3)) {
					builder.append(&input.charAt(next3));
				}
			}
			out.write(&Integer::parseInt(&builder.toString(), 8));
			return 1 + builder.length();
		}
		return 0;
	}
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		// how many characters left, ignoring the first \
		/* final */ let remaining: i32 = input.length() - index - 1;
		/* final */ let builder: StringBuilder = StringBuilder::new();
		if input.charAt(index) == '\\' && remaining > 0 && CharUtils::is_octal(&input.charAt(index + 1)) {
			/* final */ let next: i32 = index + 1;
			/* final */ let next2: i32 = index + 2;
			/* final */ let next3: i32 = index + 3;
			// we know this is good as we checked it in the if block above
			builder.append(&input.charAt(next));
			if remaining > 1 && CharUtils::is_octal(&input.charAt(next2)) {
				builder.append(&input.charAt(next2));
				if remaining > 2 && self.is_zero_to_three(&input.charAt(next)) && CharUtils::is_octal(&input.charAt(next3)) {
					builder.append(&input.charAt(next3));
				}
			}
			out.write(&Integer::parseInt(&builder.toString(), 8));
			return 1 + builder.length();
		}
		return 0;
	}
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		// how many characters left, ignoring the first \
		/* final */ let remaining: i32 = input.length() - index - 1;
		/* final */ let builder: StringBuilder = StringBuilder::new();
		if input.charAt(index) == '\\' && remaining > 0 && CharUtils::is_octal(&input.charAt(index + 1)) {
			/* final */ let next: i32 = index + 1;
			/* final */ let next2: i32 = index + 2;
			/* final */ let next3: i32 = index + 3;
			// we know this is good as we checked it in the if block above
			builder.append(&input.charAt(next));
			if remaining > 1 && CharUtils::is_octal(&input.charAt(next2)) {
				builder.append(&input.charAt(next2));
				if remaining > 2 && self.is_zero_to_three(&input.charAt(next)) && CharUtils::is_octal(&input.charAt(next3)) {
					builder.append(&input.charAt(next3));
				}
			}
			out.write(&Integer::parseInt(&builder.toString(), 8));
			return 1 + builder.length();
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

impl crate::org::apache::commons::lang3::text::translate::octal_unescaper::OctalUnescaper for OctalUnescaper {
	/// Checks if the given char is the character representation of one of the digit from 0 to 3.
	/// @param ch the char to check.
	/// @return true if the given char is the character representation of one of the digits from 0 to 3.
	fn is_zero_to_three(&self, ch: u16) -> bool { ch >= '0' && ch <= '3' }
}

impl OctalUnescaper {
	pub fn new() -> crate::org::apache::commons::lang3::text::translate::octal_unescaper::OctalUnescaper {
		let mut self_ = OctalUnescaper {
			base: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator::new(),
		};
	// empty
		self_
	}
}