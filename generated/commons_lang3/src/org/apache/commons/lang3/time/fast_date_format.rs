use java::text::DateFormat;
use java::text::FieldPosition;
use java::text::Format;
use java::text::ParseException;
use java::text::ParsePosition;
use java::text::SimpleDateFormat;
use java::util::Calendar;
use java::util::Date;
use java::util::GregorianCalendar;
use java::util::Locale;
use java::util::TimeZone;

/// FastDateFormat is a fast and thread-safe version of {@link java.text.SimpleDateFormat}.
/// <p>
/// To obtain an instance of FastDateFormat, use one of the static factory methods: {@link #getInstance(String, TimeZone, Locale)},
/// {@link #getDateInstance(int, TimeZone, Locale)}, {@link #getTimeInstance(int, TimeZone, Locale)}, or {@link #getDateTimeInstance(int, int, TimeZone, Locale)}
/// </p>
/// <p>
/// Since FastDateFormat is thread safe, you can use a static member instance:
/// </p>
/// {@code
/// private static final FastDateFormat DATE_FORMATTER = FastDateFormat.getDateTimeInstance(FastDateFormat.LONG, FastDateFormat.SHORT);
/// }
/// <p>
/// This class can be used as a direct replacement to {@link SimpleDateFormat} in most formatting and parsing situations. This class is especially useful in
/// multi-threaded server environments. {@link SimpleDateFormat} is not thread-safe in any JDK version, nor will it be as Sun have closed the bug/RFE.
/// </p>
/// <p>
/// All patterns are compatible with SimpleDateFormat (except time zones and some year patterns - see below).
/// </p>
/// <p>
/// Since 3.2, FastDateFormat supports parsing as well as printing.
/// </p>
/// <p>
/// Java 1.4 introduced a new pattern letter, {@code 'Z'}, to represent time zones in RFC822 format (for example, {@code +0800} or {@code -1100}). This pattern letter can
/// be used here (on all JDK versions).
/// </p>
/// <p>
/// In addition, the pattern {@code 'ZZ'} has been made to represent ISO 8601 extended format time zones (for example, {@code +08:00} or {@code -11:00}). This introduces
/// a minor incompatibility with Java 1.4, but at a gain of useful functionality.
/// </p>
/// <p>
/// Javadoc cites for the year pattern: <i>For formatting, if the number of pattern letters is 2, the year is truncated to 2 digits; otherwise it is interpreted
/// as a number.</i> Starting with Java 1.7 a pattern of 'Y' or 'YYY' will be formatted as '2003', while it was '03' in former Java versions. FastDateFormat
/// implements the behavior of Java 7.
/// </p>
/// @since 2.0
pub struct FastDateFormat {
	printer: org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter,
	parser: org::apache::commons::lang3::time::fast_date_parser::FastDateParser,
}

impl FastDateFormat {
	static serialVersionUID: i64 = 2;

	pub static FULL: i32 = DateFormat::FULL;

	pub static LONG: i32 = DateFormat::LONG;

	pub static MEDIUM: i32 = DateFormat::MEDIUM;

	pub static SHORT: i32 = DateFormat::SHORT;

	static CACHE: org::apache::commons::lang3::time::abstract_format_cache::AbstractFormatCache = Anon::new();

	/// Clears the cache.
	fn clear() {
		AbstractFormatCache::clear();
		self.CACHE.clear_instance();
	}

	/// Gets a date formatter instance using the specified style in the default time zone and locale.
	/// @param style date style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @return a localized standard date formatter.
	/// @throws IllegalArgumentException if the Locale has no date pattern defined.
	/// @since 2.1
	pub fn get_date_instance(style: i32) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_date_instance(style, null, null);
	}

	/// Gets a date formatter instance using the specified style and locale in the default time zone.
	/// @param style  date style: {@link #FULL}, LO{@link #FULL},{@link #MEDIUM}, or {@link #SHORT}.
	/// @param locale optional locale, overrides system locale.
	/// @return a localized standard date formatter.
	/// @throws IllegalArgumentException if the Locale has no date pattern defined.
	/// @since 2.1
	pub fn get_date_instance(style: i32, locale: &/* Java */ java::util::Locale /**/) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_date_instance(style, null, locale);
	}

	/// Gets a date formatter instance using the specified style and time zone in the default locale.
	/// @param style    date style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @param timeZone optional time zone, overrides time zone of formatted date.
	/// @return a localized standard date formatter.
	/// @throws IllegalArgumentException if the Locale has no date pattern defined.
	/// @since 2.1
	pub fn get_date_instance(style: i32, time_zone: &/* Java */ java::util::TimeZone /**/) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_date_instance(style, time_zone, null);
	}

	/// Gets a date formatter instance using the specified style, time zone and locale.
	/// @param style    date style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @param timeZone optional time zone, overrides time zone of formatted date.
	/// @param locale   optional locale, overrides system locale.
	/// @return a localized standard date formatter.
	/// @throws IllegalArgumentException if the Locale has no date pattern defined.
	pub fn get_date_instance(style: i32, time_zone: &/* Java */ java::util::TimeZone /**/, locale: &/* Java */ java::util::Locale /**/) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_date_instance(style, time_zone, locale);
	}

	/// Gets a date/time formatter instance using the specified style in the default time zone and locale.
	/// @param dateStyle date style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @param timeStyle time style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @return a localized standard date/time formatter.
	/// @throws IllegalArgumentException if the Locale has no date/time pattern defined.
	/// @since 2.1
	pub fn get_date_time_instance(date_style: i32, time_style: i32) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_date_time_instance(date_style, time_style, null, null);
	}

	/// Gets a date/time formatter instance using the specified style and locale in the default time zone.
	/// @param dateStyle date style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @param timeStyle time style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @param locale    optional locale, overrides system locale.
	/// @return a localized standard date/time formatter.
	/// @throws IllegalArgumentException if the Locale has no date/time pattern defined.
	/// @since 2.1
	pub fn get_date_time_instance(date_style: i32, time_style: i32, locale: &/* Java */ java::util::Locale /**/) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_date_time_instance(date_style, time_style, null, locale);
	}

	/// Gets a date/time formatter instance using the specified style and time zone in the default locale.
	/// @param dateStyle date style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @param timeStyle time style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @param timeZone  optional time zone, overrides time zone of formatted date.
	/// @return a localized standard date/time formatter.
	/// @throws IllegalArgumentException if the Locale has no date/time pattern defined.
	/// @since 2.1
	pub fn get_date_time_instance(date_style: i32, time_style: i32, time_zone: &/* Java */ java::util::TimeZone /**/) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return org::apache::commons::lang3::time::fast_date_format::FastDateFormat::get_date_time_instance(date_style, time_style, time_zone, null);
	}

	/// Gets a date/time formatter instance using the specified style, time zone and locale.
	/// @param dateStyle date style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @param timeStyle time style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @param timeZone  optional time zone, overrides time zone of formatted date.
	/// @param locale    optional locale, overrides system locale.
	/// @return a localized standard date/time formatter.
	/// @throws IllegalArgumentException if the Locale has no date/time pattern defined.
	pub fn get_date_time_instance(date_style: i32, time_style: i32, time_zone: &/* Java */ java::util::TimeZone /**/, locale: &/* Java */ java::util::Locale /**/) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_date_time_instance(date_style, time_style, time_zone, locale);
	}

	/// Gets a formatter instance using the default pattern in the default locale.
	/// @return a date/time formatter.
	pub fn get_instance() -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_instance();
	}

	/// Gets a formatter instance using the specified pattern in the default locale and time zone.
	/// @param pattern {@link java.text.SimpleDateFormat} compatible pattern.
	/// @return a pattern based date/time formatter.
	/// @throws IllegalArgumentException if pattern is invalid.
	pub fn get_instance(pattern: String) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_instance(pattern, null, null);
	}

	/// Gets a formatter instance using the specified pattern and locale using the default time zone.
	/// @param pattern {@link java.text.SimpleDateFormat} compatible pattern.
	/// @param locale  optional locale, overrides system locale.
	/// @return a pattern based date/time formatter.
	/// @throws IllegalArgumentException if pattern is invalid.
	pub fn get_instance(pattern: String, locale: &/* Java */ java::util::Locale /**/) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_instance(pattern, null, locale);
	}

	/// Gets a formatter instance using the specified pattern and time zone.
	/// @param pattern  {@link java.text.SimpleDateFormat} compatible pattern.
	/// @param timeZone optional time zone, overrides time zone of formatted date.
	/// @return a pattern based date/time formatter.
	/// @throws IllegalArgumentException if pattern is invalid.
	pub fn get_instance(pattern: String, time_zone: &/* Java */ java::util::TimeZone /**/) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_instance(pattern, time_zone, null);
	}

	/// Gets a formatter instance using the specified pattern, time zone and locale.
	/// @param pattern  {@link java.text.SimpleDateFormat} compatible pattern.
	/// @param timeZone optional time zone, overrides time zone of formatted date.
	/// @param locale   optional locale, overrides system locale.
	/// @return a pattern based date/time formatter.
	/// @throws IllegalArgumentException if pattern is invalid or {@code null}.
	pub fn get_instance(pattern: String, time_zone: &/* Java */ java::util::TimeZone /**/, locale: &/* Java */ java::util::Locale /**/) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_instance(pattern, time_zone, locale);
	}

	/// Gets a time formatter instance using the specified style in the default time zone and locale.
	/// @param style time style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @return a localized standard time formatter.
	/// @throws IllegalArgumentException if the Locale has no time pattern defined.
	/// @since 2.1
	pub fn get_time_instance(style: i32) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_time_instance(style, null, null);
	}

	/// Gets a time formatter instance using the specified style and locale in the default time zone.
	/// @param style  time style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @param locale optional locale, overrides system locale.
	/// @return a localized standard time formatter.
	/// @throws IllegalArgumentException if the Locale has no time pattern defined.
	/// @since 2.1
	pub fn get_time_instance(style: i32, locale: &/* Java */ java::util::Locale /**/) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_time_instance(style, null, locale);
	}

	/// Gets a time formatter instance using the specified style and time zone in the default locale.
	/// @param style    time style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @param timeZone optional time zone, overrides time zone of formatted time.
	/// @return a localized standard time formatter.
	/// @throws IllegalArgumentException if the Locale has no time pattern defined.
	/// @since 2.1
	pub fn get_time_instance(style: i32, time_zone: &/* Java */ java::util::TimeZone /**/) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_time_instance(style, time_zone, null);
	}

	/// Gets a time formatter instance using the specified style, time zone and locale.
	/// @param style    time style: {@link #FULL}, {@link #LONG}, {@link #MEDIUM}, or {@link #SHORT}.
	/// @param timeZone optional time zone, overrides time zone of formatted time.
	/// @param locale   optional locale, overrides system locale.
	/// @return a localized standard time formatter.
	/// @throws IllegalArgumentException if the Locale has no time pattern defined.
	pub fn get_time_instance(style: i32, time_zone: &/* Java */ java::util::TimeZone /**/, locale: &/* Java */ java::util::Locale /**/) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		return self.CACHE.get_time_instance(style, time_zone, locale);
	}

	fn new(pattern: String, time_zone: &/* Java */ java::util::TimeZone /**/, locale: &/* Java */ java::util::Locale /**/) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		this(pattern, time_zone, locale, null);
	}

	fn new(pattern: String, time_zone: &/* Java */ java::util::TimeZone /**/, locale: &/* Java */ java::util::Locale /**/, century_start: &/* Java */ java::util::Date /**/) -> org::apache::commons::lang3::time::fast_date_format::FastDateFormat {
		self.printer = FastDatePrinter::new(pattern, time_zone, locale);
		self.parser = FastDateParser::new(pattern, time_zone, locale, century_start);
	}

	// Constructor
	/// Performs the formatting by applying the rules to the specified calendar.
	/// @param calendar the calendar to format.
	/// @param buf      the buffer to format into.
	/// @return the specified string buffer.
	/// @deprecated Use {@link #format(Calendar, Appendable)}
	fn apply_rules(&self, calendar: &/* Java */ java::util::Calendar /**/, buf: &/* Java */ java::lang::StringBuffer /**/) -> /* Java */ java::lang::StringBuffer /**/ {
		return self.printer.format(calendar, buf);
	}

	// Basics
	/// Compares two objects for equality.
	/// @param obj the object to compare to.
	/// @return {@code true} if equal.
	pub fn equals(&self, obj: ()) -> bool {
		if !(obj instanceof FastDateFormat) {
			return false;
		}
		/* final */ let other: FastDateFormat = obj as FastDateFormat;
		// no need to check parser, as it has same invariants as printer
		return self.printer.equals(other.printer);
	}

	/// Formats a {@link Calendar} object.
	/// @param calendar the calendar to format.
	/// @return the formatted string.
	pub fn format(&self, calendar: &/* Java */ java::util::Calendar /**/) -> String {
		return self.printer.format(calendar);
	}

	/// Formats a {@link Calendar} object into the supplied {@link StringBuffer}.
	/// @param calendar the calendar to format.
	/// @param buf      the buffer to format into.
	/// @return the specified string buffer.
	/// @since 3.5
	pub fn format<B: /* Java */ java::lang::Appendable /**/>(&self, calendar: &/* Java */ java::util::Calendar /**/, buf: B) -> B {
		return self.printer.format(calendar, buf);
	}

	/// Formats a {@link Calendar} object into the supplied {@link StringBuffer}.
	/// @param calendar the calendar to format.
	/// @param buf      the buffer to format into.
	/// @return the specified string buffer.
	/// @deprecated Use {{@link #format(Calendar, Appendable)}.
	pub fn format(&self, calendar: &/* Java */ java::util::Calendar /**/, buf: &/* Java */ java::lang::StringBuffer /**/) -> /* Java */ java::lang::StringBuffer /**/ {
		return self.printer.format(calendar, buf);
	}

	/// Formats a {@link Date} object using a {@link GregorianCalendar}.
	/// @param date the date to format.
	/// @return the formatted string.
	pub fn format(&self, date: &/* Java */ java::util::Date /**/) -> String {
		return self.printer.format(date);
	}

	/// Formats a {@link Date} object into the supplied {@link StringBuffer} using a {@link GregorianCalendar}.
	/// @param date the date to format.
	/// @param buf  the buffer to format into.
	/// @return the specified string buffer.
	/// @since 3.5
	pub fn format<B: /* Java */ java::lang::Appendable /**/>(&self, date: &/* Java */ java::util::Date /**/, buf: B) -> B {
		return self.printer.format(date, buf);
	}

	/// Formats a {@link Date} object into the supplied {@link StringBuffer} using a {@link GregorianCalendar}.
	/// @param date the date to format.
	/// @param buf  the buffer to format into.
	/// @return the specified string buffer.
	/// @deprecated Use {{@link #format(Date, Appendable)}.
	pub fn format(&self, date: &/* Java */ java::util::Date /**/, buf: &/* Java */ java::lang::StringBuffer /**/) -> /* Java */ java::lang::StringBuffer /**/ {
		return self.printer.format(date, buf);
	}

	/// Formats a millisecond {@code long} value.
	/// @param millis the millisecond value to format.
	/// @return the formatted string.
	/// @since 2.1
	pub fn format(&self, millis: i64) -> String {
		return self.printer.format(millis);
	}

	/// Formats a millisecond {@code long} value into the supplied {@link StringBuffer}.
	/// @param millis the millisecond value to format.
	/// @param buf    the buffer to format into.
	/// @return the specified string buffer.
	/// @since 3.5
	pub fn format<B: /* Java */ java::lang::Appendable /**/>(&self, millis: i64, buf: B) -> B {
		return self.printer.format(millis, buf);
	}

	/// Formats a millisecond {@code long} value into the supplied {@link StringBuffer}.
	/// @param millis the millisecond value to format.
	/// @param buf    the buffer to format into.
	/// @return the specified string buffer.
	/// @since 2.1
	/// @deprecated Use {{@link #format(long, Appendable)}.
	pub fn format(&self, millis: i64, buf: &/* Java */ java::lang::StringBuffer /**/) -> /* Java */ java::lang::StringBuffer /**/ {
		return self.printer.format(millis, buf);
	}

	/// Formats a {@link Date}, {@link Calendar} or {@link Long} (milliseconds) object. This method is an implementation of
	/// {@link Format#format(Object, StringBuffer, FieldPosition)}
	/// @param obj        the object to format.
	/// @param toAppendTo the buffer to append to.
	/// @param pos        the position, ignored.
	/// @return the given buffer.
	pub fn format(&self, obj: (), to_append_to: &/* Java */ java::lang::StringBuffer /**/, pos: &/* Java */ java::text::FieldPosition /**/) -> /* Java */ java::lang::StringBuffer /**/ {
		return to_append_to.append(&self.printer.format(obj)?);
	}

	/// Gets the locale used by this formatter.
	/// @return the locale.
	pub fn get_locale(&self) -> /* Java */ java::util::Locale /**/ {
		return self.printer.get_locale();
	}

	/// Gets an estimate for the maximum string length that the formatter will produce.
	/// <p>
	/// The actual formatted length will almost always be less than or equal to this amount.
	/// </p>
	/// @return the maximum formatted length.
	pub fn get_max_length_estimate(&self) -> i32 {
		return self.printer.get_max_length_estimate();
	}

	/// Gets the pattern used by this formatter.
	/// @return the pattern, {@link java.text.SimpleDateFormat} compatible.
	pub fn get_pattern(&self) -> String {
		return self.printer.get_pattern();
	}

	/// Gets the time zone used by this formatter.
	/// <p>
	/// This zone is always used for {@link Date} formatting.
	/// </p>
	/// @return the time zone.
	pub fn get_time_zone(&self) -> /* Java */ java::util::TimeZone /**/ {
		return self.printer.get_time_zone();
	}

	/// Returns a hash code compatible with equals.
	/// @return a hash code compatible with equals.
	pub fn hash_code(&self) -> i32 {
		return self.printer.hash_code();
	}

	/*
	     * (non-Javadoc)
	     *
	     * @see DateParser#parse(String)
	     */
	pub fn parse(&self, source: String) -> /* Java */ java::util::Date /**/ {
		return self.parser.parse(source)?;
	}

	/*
	     * (non-Javadoc)
	     *
	     * @see DateParser#parse(String, java.text.ParsePosition)
	     */
	pub fn parse(&self, source: String, pos: &/* Java */ java::text::ParsePosition /**/) -> /* Java */ java::util::Date /**/ {
		return self.parser.parse(source, pos);
	}

	/*
	     * (non-Javadoc)
	     *
	     * @see org.apache.commons.lang3.time.DateParser#parse(String, java.text.ParsePosition, java.util.Calendar)
	     */
	pub fn parse(&self, source: String, pos: &/* Java */ java::text::ParsePosition /**/, calendar: &/* Java */ java::util::Calendar /**/) -> bool {
		return self.parser.parse(source, pos, calendar);
	}

	/*
	     * (non-Javadoc)
	     *
	     * @see java.text.Format#parseObject(String, java.text.ParsePosition)
	     */
	pub fn parse_object(&self, source: String, pos: &/* Java */ java::text::ParsePosition /**/) -> () {
		return self.parser.parse_object(source, pos);
	}

	/// Gets a debugging string version of this formatter.
	/// @return a debug string.
	pub fn to_string(&self) -> String {
		return format!("FastDateFormat[{a0 = self.printer.get_pattern()},{a1 = self.printer.get_locale()},{a2 = self.printer.get_time_zone().getID()}]");
	}
}

impl org::apache::commons::lang3::time::date_parser::DateParser for FastDateFormat {}

impl org::apache::commons::lang3::time::date_printer::DatePrinter for FastDateFormat {}

impl /* Java */ java::io::Serializable /**/ for FastDateFormat {}

impl /* Java */ java::lang::Cloneable /**/ for FastDateFormat {}