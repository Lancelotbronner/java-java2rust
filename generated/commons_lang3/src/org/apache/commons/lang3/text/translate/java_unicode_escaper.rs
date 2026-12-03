/// Translates code points to their Unicode escaped value suitable for Java source.
/// @since 3.2
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/translate/UnicodeEscaper.html">
/// UnicodeEscaper</a>.
pub trait JavaUnicodeEscaper: crate::org::apache::commons::lang3::text::translate::unicode_escaper::UnicodeEscaper {}

pub struct JavaUnicodeEscaper {
	base: crate::org::apache::commons::lang3::text::translate::unicode_escaper::UnicodeEscaper,
}

impl crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator for JavaUnicodeEscaper {
	/// {@inheritDoc}
	fn translate(&self, code_point: i32, out: &java::io::Writer) -> bool {
		if self.base.between {
			if code_point < self.base.below || code_point > self.base.above {
				return false;
			}
		} else if code_point >= self.base.below && code_point <= self.base.above {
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
		if self.base.between {
			if code_point < self.base.below || code_point > self.base.above {
				return false;
			}
		} else if code_point >= self.base.below && code_point <= self.base.above {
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
		if self.base.between {
			if code_point < self.base.below || code_point > self.base.above {
				return false;
			}
		} else if code_point >= self.base.below && code_point <= self.base.above {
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

impl crate::org::apache::commons::lang3::text::translate::unicode_escaper::UnicodeEscaper for JavaUnicodeEscaper {
	/// Converts the given code point to a hexadecimal string of the form {@code "\\uXXXX\\uXXXX"}
	/// @param codePoint
	/// a Unicode code point.
	/// @return the hexadecimal string for the given code point.
	fn to_utf16_escape(&self, code_point: i32) -> java::lang::String {
		/* final */ let surrogate_pair: [char; _] = Character::toChars(code_point);
		return "\\u" + crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator::hex(surrogate_pair[0]) + "\\u" + crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator::hex(surrogate_pair[1]);
	}
}

impl crate::org::apache::commons::lang3::text::translate::java_unicode_escaper::JavaUnicodeEscaper for JavaUnicodeEscaper {

}

impl JavaUnicodeEscaper {
	/// Constructs a {@link JavaUnicodeEscaper} above the specified value (exclusive).
	/// @param codePoint
	/// above which to escape.
	/// @return the newly created {@link UnicodeEscaper} instance.
	pub fn above(code_point: i32) -> crate::org::apache::commons::lang3::text::translate::java_unicode_escaper::JavaUnicodeEscaper {
		return crate::org::apache::commons::lang3::text::translate::java_unicode_escaper::JavaUnicodeEscaper::outside_of(0, code_point);
	}

	/// Constructs a {@link JavaUnicodeEscaper} below the specified value (exclusive).
	/// @param codePoint
	/// below which to escape.
	/// @return the newly created {@link UnicodeEscaper} instance.
	pub fn below(code_point: i32) -> crate::org::apache::commons::lang3::text::translate::java_unicode_escaper::JavaUnicodeEscaper {
		return crate::org::apache::commons::lang3::text::translate::java_unicode_escaper::JavaUnicodeEscaper::outside_of(code_point, Integer::MAX_VALUE);
	}

	/// Constructs a {@link JavaUnicodeEscaper} between the specified values (inclusive).
	/// @param codePointLow
	/// above which to escape.
	/// @param codePointHigh
	/// below which to escape.
	/// @return the newly created {@link UnicodeEscaper} instance.
	pub fn between(code_point_low: i32, code_point_high: i32) -> crate::org::apache::commons::lang3::text::translate::java_unicode_escaper::JavaUnicodeEscaper {
		return JavaUnicodeEscaper::new(code_point_low, code_point_high, true);
	}

	/// Constructs a {@link JavaUnicodeEscaper} outside of the specified values (exclusive).
	/// @param codePointLow
	/// below which to escape.
	/// @param codePointHigh
	/// above which to escape.
	/// @return the newly created {@link UnicodeEscaper} instance.
	pub fn outside_of(code_point_low: i32, code_point_high: i32) -> crate::org::apache::commons::lang3::text::translate::java_unicode_escaper::JavaUnicodeEscaper {
		return JavaUnicodeEscaper::new(code_point_low, code_point_high, false);
	}

	pub fn new(below: i32, above: i32, between: bool) -> crate::org::apache::commons::lang3::text::translate::java_unicode_escaper::JavaUnicodeEscaper {
		let mut self_ = JavaUnicodeEscaper {
			base: UnicodeEscaper::new(below, above, between),
		};
		self_
	}
}