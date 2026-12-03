use java::io::IOException;
use java::io::Writer;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;

/// Executes a sequence of translators one after the other. Execution ends whenever
/// the first translator consumes code points from the input.
/// @since 3.0
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/translate/AggregateTranslator.html">
/// AggregateTranslator</a>.
pub trait AggregateTranslator: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator {}

pub struct AggregateTranslator {
	base: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator,
	translators: &[crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator],
}

impl crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator for AggregateTranslator {
	/// The first translator to consume code points from the input is the 'winner'.
	/// Execution stops with the number of consumed code points being returned.
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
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
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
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
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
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
	fn with(&self, translators: &[crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator]) -> crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator {
		/* final */ let new_array: [Option<CharSequenceTranslator>; translators.length + 1] = [None; translators.length + 1];
		new_array[0] = self;
		return AggregateTranslator::new(&ArrayUtils::arraycopy(translators, 0, new_array, 1, translators.length));
	}
}

impl crate::org::apache::commons::lang3::text::translate::aggregate_translator::AggregateTranslator for AggregateTranslator {

}

impl AggregateTranslator {
	pub fn new(translators: &[crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator]) -> crate::org::apache::commons::lang3::text::translate::aggregate_translator::AggregateTranslator {
		let mut self_ = AggregateTranslator {
			base: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator::new(),
			translators: null,
		};

		self_.translators = ArrayUtils::clone(translators);
		self_
	}
}