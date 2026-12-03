use java::io::IOException;
use java::io::Writer;
use java::util::Arrays;
use java::util::Collections;
use java::util::EnumSet;
use crate::org::apache::commons::lang3::char_utils::CharUtils;

/// Translate XML numeric entities of the form &amp;#[xX]?\d+;? to the specific code point.
/// Note that the semicolon is optional.
/// @since 3.0
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/translate/NumericEntityUnescaper.html">
/// NumericEntityUnescaper</a>.
pub trait NumericEntityUnescaper: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator {
	/// Tests whether the passed in option is currently set.
	/// @param option to check state of.
	/// @return whether the option is set.
	fn is_set(&self, option: &crate::org::apache::commons::lang3::text::translate::numeric_entity_unescaper::OPTION) -> bool;
}

pub struct NumericEntityUnescaper {
	base: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator,
	options: java::util::EnumSet,
}

impl crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator for NumericEntityUnescaper {
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		/* final */ let seq_end: i32 = input.length();
		// Uses -2 to ensure there is something after the &#
		if input.charAt(index) == '&' && index < seq_end - 2 && input.charAt(index + 1) == '#' {
			let mut start: i32 = index + 2;
			let mut is_hex: bool = false;
			/* final */ let first_char: char = input.charAt(start);
			if first_char == 'x' || first_char == 'X' {
				start += 1;
				is_hex = true;
				// Check there's more than just an x after the &#
				if start == seq_end {
					return 0;
				}
			}
			let mut end: i32 = start;
			// Note that this supports character codes without a ; on the end
			while end < seq_end && CharUtils::is_hex(&input.charAt(end)) {
				end += 1;
			}
			/* final */ let semi_next: bool = end != seq_end && input.charAt(end) == ';';
			if !semi_next {
				if self.is_set(crate::org::apache::commons::lang3::text::translate::numeric_entity_unescaper::OPTION::Semicolonrequired) {
					return 0;
				}
				if self.is_set(crate::org::apache::commons::lang3::text::translate::numeric_entity_unescaper::OPTION::Errorifnosemicolon) {
					return Err(IllegalArgumentException::new("Semi-colon required at end of numeric entity"));
				}
			}
			/* final */ let mut entity_value: i32;
			let r0 = 'try0: {
				if is_hex {
					entity_value = Integer::parseInt(&input.subSequence(start, end).toString(), 16);
				} else {
					entity_value = Integer::parseInt(&input.subSequence(start, end).toString(), 10);
				}
				break 'try0 Ok(());
			};
			match r0 {
				Err(nfe) if java::lang::instance_of::<NumberFormatException>(nfe) => {
					return 0;
				},
				Err(_) => {
					return 0;
				},
				Ok(_) => (),
			}
			if entity_value > 0xFFFF {
				/* final */ let chars: [char; _] = Character::toChars(entity_value);
				out.write(chars[0]);
				out.write(chars[1]);
			} else {
				out.write(entity_value);
			}
			return 2 + end - start + (if is_hex { 1 } else { 0 }) + (if semi_next { 1 } else { 0 });
		}
		return 0;
	}
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		/* final */ let seq_end: i32 = input.length();
		// Uses -2 to ensure there is something after the &#
		if input.charAt(index) == '&' && index < seq_end - 2 && input.charAt(index + 1) == '#' {
			let mut start: i32 = index + 2;
			let mut is_hex: bool = false;
			/* final */ let first_char: char = input.charAt(start);
			if first_char == 'x' || first_char == 'X' {
				start += 1;
				is_hex = true;
				// Check there's more than just an x after the &#
				if start == seq_end {
					return 0;
				}
			}
			let mut end: i32 = start;
			// Note that this supports character codes without a ; on the end
			while end < seq_end && CharUtils::is_hex(&input.charAt(end)) {
				end += 1;
			}
			/* final */ let semi_next: bool = end != seq_end && input.charAt(end) == ';';
			if !semi_next {
				if self.is_set(crate::org::apache::commons::lang3::text::translate::numeric_entity_unescaper::OPTION::Semicolonrequired) {
					return 0;
				}
				if self.is_set(crate::org::apache::commons::lang3::text::translate::numeric_entity_unescaper::OPTION::Errorifnosemicolon) {
					return Err(IllegalArgumentException::new("Semi-colon required at end of numeric entity"));
				}
			}
			/* final */ let mut entity_value: i32;
			let r0 = 'try0: {
				if is_hex {
					entity_value = Integer::parseInt(&input.subSequence(start, end).toString(), 16);
				} else {
					entity_value = Integer::parseInt(&input.subSequence(start, end).toString(), 10);
				}
				break 'try0 Ok(());
			};
			match r0 {
				Err(nfe) if java::lang::instance_of::<NumberFormatException>(nfe) => {
					return 0;
				},
				Err(_) => {
					return 0;
				},
				Ok(_) => (),
			}
			if entity_value > 0xFFFF {
				/* final */ let chars: [char; _] = Character::toChars(entity_value);
				out.write(chars[0]);
				out.write(chars[1]);
			} else {
				out.write(entity_value);
			}
			return 2 + end - start + (if is_hex { 1 } else { 0 }) + (if semi_next { 1 } else { 0 });
		}
		return 0;
	}
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		/* final */ let seq_end: i32 = input.length();
		// Uses -2 to ensure there is something after the &#
		if input.charAt(index) == '&' && index < seq_end - 2 && input.charAt(index + 1) == '#' {
			let mut start: i32 = index + 2;
			let mut is_hex: bool = false;
			/* final */ let first_char: char = input.charAt(start);
			if first_char == 'x' || first_char == 'X' {
				start += 1;
				is_hex = true;
				// Check there's more than just an x after the &#
				if start == seq_end {
					return 0;
				}
			}
			let mut end: i32 = start;
			// Note that this supports character codes without a ; on the end
			while end < seq_end && CharUtils::is_hex(&input.charAt(end)) {
				end += 1;
			}
			/* final */ let semi_next: bool = end != seq_end && input.charAt(end) == ';';
			if !semi_next {
				if self.is_set(crate::org::apache::commons::lang3::text::translate::numeric_entity_unescaper::OPTION::Semicolonrequired) {
					return 0;
				}
				if self.is_set(crate::org::apache::commons::lang3::text::translate::numeric_entity_unescaper::OPTION::Errorifnosemicolon) {
					return Err(IllegalArgumentException::new("Semi-colon required at end of numeric entity"));
				}
			}
			/* final */ let mut entity_value: i32;
			let r0 = 'try0: {
				if is_hex {
					entity_value = Integer::parseInt(&input.subSequence(start, end).toString(), 16);
				} else {
					entity_value = Integer::parseInt(&input.subSequence(start, end).toString(), 10);
				}
				break 'try0 Ok(());
			};
			match r0 {
				Err(nfe) if java::lang::instance_of::<NumberFormatException>(nfe) => {
					return 0;
				},
				Err(_) => {
					return 0;
				},
				Ok(_) => (),
			}
			if entity_value > 0xFFFF {
				/* final */ let chars: [char; _] = Character::toChars(entity_value);
				out.write(chars[0]);
				out.write(chars[1]);
			} else {
				out.write(entity_value);
			}
			return 2 + end - start + (if is_hex { 1 } else { 0 }) + (if semi_next { 1 } else { 0 });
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

impl crate::org::apache::commons::lang3::text::translate::numeric_entity_unescaper::NumericEntityUnescaper for NumericEntityUnescaper {
	/// Tests whether the passed in option is currently set.
	/// @param option to check state of.
	/// @return whether the option is set.
	fn is_set(&self, option: &crate::org::apache::commons::lang3::text::translate::numeric_entity_unescaper::OPTION) -> bool { self.options != null && self.options.contains(option) }
}

impl NumericEntityUnescaper {
	pub fn new(options: &[crate::org::apache::commons::lang3::text::translate::numeric_entity_unescaper::OPTION]) -> crate::org::apache::commons::lang3::text::translate::numeric_entity_unescaper::NumericEntityUnescaper {
		let mut self_ = NumericEntityUnescaper {
			base: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator::new(),
			options: null,
		};

		if options.length > 0 {
			self_.options = EnumSet::copyOf(&Arrays::asList(options));
		} else {
			self_.options = EnumSet::copyOf(&Collections::singletonList(crate::org::apache::commons::lang3::text::translate::numeric_entity_unescaper::OPTION::Semicolonrequired));
		}
		self_
	}
}

/// Enumerates NumericEntityUnescaper options for unescaping.
/// @deprecated As of 3.18.0, use Apache Commons Text <a href=
/// "https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/translate/NumericEntityUnescaper.OPTION.html">
/// NumericEntityUnescaper.OPTION</a>.
pub enum OPTION {
	Semicolonrequired,
	Semicolonoptional,
	Errorifnosemicolon
}