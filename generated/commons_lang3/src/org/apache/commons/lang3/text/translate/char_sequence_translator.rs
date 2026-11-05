use java::io::IOException;
use java::io::StringWriter;
use java::io::UncheckedIOException;
use java::io::Writer;
use java::util::Locale;
use java::util::Objects;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;

/// An API for translating text.
/// Its core use is to escape and unescape text. Because escaping and unescaping
/// is completely contextual, the API does not present two separate signatures.
/// @since 3.0
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/translate/CharSequenceTranslator.html">
/// CharSequenceTranslator</a>.
pub struct CharSequenceTranslator;

impl CharSequenceTranslator {
	/// Returns an upper case hexadecimal {@link String} for the given
	/// character.
	/// @param codePoint The code point to convert.
	/// @return An upper case hexadecimal {@link String}.
	pub fn hex(code_point: i32) -> java::lang::String {
		return Integer::toHexString(code_point).toUpperCase(Locale::ENGLISH);
	}

	pub fn new() -> crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator {
		let mut self_ = CharSequenceTranslator;
	// empty
		self_
	}

	/// Helper for non-Writer usage.
	/// @param input CharSequence to be translated.
	/// @return String output of translation.
	pub fn translate(&self, input: &java::lang::CharSequence) -> java::lang::String {
		if input == null {
			unimplemented!();
		}
		let r0 = 'try0: {
			/* final */ let writer: StringWriter = StringWriter::new(input.length() * 2);
			self.translate(input, writer);
			return writer.toString();
			break 'try0 Ok(());
		};
		match r0 {
			Err(ioe) if java::lang::instance_of::<IOException>(ioe) => {
				// this should never ever happen while writing to a StringWriter
				break 'try0 Err(UncheckedIOException::new(ioe));
			},
			Err(_) => (),
			Ok(_) => {
				return writer.toString();
			}
		}
	}

	/// Translate a set of code points, represented by an int index into a CharSequence,
	/// into another set of code points. The number of code points consumed must be returned,
	/// and the only IOExceptions thrown must be from interacting with the Writer so that
	/// the top level API may reliably ignore StringWriter IOExceptions.
	/// @param input CharSequence that is being translated.
	/// @param index int representing the current point of translation.
	/// @param out Writer to translate the text to.
	/// @return int count of code points consumed.
	/// @throws IOException if and only if the Writer produces an IOException.
	pub fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {}

	/// Translate an input onto a Writer. This is intentionally final as its algorithm is
	/// tightly coupled with the abstract method of this class.
	/// @param input CharSequence that is being translated.
	/// @param writer Writer to translate the text to.
	/// @throws IOException if and only if the Writer produces an IOException.
	pub fn translate(&self, input: &java::lang::CharSequence, writer: &java::io::Writer) /* thrown(java.io.IOException) */ {
		Objects::requireNonNull(writer, "writer");
		if input == null {
			return;
		}
		let mut pos: i32 = 0;
		/* final */ let len: i32 = input.length();
		while pos < len {
			/* final */ let consumed: i32 = self.translate(input, pos, writer)?;
			if consumed == 0 {
				// inlined implementation of Character.toChars(Character.codePointAt(input, pos))
				// avoids allocating temp char arrays and duplicate checks
				/* final */ let c1: char = input.charAt(pos);
				writer.write(c1);
				pos += 1;
				if Character::isHighSurrogate(c1) && pos < len {
					/* final */ let c2: char = input.charAt(pos);
					if Character::isLowSurrogate(c2) {
						writer.write(c2);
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

	/// Helper method to create a merger of this translator with another set of
	/// translators. Useful in customizing the standard functionality.
	/// @param translators CharSequenceTranslator array of translators to merge with this one.
	/// @return CharSequenceTranslator merging this translator with the others.
	pub fn with(&self, translators: &[crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator]) -> crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator {
		/* final */ let new_array: [Option<CharSequenceTranslator>; translators.length + 1] = [None; translators.length + 1];
		new_array[0] = self;
		return AggregateTranslator::new(&ArrayUtils::arraycopy(translators, 0, new_array, 1, translators.length));
	}
}

static HEX_DIGITS: &[u16] = &['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F'];