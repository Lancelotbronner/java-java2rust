use java::io::IOException;
use java::io::Writer;
use crate::org::apache::commons::lang3::ArrayUtils;

/// Executes a sequence of translators one after the other. Execution ends whenever
/// the first translator consumes code points from the input.
/// @since 3.0
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/translate/AggregateTranslator.html">
/// AggregateTranslator</a>.
pub trait AggregateTranslator: org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator {}

pub struct AggregateTranslator {
	translators: &[org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator],
}

impl org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator for AggregateTranslator {
	/// The first translator to consume code points from the input is the 'winner'.
	/// Execution stops with the number of consumed code points being returned.
	/// {@inheritDoc}
	fn translate(&self, input: &/* Java */ java::lang::CharSequence /**/, index: i32, out: &/* Java */ java::io::Writer /**/) -> i32 {
		for /* final */ translator in self.translators {
			/* final */ let consumed: i32 = translator.translate(input, index, out);
			if consumed != 0 {
				return consumed;
			}
		}
		return 0;
	}
	/// The first translator to consume code points from the input is the 'winner'.
	/// Execution stops with the number of consumed code points being returned.
	/// {@inheritDoc}
	fn translate(&self, input: &/* Java */ java::lang::CharSequence /**/, index: i32, out: &/* Java */ java::io::Writer /**/) -> i32 {
		for /* final */ translator in self.translators {
			/* final */ let consumed: i32 = translator.translate(input, index, out);
			if consumed != 0 {
				return consumed;
			}
		}
		return 0;
	}
	/// The first translator to consume code points from the input is the 'winner'.
	/// Execution stops with the number of consumed code points being returned.
	/// {@inheritDoc}
	fn translate(&self, input: &/* Java */ java::lang::CharSequence /**/, index: i32, out: &/* Java */ java::io::Writer /**/) -> i32 {
		for /* final */ translator in self.translators {
			/* final */ let consumed: i32 = translator.translate(input, index, out);
			if consumed != 0 {
				return consumed;
			}
		}
		return 0;
	}
	/// Helper method to create a merger of this translator with another set of
	/// translators. Useful in customizing the standard functionality.
	/// @param translators CharSequenceTranslator array of translators to merge with this one.
	/// @return CharSequenceTranslator merging this translator with the others.
	fn with(&self, translators: null)nullnull
}

impl org::apache::commons::lang3::text::translate::aggregate_translator::AggregateTranslator for AggregateTranslator {

}

impl AggregateTranslator {
	pub fn new(translators: &[org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator]) -> org::apache::commons::lang3::text::translate::aggregate_translator::AggregateTranslator {
		self.translators = ArrayUtils::clone(translators);
	}
}