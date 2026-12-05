use crate::org::apache::commons::lang3::text::*;
use java::lang::*;
use java::text::Format;
use java::util::Locale;

/// Format factory.
/// @since 2.4
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/FormatFactory.html"> FormatFactory</a>.
pub trait FormatFactory {
	/// Create or retrieve a format instance.
	/// @param name      The format type name.
	/// @param arguments Arguments used to create the format instance. This allows the {@link FormatFactory} to implement the "format style" concept from
	/// {@link java.text.MessageFormat}.
	/// @param locale    The locale, may be null.
	/// @return The format instance.
	fn get_format(&self, name: &String, arguments: &String, locale: &Locale) -> Format;
}