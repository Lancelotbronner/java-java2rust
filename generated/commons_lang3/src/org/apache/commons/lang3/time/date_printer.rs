use java::text::FieldPosition;
use java::util::Calendar;
use java::util::Date;
use java::util::GregorianCalendar;
use java::util::Locale;
use java::util::TimeZone;

/// DatePrinter is the "missing" interface for the format methods of
/// {@link java.text.DateFormat}. You can obtain an object implementing this
/// interface by using one of the FastDateFormat factory methods.
/// <p>
/// Warning: Since binary compatible methods may be added to this interface in any
/// release, developers are not expected to implement this interface.
/// @since 3.2
pub trait DatePrinter {
	/// Formats a {@link Calendar} object.
	/// The TimeZone set on the Calendar is only used to adjust the time offset.
	/// The TimeZone specified during the construction of the Parser will determine the TimeZone
	/// used in the formatted string.
	/// @param calendar  the calendar to format.
	/// @return the formatted string.
	fn format(&self, calendar: &/* Java */ java::util::Calendar /**/) -> String;

	/// Formats a {@link Calendar} object into the supplied {@link Appendable}.
	/// The TimeZone set on the Calendar is only used to adjust the time offset.
	/// The TimeZone specified during the construction of the Parser will determine the TimeZone
	/// used in the formatted string.
	/// @param calendar  the calendar to format.
	/// @param buf  the buffer to format into.
	/// @param <B> the Appendable class type, usually StringBuilder or StringBuffer.
	/// @return the specified string buffer.
	/// @since 3.5
	fn format<B: /* Java */ java::lang::Appendable /**/>(&self, calendar: &/* Java */ java::util::Calendar /**/, buf: B) -> B;

	/// Formats a {@link Calendar} object into the supplied {@link StringBuffer}.
	/// The TimeZone set on the Calendar is only used to adjust the time offset.
	/// The TimeZone specified during the construction of the Parser will determine the TimeZone
	/// used in the formatted string.
	/// @param calendar  the calendar to format.
	/// @param buf  the buffer to format into.
	/// @return the specified string buffer.
	/// @deprecated Use {{@link #format(Calendar, Appendable)}.
	fn format(&self, calendar: &/* Java */ java::util::Calendar /**/, buf: &/* Java */ java::lang::StringBuffer /**/) -> /* Java */ java::lang::StringBuffer /**/;

	/// Formats a {@link Date} object using a {@link GregorianCalendar}.
	/// @param date  the date to format
	/// @return the formatted string
	fn format(&self, date: &/* Java */ java::util::Date /**/) -> String;

	/// Formats a {@link Date} object into the
	/// supplied {@link Appendable} using a {@link GregorianCalendar}.
	/// @param date  the date to format.
	/// @param buf  the buffer to format into.
	/// @param <B> the Appendable class type, usually StringBuilder or StringBuffer.
	/// @return the specified string buffer.
	/// @since 3.5
	fn format<B: /* Java */ java::lang::Appendable /**/>(&self, date: &/* Java */ java::util::Date /**/, buf: B) -> B;

	/// Formats a {@link Date} object into the
	/// supplied {@link StringBuffer} using a {@link GregorianCalendar}.
	/// @param date  the date to format.
	/// @param buf  the buffer to format into.
	/// @return the specified string buffer.
	/// @deprecated Use {{@link #format(Date, Appendable)}.
	fn format(&self, date: &/* Java */ java::util::Date /**/, buf: &/* Java */ java::lang::StringBuffer /**/) -> /* Java */ java::lang::StringBuffer /**/;

	/// Formats a millisecond {@code long} value.
	/// @param millis  the millisecond value to format.
	/// @return the formatted string.
	/// @since 2.1
	fn format(&self, millis: i64) -> String;

	/// Formats a millisecond {@code long} value into the
	/// supplied {@link Appendable}.
	/// @param millis  the millisecond value to format.
	/// @param buf  the buffer to format into.
	/// @param <B> the Appendable class type, usually StringBuilder or StringBuffer.
	/// @return the specified string buffer.
	/// @since 3.5
	fn format<B: /* Java */ java::lang::Appendable /**/>(&self, millis: i64, buf: B) -> B;

	/// Formats a millisecond {@code long} value into the
	/// supplied {@link StringBuffer}.
	/// @param millis  the millisecond value to format.
	/// @param buf  the buffer to format into.
	/// @return the specified string buffer.
	/// @deprecated Use {{@link #format(long, Appendable)}.
	fn format(&self, millis: i64, buf: &/* Java */ java::lang::StringBuffer /**/) -> /* Java */ java::lang::StringBuffer /**/;

	/// Formats a {@link Date}, {@link Calendar} or
	/// {@link Long} (milliseconds) object.
	/// @param obj  the object to format.
	/// @param toAppendTo  the buffer to append to.
	/// @param pos  the position - ignored.
	/// @return the buffer passed in.
	/// @see java.text.DateFormat#format(Object, StringBuffer, FieldPosition)
	fn format(&self, obj: (), to_append_to: &/* Java */ java::lang::StringBuffer /**/, pos: &/* Java */ java::text::FieldPosition /**/) -> /* Java */ java::lang::StringBuffer /**/;

	/// Gets the locale used by this printer.
	/// @return the locale.
	fn get_locale(&self) -> /* Java */ java::util::Locale /**/;

	// Accessors
	/// Gets the pattern used by this printer.
	/// @return the pattern, {@link java.text.SimpleDateFormat} compatible.
	fn get_pattern(&self) -> String;

	/// Gets the time zone used by this printer.
	/// <p>This zone is always used for {@link Date} printing.</p>
	/// @return the time zone.
	fn get_time_zone(&self) -> /* Java */ java::util::TimeZone /**/;
}