use java::io::IOException;
use java::io::Writer;

/// Helper subclass to CharSequenceTranslator to remove unpaired surrogates.
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/translate/UnicodeUnpairedSurrogateRemover.html">
/// UnicodeUnpairedSurrogateRemover</a>.
pub trait UnicodeUnpairedSurrogateRemover: crate::org::apache::commons::lang3::text::translate::code_point_translator::CodePointTranslator {}

pub struct UnicodeUnpairedSurrogateRemover {
	base: crate::org::apache::commons::lang3::text::translate::code_point_translator::CodePointTranslator,
}

impl crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator for UnicodeUnpairedSurrogateRemover {
	/// Implements translate that throws out unpaired surrogates.
	/// {@inheritDoc}
	fn translate(&self, code_point: i32, out: &java::io::Writer) -> bool { code_point >= Character::MIN_SURROGATE && code_point <= Character::MAX_SURROGATE }
	/// Implements translate that throws out unpaired surrogates.
	/// {@inheritDoc}
	fn translate(&self, code_point: i32, out: &java::io::Writer) -> bool { code_point >= Character::MIN_SURROGATE && code_point <= Character::MAX_SURROGATE }
	/// Implements translate that throws out unpaired surrogates.
	/// {@inheritDoc}
	fn translate(&self, code_point: i32, out: &java::io::Writer) -> bool { code_point >= Character::MIN_SURROGATE && code_point <= Character::MAX_SURROGATE }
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

impl crate::org::apache::commons::lang3::text::translate::unicode_unpaired_surrogate_remover::UnicodeUnpairedSurrogateRemover for UnicodeUnpairedSurrogateRemover {

}

impl UnicodeUnpairedSurrogateRemover {
	pub fn new() -> crate::org::apache::commons::lang3::text::translate::unicode_unpaired_surrogate_remover::UnicodeUnpairedSurrogateRemover {
		let mut self_ = UnicodeUnpairedSurrogateRemover {
			base: crate::org::apache::commons::lang3::text::translate::code_point_translator::CodePointTranslator::new(),
		};
	// empty
		self_
	}
}