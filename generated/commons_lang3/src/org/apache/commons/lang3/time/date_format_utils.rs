use crate::org::apache::commons::lang3::time::*;
use java::lang::*;
use java::util::Calendar;
use java::util::Date;
use java::util::Locale;
use java::util::TimeZone;

/// Date and time formatting utilities and constants.
/// <p>Formatting is performed using the thread-safe
/// {@link org.apache.commons.lang3.time.FastDateFormat} class.</p>
/// <p>Note that the JDK has a bug wherein calling Calendar.get(int) will
/// override any previously called Calendar.clear() calls. See LANG-755.</p>
/// <p>Note that when using capital YYYY instead of lowercase yyyy, the formatter
/// will assume current year as week year is not supported. See {@link java.util.GregorianCalendar}
/// Week Year section for an explanation on the difference between calendar and week years.</p>
/// @since 2.0
pub struct DateFormatUtils;

impl DateFormatUtils {
	/// Formats a calendar into a specific pattern. The TimeZone from the calendar
	/// will be used for formatting.
	/// @param calendar  the calendar to format, not null.
	/// @param pattern  the pattern to use to format the calendar, not null.
	/// @return the formatted calendar.
	/// @see FastDateFormat#format(Calendar)
	/// @since 2.4
	pub fn format(calendar: &Calendar, pattern: &String) -> String {
		return DateFormatUtils::format(calendar, pattern, &DateFormatUtils::get_time_zone(calendar), null);
	}

	/// Formats a calendar into a specific pattern in a locale. The TimeZone from the calendar
	/// will be used for formatting.
	/// @param calendar  the calendar to format, not null.
	/// @param pattern  the pattern to use to format the calendar, not null.
	/// @param locale  the locale to use, may be {@code null}.
	/// @return the formatted calendar.
	/// @see FastDateFormat#format(Calendar)
	/// @since 2.4
	pub fn format(calendar: &Calendar, pattern: &String, locale: &Locale) -> String {
		return DateFormatUtils::format(calendar, pattern, &DateFormatUtils::get_time_zone(calendar), locale);
	}

	/// Formats a calendar into a specific pattern in a time zone.
	/// @param calendar  the calendar to format, not null.
	/// @param pattern  the pattern to use to format the calendar, not null.
	/// @param timeZone  the time zone  to use, may be {@code null}.
	/// @return the formatted calendar.
	/// @see FastDateFormat#format(Calendar)
	/// @since 2.4
	pub fn format(calendar: &Calendar, pattern: &String, time_zone: &TimeZone) -> String {
		return DateFormatUtils::format(calendar, pattern, time_zone, null);
	}

	/// Formats a calendar into a specific pattern in a time zone and locale.
	/// @param calendar  the calendar to format, not null.
	/// @param pattern  the pattern to use to format the calendar, not null.
	/// @param timeZone  the time zone  to use, may be {@code null}.
	/// @param locale  the locale to use, may be {@code null}.
	/// @return the formatted calendar.
	/// @see FastDateFormat#format(Calendar)
	/// @since 2.4
	pub fn format(calendar: &Calendar, pattern: &String, time_zone: &TimeZone, locale: &Locale) -> String {
		/* final */ let df: FastDateFormat = FastDateFormat::get_instance(pattern, time_zone, locale);
		return df.format(calendar);
	}

	/// Formats a date/time into a specific pattern.
	/// @param date  the date to format, not null.
	/// @param pattern  the pattern to use to format the date, not null.
	/// @return the formatted date.
	pub fn format(date: &Date, pattern: &String) -> String {
		return DateFormatUtils::format(date, pattern, null, null);
	}

	/// Formats a date/time into a specific pattern in a locale.
	/// @param date  the date to format, not null.
	/// @param pattern  the pattern to use to format the date, not null.
	/// @param locale  the locale to use, may be {@code null}.
	/// @return the formatted date.
	pub fn format(date: &Date, pattern: &String, locale: &Locale) -> String {
		return DateFormatUtils::format(date, pattern, null, locale);
	}

	/// Formats a date/time into a specific pattern in a time zone.
	/// @param date  the date to format, not null.
	/// @param pattern  the pattern to use to format the date, not null.
	/// @param timeZone  the time zone  to use, may be {@code null}.
	/// @return the formatted date.
	pub fn format(date: &Date, pattern: &String, time_zone: &TimeZone) -> String {
		return DateFormatUtils::format(date, pattern, time_zone, null);
	}

	/// Formats a date/time into a specific pattern in a time zone and locale.
	/// @param date  the date to format, not null.
	/// @param pattern  the pattern to use to format the date, not null, not null.
	/// @param timeZone  the time zone  to use, may be {@code null}.
	/// @param locale  the locale to use, may be {@code null}.
	/// @return the formatted date.
	pub fn format(date: &Date, pattern: &String, time_zone: &TimeZone, locale: &Locale) -> String {
		/* final */ let df: FastDateFormat = FastDateFormat::get_instance(pattern, time_zone, locale);
		return df.format(date);
	}

	/// Formats a date/time into a specific pattern.
	/// @param millis  the date to format expressed in milliseconds.
	/// @param pattern  the pattern to use to format the date, not null.
	/// @return the formatted date.
	pub fn format(millis: i64, pattern: &String) -> String {
		return DateFormatUtils::format(Date::new(millis), pattern, null, null);
	}

	/// Formats a date/time into a specific pattern in a locale.
	/// @param millis  the date to format expressed in milliseconds.
	/// @param pattern  the pattern to use to format the date, not null.
	/// @param locale  the locale to use, may be {@code null}.
	/// @return the formatted date.
	pub fn format(millis: i64, pattern: &String, locale: &Locale) -> String {
		return DateFormatUtils::format(Date::new(millis), pattern, null, locale);
	}

	/// Formats a date/time into a specific pattern in a time zone.
	/// @param millis  the time expressed in milliseconds.
	/// @param pattern  the pattern to use to format the date, not null.
	/// @param timeZone  the time zone  to use, may be {@code null}.
	/// @return the formatted date.
	pub fn format(millis: i64, pattern: &String, time_zone: &TimeZone) -> String {
		return DateFormatUtils::format(Date::new(millis), pattern, time_zone, null);
	}

	/// Formats a date/time into a specific pattern in a time zone and locale.
	/// @param millis  the date to format expressed in milliseconds.
	/// @param pattern  the pattern to use to format the date, not null.
	/// @param timeZone  the time zone  to use, may be {@code null}.
	/// @param locale  the locale to use, may be {@code null}.
	/// @return the formatted date.
	pub fn format(millis: i64, pattern: &String, time_zone: &TimeZone, locale: &Locale) -> String {
		return DateFormatUtils::format(Date::new(millis), pattern, time_zone, locale);
	}

	/// Formats a date/time into a specific pattern using the UTC time zone.
	/// @param date  the date to format, not null.
	/// @param pattern  the pattern to use to format the date, not null.
	/// @return the formatted date.
	pub fn format_u_t_c(date: &Date, pattern: &String) -> String {
		return DateFormatUtils::format(date, pattern, crate::org::apache::commons::lang3::time::date_format_utils::UTC_TIME_ZONE, null);
	}

	/// Formats a date/time into a specific pattern using the UTC time zone.
	/// @param date  the date to format, not null.
	/// @param pattern  the pattern to use to format the date, not null.
	/// @param locale  the locale to use, may be {@code null}.
	/// @return the formatted date.
	pub fn format_u_t_c(date: &Date, pattern: &String, locale: &Locale) -> String {
		return DateFormatUtils::format(date, pattern, crate::org::apache::commons::lang3::time::date_format_utils::UTC_TIME_ZONE, locale);
	}

	/// Formats a date/time into a specific pattern using the UTC time zone.
	/// @param millis  the date to format expressed in milliseconds.
	/// @param pattern  the pattern to use to format the date, not null.
	/// @return the formatted date.
	pub fn format_u_t_c(millis: i64, pattern: &String) -> String {
		return DateFormatUtils::format(Date::new(millis), pattern, crate::org::apache::commons::lang3::time::date_format_utils::UTC_TIME_ZONE, null);
	}

	/// Formats a date/time into a specific pattern using the UTC time zone.
	/// @param millis  the date to format expressed in milliseconds.
	/// @param pattern  the pattern to use to format the date, not null.
	/// @param locale  the locale to use, may be {@code null}.
	/// @return the formatted date.
	pub fn format_u_t_c(millis: i64, pattern: &String, locale: &Locale) -> String {
		return DateFormatUtils::format(Date::new(millis), pattern, crate::org::apache::commons::lang3::time::date_format_utils::UTC_TIME_ZONE, locale);
	}

	fn get_time_zone(calendar: &Calendar) -> TimeZone {
		return if calendar == null { null } else { calendar.getTimeZone() };
	}

	pub fn new() -> DateFormatUtils {
	// empty
		DateFormatUtils
	}
}

static UTC_TIME_ZONE: TimeZone = FastTimeZone::get_gmt_time_zone();

pub static ISO_8601_EXTENDED_DATETIME_FORMAT: FastDateFormat = FastDateFormat::get_instance("yyyy-MM-dd'T'HH:mm:ss");

pub static ISO_DATETIME_FORMAT: FastDateFormat = crate::org::apache::commons::lang3::time::date_format_utils::ISO_8601_EXTENDED_DATETIME_FORMAT;

pub static ISO_8601_EXTENDED_DATETIME_TIME_ZONE_FORMAT: FastDateFormat = FastDateFormat::get_instance("yyyy-MM-dd'T'HH:mm:ssZZ");

pub static ISO_DATETIME_TIME_ZONE_FORMAT: FastDateFormat = crate::org::apache::commons::lang3::time::date_format_utils::ISO_8601_EXTENDED_DATETIME_TIME_ZONE_FORMAT;

pub static ISO_8601_EXTENDED_DATE_FORMAT: FastDateFormat = FastDateFormat::get_instance("yyyy-MM-dd");

pub static ISO_DATE_FORMAT: FastDateFormat = crate::org::apache::commons::lang3::time::date_format_utils::ISO_8601_EXTENDED_DATE_FORMAT;

pub static ISO_DATE_TIME_ZONE_FORMAT: FastDateFormat = FastDateFormat::get_instance("yyyy-MM-ddZZ");

pub static ISO_TIME_FORMAT: FastDateFormat = FastDateFormat::get_instance("'T'HH:mm:ss");

pub static ISO_TIME_TIME_ZONE_FORMAT: FastDateFormat = FastDateFormat::get_instance("'T'HH:mm:ssZZ");

pub static ISO_8601_EXTENDED_TIME_FORMAT: FastDateFormat = FastDateFormat::get_instance("HH:mm:ss");

pub static ISO_TIME_NO_T_FORMAT: FastDateFormat = crate::org::apache::commons::lang3::time::date_format_utils::ISO_8601_EXTENDED_TIME_FORMAT;

pub static ISO_8601_EXTENDED_TIME_TIME_ZONE_FORMAT: FastDateFormat = FastDateFormat::get_instance("HH:mm:ssZZ");

pub static ISO_TIME_NO_T_TIME_ZONE_FORMAT: FastDateFormat = crate::org::apache::commons::lang3::time::date_format_utils::ISO_8601_EXTENDED_TIME_TIME_ZONE_FORMAT;

pub static SMTP_DATETIME_FORMAT: FastDateFormat = FastDateFormat::get_instance("EEE, dd MMM yyyy HH:mm:ss Z", Locale::US);