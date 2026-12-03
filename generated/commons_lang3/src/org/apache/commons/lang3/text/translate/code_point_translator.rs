use java::io::IOException;
use java::io::Writer;

/// Helper subclass to CharSequenceTranslator to allow for translations that
/// will replace up to one character at a time.
/// @since 3.0
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/translate/CodePointTranslator.html">
/// CharSequenceTranslator</a>.
pub trait CodePointTranslator: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator {}

pub struct CodePointTranslator {
	base: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator,
}

impl crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator for CodePointTranslator {
	/// Implements translate to map onto the abstract translate(int, Writer) method.
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		/* final */ let code_point: i32 = Character::codePointAt(input, index);
		/* final */ let consumed: bool = self.translate(code_point, out);
		return if consumed { 1 } else { 0 };
	}
	/// Implements translate to map onto the abstract translate(int, Writer) method.
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		/* final */ let code_point: i32 = Character::codePointAt(input, index);
		/* final */ let consumed: bool = self.translate(code_point, out);
		return if consumed { 1 } else { 0 };
	}
	/// Implements translate to map onto the abstract translate(int, Writer) method.
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		/* final */ let code_point: i32 = Character::codePointAt(input, index);
		/* final */ let consumed: bool = self.translate(code_point, out);
		return if consumed { 1 } else { 0 };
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

impl crate::org::apache::commons::lang3::text::translate::code_point_translator::CodePointTranslator for CodePointTranslator {

}

impl CodePointTranslator {
	pub fn new() -> crate::org::apache::commons::lang3::text::translate::code_point_translator::CodePointTranslator {
		let mut self_ = CodePointTranslator {
			base: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator::new(),
		};
	// empty
		self_
	}
}