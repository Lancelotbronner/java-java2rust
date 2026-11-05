use java::io::IOException;
use java::io::Writer;

/// Translates code points to their Unicode escaped value.
/// @since 3.0
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/translate/UnicodeEscaper.html">
/// UnicodeEscaper</a>.
pub trait UnicodeEscaper: crate::org::apache::commons::lang3::text::translate::code_point_translator::CodePointTranslator {
	/// Converts the given code point to a hexadecimal string of the form {@code "\\uXXXX"}
	/// @param codePoint
	/// a Unicode code point.
	/// @return the hexadecimal string for the given code point.
	/// @since 3.2
	fn to_utf16_escape(&self, code_point: i32) -> java::lang::String;
}

pub struct UnicodeEscaper {
	base: crate::org::apache::commons::lang3::text::translate::code_point_translator::CodePointTranslator,
	below: i32,
	above: i32,
	between: bool,
}

impl crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator for UnicodeEscaper {
	/// {@inheritDoc}
	fn translate(&self, code_point: i32, out: &java::io::Writer) -> bool {
		if self.between {
			if code_point < self.below || code_point > self.above {
				return false;
			}
		} else if code_point >= self.below && code_point <= self.above {
			return false;
		}
		// TODO: Handle potential + sign per various Unicode escape implementations
		if code_point > 0xffff {
			out.write(&self.to_utf16_escape(code_point));
		} else {
			out.write("\\u");
			out.write(crate::org::apache::commons::lang3::text::translate::char_sequence_translator::HEX_DIGITS[code_point /* signed */ >> 12 & 15]);
			out.write(crate::org::apache::commons::lang3::text::translate::char_sequence_translator::HEX_DIGITS[code_point /* signed */ >> 8 & 15]);
			out.write(crate::org::apache::commons::lang3::text::translate::char_sequence_translator::HEX_DIGITS[code_point /* signed */ >> 4 & 15]);
			out.write(crate::org::apache::commons::lang3::text::translate::char_sequence_translator::HEX_DIGITS[code_point & 15]);
		}
		return true;
	}
	/// {@inheritDoc}
	fn translate(&self, code_point: i32, out: &java::io::Writer) -> bool {
		if self.between {
			if code_point < self.below || code_point > self.above {
				return false;
			}
		} else if code_point >= self.below && code_point <= self.above {
			return false;
		}
		// TODO: Handle potential + sign per various Unicode escape implementations
		if code_point > 0xffff {
			out.write(&self.to_utf16_escape(code_point));
		} else {
			out.write("\\u");
			out.write(crate::org::apache::commons::lang3::text::translate::char_sequence_translator::HEX_DIGITS[code_point /* signed */ >> 12 & 15]);
			out.write(crate::org::apache::commons::lang3::text::translate::char_sequence_translator::HEX_DIGITS[code_point /* signed */ >> 8 & 15]);
			out.write(crate::org::apache::commons::lang3::text::translate::char_sequence_translator::HEX_DIGITS[code_point /* signed */ >> 4 & 15]);
			out.write(crate::org::apache::commons::lang3::text::translate::char_sequence_translator::HEX_DIGITS[code_point & 15]);
		}
		return true;
	}
	/// {@inheritDoc}
	fn translate(&self, code_point: i32, out: &java::io::Writer) -> bool {
		if self.between {
			if code_point < self.below || code_point > self.above {
				return false;
			}
		} else if code_point >= self.below && code_point <= self.above {
			return false;
		}
		// TODO: Handle potential + sign per various Unicode escape implementations
		if code_point > 0xffff {
			out.write(&self.to_utf16_escape(code_point));
		} else {
			out.write("\\u");
			out.write(crate::org::apache::commons::lang3::text::translate::char_sequence_translator::HEX_DIGITS[code_point /* signed */ >> 12 & 15]);
			out.write(crate::org::apache::commons::lang3::text::translate::char_sequence_translator::HEX_DIGITS[code_point /* signed */ >> 8 & 15]);
			out.write(crate::org::apache::commons::lang3::text::translate::char_sequence_translator::HEX_DIGITS[code_point /* signed */ >> 4 & 15]);
			out.write(crate::org::apache::commons::lang3::text::translate::char_sequence_translator::HEX_DIGITS[code_point & 15]);
		}
		return true;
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

impl crate::org::apache::commons::lang3::text::translate::unicode_escaper::UnicodeEscaper for UnicodeEscaper {
	/// Converts the given code point to a hexadecimal string of the form {@code "\\uXXXX"}
	/// @param codePoint
	/// a Unicode code point.
	/// @return the hexadecimal string for the given code point.
	/// @since 3.2
	fn to_utf16_escape(&self, code_point: i32) -> java::lang::String { "\\u" + crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator::hex(code_point) }
}

impl UnicodeEscaper {
	/// Constructs a {@link UnicodeEscaper} above the specified value (exclusive).
	/// @param codePoint above which to escape.
	/// @return the newly created {@link UnicodeEscaper} instance.
	pub fn above(code_point: i32) -> crate::org::apache::commons::lang3::text::translate::unicode_escaper::UnicodeEscaper {
		return crate::org::apache::commons::lang3::text::translate::unicode_escaper::UnicodeEscaper::outside_of(0, code_point);
	}

	/// Constructs a {@link UnicodeEscaper} below the specified value (exclusive).
	/// @param codePoint below which to escape.
	/// @return the newly created {@link UnicodeEscaper} instance.
	pub fn below(code_point: i32) -> crate::org::apache::commons::lang3::text::translate::unicode_escaper::UnicodeEscaper {
		return crate::org::apache::commons::lang3::text::translate::unicode_escaper::UnicodeEscaper::outside_of(code_point, Integer::MAX_VALUE);
	}

	/// Constructs a {@link UnicodeEscaper} between the specified values (inclusive).
	/// @param codePointLow above which to escape.
	/// @param codePointHigh below which to escape.
	/// @return the newly created {@link UnicodeEscaper} instance.
	pub fn between(code_point_low: i32, code_point_high: i32) -> crate::org::apache::commons::lang3::text::translate::unicode_escaper::UnicodeEscaper {
		return UnicodeEscaper::new(code_point_low, code_point_high, true);
	}

	/// Constructs a {@link UnicodeEscaper} outside of the specified values (exclusive).
	/// @param codePointLow below which to escape.
	/// @param codePointHigh above which to escape.
	/// @return the newly created {@link UnicodeEscaper} instance.
	pub fn outside_of(code_point_low: i32, code_point_high: i32) -> crate::org::apache::commons::lang3::text::translate::unicode_escaper::UnicodeEscaper {
		return UnicodeEscaper::new(code_point_low, code_point_high, false);
	}

	pub fn new() -> crate::org::apache::commons::lang3::text::translate::unicode_escaper::UnicodeEscaper {
		let mut self_ = UnicodeEscaper::new(0, Integer::MAX_VALUE, true);
		self_
	}

	fn new(below: i32, above: i32, between: bool) -> crate::org::apache::commons::lang3::text::translate::unicode_escaper::UnicodeEscaper {
		let mut self_ = UnicodeEscaper {
			base: crate::org::apache::commons::lang3::text::translate::code_point_translator::CodePointTranslator::new(),
			below: 0,
			above: 0,
			between: false,
		};

		self_.below = below;
		self_.above = above;
		self_.between = between;
		self_
	}
}