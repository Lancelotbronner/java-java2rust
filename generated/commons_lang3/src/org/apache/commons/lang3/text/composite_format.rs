use java::text::FieldPosition;
use java::text::Format;
use java::text::ParseException;
use java::text::ParsePosition;

/// Formats using one formatter and parses using a different formatter. An
/// example of use for this would be a webapp where data is taken in one way and
/// stored in a database another way.
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/CompositeFormat.html">
/// CompositeFormat</a>.
pub struct CompositeFormat {
	parser: /* Java */ java::text::Format /**/,
	formatter: /* Java */ java::text::Format /**/,
}

impl CompositeFormat {
	static serialVersionUID: i64 = -4329119827877627683;

	pub fn new(parser: &/* Java */ java::text::Format /**/, formatter: &/* Java */ java::text::Format /**/) -> org::apache::commons::lang3::text::composite_format::CompositeFormat {
		self.parser = parser;
		self.formatter = formatter;
	}

	/// Uses the formatter Format instance.
	/// @param obj the object to format
	/// @param toAppendTo the {@link StringBuffer} to append to
	/// @param pos the FieldPosition to use (or ignore).
	/// @return {@code toAppendTo}
	/// @see Format#format(Object, StringBuffer, FieldPosition)
	pub fn format(&self, obj: (), to_append_to: &/* Java */ java::lang::StringBuffer /**/, pos: &/* Java */ java::text::FieldPosition /**/) -> /* Java */ java::lang::StringBuffer /**/ {
		return self.formatter.format(obj, to_append_to, pos);
	}

	/// Provides access to the parser Format implementation.
	/// @return formatter Format implementation
	pub fn get_formatter(&self) -> /* Java */ java::text::Format /**/ {
		return self.formatter;
	}

	/// Provides access to the parser Format implementation.
	/// @return parser Format implementation
	pub fn get_parser(&self) -> /* Java */ java::text::Format /**/ {
		return self.parser;
	}

	/// Uses the parser Format instance.
	/// @param source the String source
	/// @param pos the ParsePosition containing the position to parse from, will
	/// be updated according to parsing success (index) or failure
	/// (error index)
	/// @return the parsed Object
	/// @see Format#parseObject(String, ParsePosition)
	pub fn parse_object(&self, source: String, pos: &/* Java */ java::text::ParsePosition /**/) -> () {
		return self.parser.parseObject(source, pos);
	}

	/// Utility method to parse and then reformat a String.
	/// @param input String to reformat
	/// @return A reformatted String
	/// @throws ParseException thrown by parseObject(String) call
	pub fn reformat(&self, input: String) -> String {
		return self.format(&self.parseObject(input));
	}
}

impl /* Java */ java::io::Serializable /**/ for CompositeFormat {}

impl /* Java */ java::lang::Cloneable /**/ for CompositeFormat {}