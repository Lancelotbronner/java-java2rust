use java::text::Format;
use java::text::MessageFormat;
use java::text::ParsePosition;
use java::util::ArrayList;
use java::util::Collection;
use java::util::Locale;
use java::util::Map;
use java::util::Objects;
use crate::org::apache::commons::lang3::locale_utils::LocaleUtils;
use crate::org::apache::commons::lang3::string_utils::StringUtils;
use crate::org::apache::commons::lang3::validate::Validate;

/// Extends {@link java.text.MessageFormat} to allow pluggable/additional formatting
/// options for embedded format elements.  Client code should specify a registry
/// of {@link FormatFactory} instances associated with {@link String}
/// format names.  This registry will be consulted when the format elements are
/// parsed from the message pattern.  In this way custom patterns can be specified,
/// and the formats supported by {@link java.text.MessageFormat} can be overridden
/// at the format and/or format style level (see MessageFormat).  A "format element"
/// embedded in the message pattern is specified (<strong>()?</strong> signifies optionality):<br>
/// <code>{</code><em>argument-number</em><strong>(</strong>{@code ,}<em>format-name</em><b>
/// (</b>{@code ,}<em>format-style</em><strong>)?)?</strong><code>}</code>
/// <p>
/// <em>format-name</em> and <em>format-style</em> values are trimmed of surrounding whitespace
/// in the manner of {@link java.text.MessageFormat}.  If <em>format-name</em> denotes
/// {@code FormatFactory formatFactoryInstance} in {@code registry}, a {@link Format}
/// matching <em>format-name</em> and <em>format-style</em> is requested from
/// {@code formatFactoryInstance}.  If this is successful, the {@link Format}
/// found is used for this format element.
/// </p>
/// <p><strong>NOTICE:</strong> The various subformat mutator methods are considered unnecessary; they exist on the parent
/// class to allow the type of customization which it is the job of this class to provide in
/// a configurable fashion.  These methods have thus been disabled and will throw
/// {@link UnsupportedOperationException} if called.
/// </p>
/// <p>Limitations inherited from {@link java.text.MessageFormat}:</p>
/// <ul>
/// <li>When using "choice" subformats, support for nested formatting instructions is limited
/// to that provided by the base class.</li>
/// <li>Thread-safety of {@link Format}s, including {@link MessageFormat} and thus
/// {@link ExtendedMessageFormat}, is not guaranteed.</li>
/// </ul>
/// @since 2.4
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/ExtendedMessageFormat.html">
/// ExtendedMessageFormat</a>.
pub struct ExtendedMessageFormat {
	base: java::text::MessageFormat,
	to_pattern: java::lang::String,
	registry: java::util::Map,
}

impl ExtendedMessageFormat {
	const serialVersionUID: i64 = -2362048321261811743;

	const EMPTY_PATTERN: java::lang::String = crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;

	const START_FMT: u16 = ',';

	const END_FE: u16 = '}';

	const START_FE: u16 = '{';

	const QUOTE: u16 = '\'';

	pub fn new(pattern: &java::lang::String) -> crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat {
		let mut self_ = ExtendedMessageFormat::new(pattern, &Locale::getDefault());
		self_
	}

	pub fn new(pattern: &java::lang::String, locale: &java::util::Locale) -> crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat {
		let mut self_ = ExtendedMessageFormat::new(pattern, locale, null);
		self_
	}

	pub fn new(pattern: &java::lang::String, locale: &java::util::Locale, registry: &java::util::Map) /* thrown(java.lang.IllegalArgumentException) */ -> crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat {
		let mut self_ = ExtendedMessageFormat {
			base: MessageFormat::new(crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::EMPTY_PATTERN),
			to_pattern: null,
			registry: null,
		};

		self_.setLocale(&LocaleUtils::to_locale(locale));
		self_.registry = registry;
		self_.apply_pattern(pattern)?;
		self_
	}

	pub fn new(pattern: &java::lang::String, registry: &java::util::Map) -> crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat {
		let mut self_ = ExtendedMessageFormat::new(pattern, &Locale::getDefault(), registry);
		self_
	}

	/// Consume a quoted string, adding it to {@code appendTo} if
	/// specified.
	/// @param pattern pattern to parse
	/// @param pos current parse position
	/// @param appendTo optional StringBuilder to append
	/// @return {@code appendTo}
	fn append_quoted_string(&self, pattern: &java::lang::String, pos: &java::text::ParsePosition, append_to: &java::lang::StringBuilder) -> java::lang::StringBuilder {
		assert!(pattern.toCharArray()[pos.getIndex()] == crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::QUOTE, "Quoted string must start with quote character");
		// handle quote character at the beginning of the string
		if append_to != null {
			append_to.append(crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::QUOTE);
		}
		self.next(pos);
		/* final */ let start: i32 = pos.getIndex();
		/* final */ let c: [char; _] = pattern.toCharArray();
		for i in pos.getIndex()..pattern.length() {
			if c[pos.getIndex()] == crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::QUOTE {
				self.next(pos);
				return if append_to == null { null } else { append_to.append(c, start, pos.getIndex() - start) };
			}
			self.next(pos);
		}
		return Err(IllegalArgumentException::new("Unterminated quoted string at position " + start));
	}

	/// Apply the specified pattern.
	/// @param pattern String
	pub fn apply_pattern(&mut self, pattern: &java::lang::String) /* thrown(java.lang.IllegalArgumentException) */ {
		if self.registry == null {
			self.base.applyPattern(pattern)?;
			self.to_pattern = self.base.toPattern();
			return;
		}
		/* final */ let found_formats: ArrayList = ArrayList::new();
		/* final */ let found_descriptions: ArrayList = ArrayList::new();
		/* final */ let strip_custom: StringBuilder = StringBuilder::new(&pattern.length());
		/* final */ let pos: ParsePosition = ParsePosition::new(0);
		/* final */ let c: [char; _] = pattern.toCharArray();
		let mut fmt_count: i32 = 0;
		while pos.getIndex() < pattern.length() {
			match c[pos.getIndex()] {
				crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::QUOTE => {
					self.append_quoted_string(pattern, pos, strip_custom)?;
				},
				crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::START_FE => {
					fmt_count += 1;
					self.seek_non_ws(pattern, pos);
					/* final */ let start: i32 = pos.getIndex();
					/* final */ let index: i32 = self.read_argument_index(pattern, &self.next(pos))?;
					strip_custom.append(crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::START_FE).append(index);
					self.seek_non_ws(pattern, pos);
					let mut format: Format = null;
					let mut format_description: String = null;
					if c[pos.getIndex()] == crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::START_FMT {
						format_description = self.parse_format_description(pattern, &self.next(pos))?;
						format = self.get_format(format_description);
						if format == null {
							strip_custom.append(crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::START_FMT).append(format_description);
						}
					}
					found_formats.add(format);
					found_descriptions.add(if format == null { null } else { format_description });
					Validate::is_true(found_formats.size() == fmt_count)?;
					Validate::is_true(found_descriptions.size() == fmt_count)?;
					if c[pos.getIndex()] != crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::END_FE {
						return Err(IllegalArgumentException::new("Unreadable format element at position " + start));
					}
				},
				// falls-through
				_ => {
					strip_custom.append(c[pos.getIndex()]);
					self.next(pos);
				}
			}
		}
		self.base.applyPattern(&strip_custom.toString())?;
		self.to_pattern = self.insert_formats(&self.base.toPattern(), found_descriptions);
		if self.contains_elements(found_formats) {
			/* final */ let orig_formats: [Format; _] = self.getFormats();
			// only loop over what we know we have, as MessageFormat on Java 1.3
			// seems to provide an extra format element:
			let mut i: i32 = 0;
			for /* final */ f in found_formats {
				if f != null {
					orig_formats[i] = f;
				}
				i += 1;
			}
			self.base.setFormats(orig_formats)?;
		}
	}

	/// Learn whether the specified Collection contains non-null elements.
	/// @param coll to check
	/// @return {@code true} if some Object was found, {@code false} otherwise.
	fn contains_elements(&self, coll: &java::util::Collection) -> bool {
		if coll == null || coll.isEmpty() {
			return false;
		}
		return coll.stream().anyMatch(Objects::nonNull);
	}

	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if self == obj {
			return true;
		}
		if !self.base.equals(obj) {
			return false;
		}
		if !(java::lang::instance_of::<ExtendedMessageFormat>(obj)) {
			return false;
		}
		/* final */ let other: ExtendedMessageFormat = obj as ExtendedMessageFormat;
		return Objects::equals(self.registry, other.registry) && Objects::equals(self.to_pattern, other.toPattern);
	}

	/// Gets a custom format from a format description.
	/// @param desc String
	/// @return Format
	fn get_format(&self, desc: &java::lang::String) -> java::text::Format {
		if self.registry != null {
			let mut name: String = desc;
			let mut args: String = null;
			/* final */ let i: i32 = desc.indexOf(crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::START_FMT);
			if i > 0 {
				name = desc.substring(0, i).trim();
				args = desc.substring(i + 1).trim();
			}
			/* final */ let factory: FormatFactory = self.registry.get(name);
			if factory != null {
				return factory.get_format(name, args, &self.getLocale());
			}
		}
		unimplemented!();
	}

	/// Consume quoted string only
	/// @param pattern pattern to parse
	/// @param pos current parse position
	fn get_quoted_string(&self, pattern: &java::lang::String, pos: &java::text::ParsePosition) /* thrown(java.lang.IllegalArgumentException) */ {
		self.append_quoted_string(pattern, pos, null)?;
	}

	pub fn hash_code(&self) -> i32 {
		/* final */ let prime: i32 = 31;
		/* final */ let result: i32 = self.base.hashCode();
		return prime * result + Objects::hash(self.registry, self.to_pattern);
	}

	/// Insert formats back into the pattern for toPattern() support.
	/// @param pattern source
	/// @param customPatterns The custom patterns to re-insert, if any
	/// @return full pattern
	fn insert_formats(&self, pattern: &java::lang::String, custom_patterns: &java::util::ArrayList) -> java::lang::String {
		if !self.contains_elements(custom_patterns) {
			return pattern;
		}
		/* final */ let sb: StringBuilder = StringBuilder::new(pattern.length() * 2);
		/* final */ let pos: ParsePosition = ParsePosition::new(0);
		let mut fe: i32 = -1;
		let mut depth: i32 = 0;
		while pos.getIndex() < pattern.length() {
			/* final */ let c: char = pattern.charAt(&pos.getIndex());
			match c {
				crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::QUOTE => {
					self.append_quoted_string(pattern, pos, sb)?;
				},
				crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::START_FE => {
					depth += 1;
					sb.append(crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::START_FE).append(&self.read_argument_index(pattern, &self.next(pos))?);
					// do not look for custom patterns when they are embedded, e.g. in a choice
					if depth == 1 {
						fe += 1;
						/* final */ let custom_pattern: String = custom_patterns.get(fe);
						if custom_pattern != null {
							sb.append(crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::START_FMT).append(custom_pattern);
						}
					}
				},
				crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::END_FE => depth -= 1,
				// falls-through
				_ => {
					sb.append(c);
					self.next(pos);
				}
			}
		}
		return sb.toString();
	}

	/// Convenience method to advance parse position by 1
	/// @param pos ParsePosition
	/// @return {@code pos}
	fn next(&self, pos: &java::text::ParsePosition) -> java::text::ParsePosition {
		pos.setIndex(pos.getIndex() + 1);
		return pos;
	}

	/// Parse the format component of a format element.
	/// @param pattern string to parse
	/// @param pos current parse position
	/// @return Format description String
	fn parse_format_description(&self, pattern: &java::lang::String, pos: &java::text::ParsePosition) -> java::lang::String {
		/* final */ let start: i32 = pos.getIndex();
		self.seek_non_ws(pattern, pos);
		/* final */ let text: i32 = pos.getIndex();
		let mut depth: i32 = 1;
		{
			while pos.getIndex() < pattern.length() {
				match pattern.charAt(&pos.getIndex()) {
					crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::START_FE => {
						depth += 1;
					},
					crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::END_FE => {
						depth -= 1;
						if depth == 0 {
							return pattern.substring(text, &pos.getIndex());
						}
					},
					crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::QUOTE => {
						self.get_quoted_string(pattern, pos)?;
					},
					_ => {
					}
				}
				self.next(pos);
			}
		}
		return Err(IllegalArgumentException::new("Unterminated format element at position " + start));
	}

	/// Reads the argument index from the current format element
	/// @param pattern pattern to parse
	/// @param pos current parse position
	/// @return argument index
	fn read_argument_index(&self, pattern: &java::lang::String, pos: &java::text::ParsePosition) -> i32 {
		/* final */ let start: i32 = pos.getIndex();
		self.seek_non_ws(pattern, pos);
		/* final */ let result: StringBuilder = StringBuilder::new();
		let mut error: bool = false;
		{
			while !error && pos.getIndex() < pattern.length() {
				let mut c: char = pattern.charAt(&pos.getIndex());
				if Character::isWhitespace(c) {
					self.seek_non_ws(pattern, pos);
					c = pattern.charAt(&pos.getIndex());
					if c != crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::START_FMT && c != crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::END_FE {
						error = true;
						continue;
					}
				}
				if (c == crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::START_FMT || c == crate::org::apache::commons::lang3::text::extended_message_format::ExtendedMessageFormat::END_FE) && result.length() > 0 {
					let r0 = 'try0: {
						return Integer::parseInt(&result.toString());
						break 'try0 Ok(());
					};
					match r0 {
						Err(ignored) if java::lang::instance_of::<NumberFormatException>(ignored) => {// we've already ensured only digits, so unless something
						// outlandishly large was specified we should be okay.
						},
						Err(_) => (),
						Ok(_) => {
							return Integer::parseInt(&result.toString());
						}
					}
				}
				error = !Character::isDigit(c);
				result.append(c);
				self.next(pos);
			}
		}
		if error {
			break 'try0 Err(IllegalArgumentException::new("Invalid format argument index at position " + start + ": " + pattern.substring(start, &pos.getIndex())));
		}
		return Err(IllegalArgumentException::new("Unterminated format element at position " + start));
	}

	/// Consume whitespace from the current parse position.
	/// @param pattern String to read
	/// @param pos current position
	fn seek_non_ws(&self, pattern: &java::lang::String, pos: &java::text::ParsePosition) {
		let mut len: i32;
		/* final */ let buffer: [char; _] = pattern.toCharArray();
		loop {
			len = StrMatcher::split_matcher().is_match(buffer, &pos.getIndex());
			pos.setIndex(pos.getIndex() + len);
			if !(len > 0 && pos.getIndex() < pattern.length()) {
				break;
			}
		}
	}

	/// Throws UnsupportedOperationException - see class Javadoc for details.
	/// @param formatElementIndex format element index
	/// @param newFormat the new format
	/// @throws UnsupportedOperationException always thrown since this isn't supported by ExtendMessageFormat
	pub fn set_format(&self, format_element_index: i32, new_format: &java::text::Format) /* thrown(java.lang.UnsupportedOperationException) */ {
		return Err(UnsupportedOperationException::new());
	}

	/// Throws UnsupportedOperationException - see class Javadoc for details.
	/// @param argumentIndex argument index
	/// @param newFormat the new format
	/// @throws UnsupportedOperationException always thrown since this isn't supported by ExtendMessageFormat
	pub fn set_format_by_argument_index(&self, argument_index: i32, new_format: &java::text::Format) /* thrown(java.lang.UnsupportedOperationException) */ {
		return Err(UnsupportedOperationException::new());
	}

	/// Throws UnsupportedOperationException - see class Javadoc for details.
	/// @param newFormats new formats
	/// @throws UnsupportedOperationException always thrown since this isn't supported by ExtendMessageFormat
	pub fn set_formats(&self, new_formats: &[java::text::Format]) /* thrown(java.lang.UnsupportedOperationException) */ {
		return Err(UnsupportedOperationException::new());
	}

	/// Throws UnsupportedOperationException - see class Javadoc for details.
	/// @param newFormats new formats
	/// @throws UnsupportedOperationException always thrown since this isn't supported by ExtendMessageFormat
	pub fn set_formats_by_argument_index(&self, new_formats: &[java::text::Format]) /* thrown(java.lang.UnsupportedOperationException) */ {
		return Err(UnsupportedOperationException::new());
	}

	/// {@inheritDoc}
	pub fn to_pattern(&self) -> java::lang::String {
		return self.to_pattern;
	}
}

impl java::io::Serializable for ExtendedMessageFormat {}

impl java::lang::Cloneable for ExtendedMessageFormat {}