use java::text::ParseException;
use java::text::ParsePosition;
use java::util::Calendar;
use java::util::Date;
use java::util::Locale;
use java::util::TimeZone;

/// DateParser is the "missing" interface for the parsing methods of
/// {@link java.text.DateFormat}. You can obtain an object implementing this
/// interface by using one of the FastDateFormat factory methods.
/// <p>
/// Warning: Since binary compatible methods may be added to this interface in any
/// release, developers are not expected to implement this interface.
/// </p>
/// @since 3.2
pub trait DateParser {
	/// Gets the locale used by this parser.
	/// @return the locale
	fn get_locale(&self) -> /* Java */ java::util::Locale /**/;

	/// Gets the pattern used by this parser.
	/// @return the pattern, {@link java.text.SimpleDateFormat} compatible.
	fn get_pattern(&self) -> String;

	/// Gets the time zone used by this parser.
	/// <p>
	/// The default {@link TimeZone} used to create a {@link Date} when the {@link TimeZone} is not specified by
	/// the format pattern.
	/// </p>
	/// @return the time zone
	fn get_time_zone(&self) -> /* Java */ java::util::TimeZone /**/;

	/// Equivalent to DateFormat.parse(String).
	/// See {@link java.text.DateFormat#parse(String)} for more information.
	/// @param source A {@link String} whose beginning should be parsed.
	/// @return A {@link Date} parsed from the string.
	/// @throws ParseException if the beginning of the specified string cannot be parsed.
	fn parse(&self, source: String) -> /* Java */ java::util::Date /**/;

	/// Equivalent to DateFormat.parse(String, ParsePosition).
	/// See {@link java.text.DateFormat#parse(String, ParsePosition)} for more information.
	/// @param source A {@link String}, part of which should be parsed.
	/// @param pos A {@link ParsePosition} object with index and error index information
	/// as described above.
	/// @return A {@link Date} parsed from the string. In case of error, returns null.
	/// @throws NullPointerException if text or pos is null.
	fn parse(&self, source: String, pos: &/* Java */ java::text::ParsePosition /**/) -> /* Java */ java::util::Date /**/;

	/// Parses a formatted date string according to the format.  Updates the Calendar with parsed fields.
	/// Upon success, the ParsePosition index is updated to indicate how much of the source text was consumed.
	/// Not all source text needs to be consumed.  Upon parse failure, ParsePosition error index is updated to
	/// the offset of the source text which does not match the supplied format.
	/// @param source The text to parse.
	/// @param pos On input, the position in the source to start parsing, on output, updated position.
	/// @param calendar The calendar into which to set parsed fields.
	/// @return true, if source has been parsed (pos parsePosition is updated); otherwise false (and pos errorIndex is updated)
	/// @throws IllegalArgumentException when Calendar has been set to be not lenient, and a parsed field is
	/// out of range.
	/// @since 3.5
	fn parse(&self, source: String, pos: &/* Java */ java::text::ParsePosition /**/, calendar: &/* Java */ java::util::Calendar /**/) -> bool;

	/// Parses text from a string to produce a Date.
	/// @param source A {@link String} whose beginning should be parsed.
	/// @return a {@link java.util.Date} object.
	/// @throws ParseException if the beginning of the specified string cannot be parsed.
	/// @see java.text.DateFormat#parseObject(String)
	fn parse_object(&self, source: String) -> ();

	/// Parses a date/time string according to the given parse position.
	/// @param source A {@link String} whose beginning should be parsed.
	/// @param pos the parse position.
	/// @return a {@link java.util.Date} object.
	/// @see java.text.DateFormat#parseObject(String, ParsePosition)
	fn parse_object(&self, source: String, pos: &/* Java */ java::text::ParsePosition /**/) -> ();
}