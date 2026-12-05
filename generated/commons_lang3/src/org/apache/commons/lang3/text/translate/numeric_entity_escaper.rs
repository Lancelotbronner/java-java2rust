use crate::org::apache::commons::lang3::text::translate::*;
use java::io::IOException;
use java::io::Writer;

/// Translates code points to their XML numeric entity escaped value.
/// @since 3.0
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/translate/NumericEntityEscaper.html">
/// NumericEntityEscaper</a>.
pub trait NumericEntityEscaper: CodePointTranslator {}

pub struct NumericEntityEscaper {
	base: CodePointTranslator,
	below: i32,
	above: i32,
	between: bool,
}

impl CharSequenceTranslator for NumericEntityEscaper {
	/// {@inheritDoc}
	fn translate(&self, code_point: i32, out: &Writer) -> bool {
		if self.between {
			if code_point < self.below || code_point > self.above {
				return false;
			}
		} else if code_point >= self.below && code_point <= self.above {
			return false;
		}
		out.write("&#");
		out.write(&Integer::toString(code_point, 10));
		out.write(';');
		return true;
	}
	/// {@inheritDoc}
	fn translate(&self, code_point: i32, out: &Writer) -> bool {
		if self.between {
			if code_point < self.below || code_point > self.above {
				return false;
			}
		} else if code_point >= self.below && code_point <= self.above {
			return false;
		}
		out.write("&#");
		out.write(&Integer::toString(code_point, 10));
		out.write(';');
		return true;
	}
	/// {@inheritDoc}
	fn translate(&self, code_point: i32, out: &Writer) -> bool {
		if self.between {
			if code_point < self.below || code_point > self.above {
				return false;
			}
		} else if code_point >= self.below && code_point <= self.above {
			return false;
		}
		out.write("&#");
		out.write(&Integer::toString(code_point, 10));
		out.write(';');
		return true;
	}
	/// Helper method to create a merger of this translator with another set of
	/// translators. Useful in customizing the standard functionality.
	/// @param translators CharSequenceTranslator array of translators to merge with this one.
	/// @return CharSequenceTranslator merging this translator with the others.
	fn with(&self, translators: &[CharSequenceTranslator]) -> CharSequenceTranslator {
		/* final */ let new_array: [Option<CharSequenceTranslator>; translators.length + 1] = [None; translators.length + 1];
		new_array[0] = self;
		return AggregateTranslator::new(&ArrayUtils::arraycopy(translators, 0, new_array, 1, translators.length));
	}
}

impl NumericEntityEscaper for NumericEntityEscaper {

}

impl NumericEntityEscaper {
	/// Constructs a {@link NumericEntityEscaper} above the specified value (exclusive).
	/// @param codePoint above which to escape.
	/// @return the newly created {@link NumericEntityEscaper} instance.
	pub fn above(code_point: i32) -> NumericEntityEscaper {
		return NumericEntityEscaper::outside_of(0, code_point);
	}

	/// Constructs a {@link NumericEntityEscaper} below the specified value (exclusive).
	/// @param codePoint below which to escape.
	/// @return the newly created {@link NumericEntityEscaper} instance.
	pub fn below(code_point: i32) -> NumericEntityEscaper {
		return NumericEntityEscaper::outside_of(code_point, Integer::MAX_VALUE);
	}

	/// Constructs a {@link NumericEntityEscaper} between the specified values (inclusive).
	/// @param codePointLow above which to escape.
	/// @param codePointHigh below which to escape.
	/// @return the newly created {@link NumericEntityEscaper} instance.
	pub fn between(code_point_low: i32, code_point_high: i32) -> NumericEntityEscaper {
		return NumericEntityEscaper::new(code_point_low, code_point_high, true);
	}

	/// Constructs a {@link NumericEntityEscaper} outside of the specified values (exclusive).
	/// @param codePointLow below which to escape.
	/// @param codePointHigh above which to escape.
	/// @return the newly created {@link NumericEntityEscaper} instance.
	pub fn outside_of(code_point_low: i32, code_point_high: i32) -> NumericEntityEscaper {
		return NumericEntityEscaper::new(code_point_low, code_point_high, false);
	}

	pub fn new() -> NumericEntityEscaper {
		NumericEntityEscaper::new(0, Integer::MAX_VALUE, true)
	}

	fn new(below: i32, above: i32, between: bool) -> NumericEntityEscaper {
		let mut self_ = NumericEntityEscaper {
			base: CodePointTranslator::new(),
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