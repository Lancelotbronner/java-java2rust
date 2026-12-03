use java::text::ParseException;
use java::text::ParsePosition;
use java::time::LocalDateTime;
use java::time::OffsetDateTime;
use java::time::ZoneId;
use java::time::ZonedDateTime;
use java::util::Calendar;
use java::util::Date;
use java::util::Iterator;
use java::util::Locale;
use java::util::NoSuchElementException;
use java::util::Objects;
use java::util::TimeZone;
use java::util::concurrent::TimeUnit;
use crate::org::apache::commons::lang3::locale_utils::LocaleUtils;

/// A suite of utilities surrounding the use of the
/// {@link java.util.Calendar} and {@link java.util.Date} object.
/// <p>DateUtils contains a lot of common methods considering manipulations
/// of Dates or Calendars. Some methods require some extra explanation.
/// The truncate, ceiling and round methods could be considered the Math.floor(),
/// Math.ceil() or Math.round versions for dates
/// This way date-fields will be ignored in bottom-up order.
/// As a complement to these methods we've introduced some fragment-methods.
/// With these methods the Date-fields will be ignored in top-down order.
/// Since a date without a year is not a valid date, you have to decide in what
/// kind of date-field you want your result, for instance milliseconds or days.
/// </p>
/// <p>
/// Several methods are provided for adding to {@link Date} objects, of the form
/// {@code addXXX(Date date, int amount)}. It is important to note these methods
/// use a {@link Calendar} internally (with default time zone and locale) and may
/// be affected by changes to daylight saving time (DST).
/// </p>
/// @since 2.0
pub struct DateUtils;

impl DateUtils {
	pub const MILLIS_PER_SECOND: i64 = 1_000;

	pub const MILLIS_PER_MINUTE: i64 = 60 * crate::org::apache::commons::lang3::time::date_utils::DateUtils::MILLIS_PER_SECOND;

	pub const MILLIS_PER_HOUR: i64 = 60 * crate::org::apache::commons::lang3::time::date_utils::DateUtils::MILLIS_PER_MINUTE;

	pub const MILLIS_PER_DAY: i64 = 24 * crate::org::apache::commons::lang3::time::date_utils::DateUtils::MILLIS_PER_HOUR;

	pub const SEMI_MONTH: i32 = 1001;

	pub const RANGE_WEEK_SUNDAY: i32 = 1;

	pub const RANGE_WEEK_MONDAY: i32 = 2;

	pub const RANGE_WEEK_RELATIVE: i32 = 3;

	pub const RANGE_WEEK_CENTER: i32 = 4;

	pub const RANGE_MONTH_SUNDAY: i32 = 5;

	pub const RANGE_MONTH_MONDAY: i32 = 6;

	/// Adds to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param calendarField  the calendar field to add to.
	/// @param amount  the amount to add, may be negative.
	/// @return the new {@link Date} with the amount added.
	/// @throws NullPointerException if the date is null.
	fn add(date: &java::util::Date, calendar_field: i32, amount: i32) -> java::util::Date {
		crate::org::apache::commons::lang3::time::date_utils::DateUtils::validate_date_not_null(date);
		/* final */ let c: Calendar = Calendar::getInstance();
		c.setTime(date);
		c.add(calendar_field, amount);
		return c.getTime();
	}

	/// Adds a number of days to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount  the amount to add, may be negative.
	/// @return the new {@link Date} with the amount added.
	/// @throws NullPointerException if the date is null.
	pub fn add_days(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::add(date, Calendar::DAY_OF_MONTH, amount);
	}

	/// Adds a number of hours to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount  the amount to add, may be negative.
	/// @return the new {@link Date} with the amount added.
	/// @throws NullPointerException if the date is null.
	pub fn add_hours(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::add(date, Calendar::HOUR_OF_DAY, amount);
	}

	/// Adds a number of milliseconds to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount  the amount to add, may be negative.
	/// @return the new {@link Date} with the amount added.
	/// @throws NullPointerException if the date is null.
	pub fn add_milliseconds(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::add(date, Calendar::MILLISECOND, amount);
	}

	/// Adds a number of minutes to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount  the amount to add, may be negative.
	/// @return the new {@link Date} with the amount added.
	/// @throws NullPointerException if the date is null.
	pub fn add_minutes(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::add(date, Calendar::MINUTE, amount);
	}

	/// Adds a number of months to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount  the amount to add, may be negative.
	/// @return the new {@link Date} with the amount added.
	/// @throws NullPointerException if the date is null.
	pub fn add_months(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::add(date, Calendar::MONTH, amount);
	}

	/// Adds a number of seconds to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount  the amount to add, may be negative.
	/// @return the new {@link Date} with the amount added.
	/// @throws NullPointerException if the date is null.
	pub fn add_seconds(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::add(date, Calendar::SECOND, amount);
	}

	/// Adds a number of weeks to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount  the amount to add, may be negative.
	/// @return the new {@link Date} with the amount added.
	/// @throws NullPointerException if the date is null.
	pub fn add_weeks(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::add(date, Calendar::WEEK_OF_YEAR, amount);
	}

	/// Adds a number of years to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount  the amount to add, may be negative.
	/// @return the new {@link Date} with the amount added.
	/// @throws NullPointerException if the date is null.
	pub fn add_years(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::add(date, Calendar::YEAR, amount);
	}

	/// Gets a date ceiling, leaving the field specified as the most
	/// significant field.
	/// <p>For example, if you had the date-time of 28 Mar 2002
	/// 13:45:01.231, if you passed with HOUR, it would return 28 Mar
	/// 2002 14:00:00.000.  If this was passed with MONTH, it would
	/// return 1 Apr 2002 0:00:00.000.</p>
	/// @param calendar  the date to work with, not null.
	/// @param field  the field from {@link Calendar} or {@code SEMI_MONTH}.
	/// @return the different ceil date, not null.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws ArithmeticException if the year is over 280 million.
	/// @since 2.5
	pub fn ceiling(calendar: &java::util::Calendar, field: i32) -> java::util::Calendar {
		Objects::requireNonNull(calendar, "calendar");
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::modify(calendar.clone() as Calendar, field, crate::org::apache::commons::lang3::time::date_utils::ModifyType::Ceiling)?;
	}

	/// Gets a date ceiling, leaving the field specified as the most
	/// significant field.
	/// <p>For example, if you had the date-time of 28 Mar 2002
	/// 13:45:01.231, if you passed with HOUR, it would return 28 Mar
	/// 2002 14:00:00.000.  If this was passed with MONTH, it would
	/// return 1 Apr 2002 0:00:00.000.</p>
	/// @param date  the date to work with, not null.
	/// @param field  the field from {@link Calendar} or {@code SEMI_MONTH}.
	/// @return the different ceil date, not null.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws ArithmeticException if the year is over 280 million.
	/// @since 2.5
	pub fn ceiling(date: &java::util::Date, field: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::modify(&crate::org::apache::commons::lang3::time::date_utils::DateUtils::to_calendar(date), field, crate::org::apache::commons::lang3::time::date_utils::ModifyType::Ceiling)?.getTime();
	}

	/// Gets a date ceiling, leaving the field specified as the most
	/// significant field.
	/// <p>For example, if you had the date-time of 28 Mar 2002
	/// 13:45:01.231, if you passed with HOUR, it would return 28 Mar
	/// 2002 14:00:00.000.  If this was passed with MONTH, it would
	/// return 1 Apr 2002 0:00:00.000.</p>
	/// @param date  the date to work with, either {@link Date} or {@link Calendar}, not null.
	/// @param field  the field from {@link Calendar} or {@code SEMI_MONTH}.
	/// @return the different ceil date, not null.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws ClassCastException if the object type is not a {@link Date} or {@link Calendar}.
	/// @throws ArithmeticException if the year is over 280 million.
	/// @since 2.5
	pub fn ceiling(date: &java::lang::Object, field: i32) -> java::util::Date {
		Objects::requireNonNull(date, "date");
		if java::lang::instance_of::<Date>(date) {
			return crate::org::apache::commons::lang3::time::date_utils::DateUtils::ceiling(date as Date, field)?;
		}
		if java::lang::instance_of::<Calendar>(date) {
			return crate::org::apache::commons::lang3::time::date_utils::DateUtils::ceiling(date as Calendar, field)?.getTime();
		}
		return Err(ClassCastException::new("Could not find ceiling of for type: " + date.getClass()));
	}

	/// Gets a Calendar fragment for any unit.
	/// @param calendar the calendar to work with, not null.
	/// @param fragment the Calendar field part of calendar to calculate.
	/// @param unit     the time unit.
	/// @return number of units within the fragment of the calendar.
	/// @throws NullPointerException if the date is {@code null} or fragment is not supported.
	/// @since 2.4
	fn get_fragment(calendar: &java::util::Calendar, fragment: i32, unit: &java::util::concurrent::TimeUnit) -> i64 {
		Objects::requireNonNull(calendar, "calendar");
		let mut result: i64 = 0;
		/* final */ let offset: i32 = if unit == TimeUnit::DAYS { 0 } else { 1 };
		// Fragments bigger than a day require a breakdown to days
		match fragment {
			Calendar::YEAR => {
				result += unit.convert(calendar.get(Calendar::DAY_OF_YEAR) - offset, TimeUnit::DAYS);
			},
			Calendar::MONTH => {
				result += unit.convert(calendar.get(Calendar::DAY_OF_MONTH) - offset, TimeUnit::DAYS);
			},
			_ => {
			}
		}
		match fragment {
			// Number of days already calculated for these cases
			Calendar::YEAR => {
			},
			Calendar::MONTH => {
			},
			// The rest of the valid cases
			Calendar::DAY_OF_YEAR => {
			},
			Calendar::DATE => result += unit.convert(&calendar.get(Calendar::HOUR_OF_DAY), TimeUnit::HOURS),
			// falls-through
			Calendar::HOUR_OF_DAY => result += unit.convert(&calendar.get(Calendar::MINUTE), TimeUnit::MINUTES),
			// falls-through
			Calendar::MINUTE => result += unit.convert(&calendar.get(Calendar::SECOND), TimeUnit::SECONDS),
			// falls-through
			Calendar::SECOND => {
				result += unit.convert(&calendar.get(Calendar::MILLISECOND), TimeUnit::MILLISECONDS);
			},
			//never useful
			Calendar::MILLISECOND => {
			},
			_ => {
				return Err(IllegalArgumentException::new("The fragment " + fragment + " is not supported"));
			}
		}
		return result;
	}

	/// Gets a Date fragment for any unit.
	/// @param date the date to work with, not null.
	/// @param fragment the Calendar field part of date to calculate.
	/// @param unit the time unit.
	/// @return number of units within the fragment of the date.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws IllegalArgumentException if fragment is not supported.
	/// @since 2.4
	fn get_fragment(date: &java::util::Date, fragment: i32, unit: &java::util::concurrent::TimeUnit) -> i64 {
		crate::org::apache::commons::lang3::time::date_utils::DateUtils::validate_date_not_null(date);
		/* final */ let calendar: Calendar = Calendar::getInstance();
		calendar.setTime(date);
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::get_fragment(calendar, fragment, unit)?;
	}

	/// Gets the number of days within the
	/// fragment. All datefields greater than the fragment will be ignored.
	/// <p>Asking the days of any date will only return the number of days
	/// of the current month (resulting in a number between 1 and 31). This
	/// method will retrieve the number of days for any fragment.
	/// For example, if you want to calculate the number of days past this year,
	/// your fragment is Calendar.YEAR. The result will be all days of the
	/// past month(s).</p>
	/// <p>Valid fragments are: Calendar.YEAR, Calendar.MONTH, both
	/// Calendar.DAY_OF_YEAR and Calendar.DATE, Calendar.HOUR_OF_DAY,
	/// Calendar.MINUTE, Calendar.SECOND and Calendar.MILLISECOND
	/// A fragment less than or equal to a DAY field will return 0.</p>
	/// <ul>
	/// <li>January 28, 2008 with Calendar.MONTH as fragment will return 28
	/// (equivalent to calendar.get(Calendar.DAY_OF_MONTH))</li>
	/// <li>February 28, 2008 with Calendar.MONTH as fragment will return 28
	/// (equivalent to calendar.get(Calendar.DAY_OF_MONTH))</li>
	/// <li>January 28, 2008 with Calendar.YEAR as fragment will return 28
	/// (equivalent to calendar.get(Calendar.DAY_OF_YEAR))</li>
	/// <li>February 28, 2008 with Calendar.YEAR as fragment will return 59
	/// (equivalent to calendar.get(Calendar.DAY_OF_YEAR))</li>
	/// <li>January 28, 2008 with Calendar.MILLISECOND as fragment will return 0
	/// (a millisecond cannot be split in days)</li>
	/// </ul>
	/// @param calendar the calendar to work with, not null.
	/// @param fragment the {@link Calendar} field part of calendar to calculate.
	/// @return number of days within the fragment of date.
	/// @throws NullPointerException if the date is {@code null} or
	/// fragment is not supported.
	/// @since 2.4
	pub fn get_fragment_in_days(calendar: &java::util::Calendar, fragment: i32) -> i64 {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::get_fragment(calendar, fragment, TimeUnit::DAYS)?;
	}

	/// Gets the number of days within the
	/// fragment. All date fields greater than the fragment will be ignored.
	/// <p>Asking the days of any date will only return the number of days
	/// of the current month (resulting in a number between 1 and 31). This
	/// method will retrieve the number of days for any fragment.
	/// For example, if you want to calculate the number of days past this year,
	/// your fragment is Calendar.YEAR. The result will be all days of the
	/// past month(s).</p>
	/// <p>Valid fragments are: Calendar.YEAR, Calendar.MONTH, both
	/// Calendar.DAY_OF_YEAR and Calendar.DATE, Calendar.HOUR_OF_DAY,
	/// Calendar.MINUTE, Calendar.SECOND and Calendar.MILLISECOND
	/// A fragment less than or equal to a DAY field will return 0.</p>
	/// <ul>
	/// <li>January 28, 2008 with Calendar.MONTH as fragment will return 28
	/// (equivalent to deprecated date.getDay())</li>
	/// <li>February 28, 2008 with Calendar.MONTH as fragment will return 28
	/// (equivalent to deprecated date.getDay())</li>
	/// <li>January 28, 2008 with Calendar.YEAR as fragment will return 28</li>
	/// <li>February 28, 2008 with Calendar.YEAR as fragment will return 59</li>
	/// <li>January 28, 2008 with Calendar.MILLISECOND as fragment will return 0
	/// (a millisecond cannot be split in days)</li>
	/// </ul>
	/// @param date the date to work with, not null.
	/// @param fragment the {@link Calendar} field part of date to calculate.
	/// @return number of days  within the fragment of date.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws IllegalArgumentException if the fragment is not supported.
	/// @since 2.4
	pub fn get_fragment_in_days(date: &java::util::Date, fragment: i32) -> i64 {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::get_fragment(date, fragment, TimeUnit::DAYS)?;
	}

	/// Gets the number of hours within the
	/// fragment. All date fields greater than the fragment will be ignored.
	/// <p>Asking the hours of any date will only return the number of hours
	/// of the current day (resulting in a number between 0 and 23). This
	/// method will retrieve the number of hours for any fragment.
	/// For example, if you want to calculate the number of hours past this month,
	/// your fragment is Calendar.MONTH. The result will be all hours of the
	/// past day(s).</p>
	/// <p>Valid fragments are: Calendar.YEAR, Calendar.MONTH, both
	/// Calendar.DAY_OF_YEAR and Calendar.DATE, Calendar.HOUR_OF_DAY,
	/// Calendar.MINUTE, Calendar.SECOND and Calendar.MILLISECOND
	/// A fragment less than or equal to a HOUR field will return 0.</p>
	/// <ul>
	/// <li>January 1, 2008 7:15:10.538 with Calendar.DAY_OF_YEAR as fragment will return 7
	/// (equivalent to calendar.get(Calendar.HOUR_OF_DAY))</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.DAY_OF_YEAR as fragment will return 7
	/// (equivalent to calendar.get(Calendar.HOUR_OF_DAY))</li>
	/// <li>January 1, 2008 7:15:10.538 with Calendar.MONTH as fragment will return 7</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.MONTH as fragment will return 127 (5*24 + 7)</li>
	/// <li>January 16, 2008 7:15:10.538 with Calendar.MILLISECOND as fragment will return 0
	/// (a millisecond cannot be split in hours)</li>
	/// </ul>
	/// @param calendar the calendar to work with, not null.
	/// @param fragment the {@link Calendar} field part of calendar to calculate.
	/// @return number of hours within the fragment of date.
	/// @throws NullPointerException if the date is {@code null} or
	/// fragment is not supported.
	/// @since 2.4
	pub fn get_fragment_in_hours(calendar: &java::util::Calendar, fragment: i32) -> i64 {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::get_fragment(calendar, fragment, TimeUnit::HOURS)?;
	}

	/// Gets the number of hours within the
	/// fragment. All date fields greater than the fragment will be ignored.
	/// <p>Asking the hours of any date will only return the number of hours
	/// of the current day (resulting in a number between 0 and 23). This
	/// method will retrieve the number of hours for any fragment.
	/// For example, if you want to calculate the number of hours past this month,
	/// your fragment is Calendar.MONTH. The result will be all hours of the
	/// past day(s).</p>
	/// <p>Valid fragments are: Calendar.YEAR, Calendar.MONTH, both
	/// Calendar.DAY_OF_YEAR and Calendar.DATE, Calendar.HOUR_OF_DAY,
	/// Calendar.MINUTE, Calendar.SECOND and Calendar.MILLISECOND
	/// A fragment less than or equal to a HOUR field will return 0.</p>
	/// <ul>
	/// <li>January 1, 2008 7:15:10.538 with Calendar.DAY_OF_YEAR as fragment will return 7
	/// (equivalent to deprecated date.getHours())</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.DAY_OF_YEAR as fragment will return 7
	/// (equivalent to deprecated date.getHours())</li>
	/// <li>January 1, 2008 7:15:10.538 with Calendar.MONTH as fragment will return 7</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.MONTH as fragment will return 127 (5*24 + 7)</li>
	/// <li>January 16, 2008 7:15:10.538 with Calendar.MILLISECOND as fragment will return 0
	/// (a millisecond cannot be split in hours)</li>
	/// </ul>
	/// @param date the date to work with, not null.
	/// @param fragment the {@link Calendar} field part of date to calculate.
	/// @return number of hours within the fragment of date.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws IllegalArgumentException if the fragment is not supported.
	/// @since 2.4
	pub fn get_fragment_in_hours(date: &java::util::Date, fragment: i32) -> i64 {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::get_fragment(date, fragment, TimeUnit::HOURS)?;
	}

	/// Gets the number of milliseconds within the
	/// fragment. All date fields greater than the fragment will be ignored.
	/// <p>Asking the milliseconds of any date will only return the number of milliseconds
	/// of the current second (resulting in a number between 0 and 999). This
	/// method will retrieve the number of milliseconds for any fragment.
	/// For example, if you want to calculate the number of seconds past today,
	/// your fragment is Calendar.DATE or Calendar.DAY_OF_YEAR. The result will
	/// be all seconds of the past hour(s), minutes(s) and second(s).</p>
	/// <p>Valid fragments are: Calendar.YEAR, Calendar.MONTH, both
	/// Calendar.DAY_OF_YEAR and Calendar.DATE, Calendar.HOUR_OF_DAY,
	/// Calendar.MINUTE, Calendar.SECOND and Calendar.MILLISECOND
	/// A fragment less than or equal to a MILLISECOND field will return 0.</p>
	/// <ul>
	/// <li>January 1, 2008 7:15:10.538 with Calendar.SECOND as fragment will return 538
	/// (equivalent to calendar.get(Calendar.MILLISECOND))</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.SECOND as fragment will return 538
	/// (equivalent to calendar.get(Calendar.MILLISECOND))</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.MINUTE as fragment will return 10538
	/// (10*1000 + 538)</li>
	/// <li>January 16, 2008 7:15:10.538 with Calendar.MILLISECOND as fragment will return 0
	/// (a millisecond cannot be split in milliseconds)</li>
	/// </ul>
	/// @param calendar the calendar to work with, not null.
	/// @param fragment the {@link Calendar} field part of calendar to calculate.
	/// @return number of milliseconds within the fragment of date.
	/// @throws NullPointerException if the date is {@code null} or
	/// fragment is not supported.
	/// @since 2.4
	pub fn get_fragment_in_milliseconds(calendar: &java::util::Calendar, fragment: i32) -> i64 {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::get_fragment(calendar, fragment, TimeUnit::MILLISECONDS)?;
	}

	/// Gets the number of milliseconds within the
	/// fragment. All date fields greater than the fragment will be ignored.
	/// <p>Asking the milliseconds of any date will only return the number of milliseconds
	/// of the current second (resulting in a number between 0 and 999). This
	/// method will retrieve the number of milliseconds for any fragment.
	/// For example, if you want to calculate the number of milliseconds past today,
	/// your fragment is Calendar.DATE or Calendar.DAY_OF_YEAR. The result will
	/// be all milliseconds of the past hour(s), minutes(s) and second(s).</p>
	/// <p>Valid fragments are: Calendar.YEAR, Calendar.MONTH, both
	/// Calendar.DAY_OF_YEAR and Calendar.DATE, Calendar.HOUR_OF_DAY,
	/// Calendar.MINUTE, Calendar.SECOND and Calendar.MILLISECOND
	/// A fragment less than or equal to a SECOND field will return 0.</p>
	/// <ul>
	/// <li>January 1, 2008 7:15:10.538 with Calendar.SECOND as fragment will return 538</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.SECOND as fragment will return 538</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.MINUTE as fragment will return 10538 (10*1000 + 538)</li>
	/// <li>January 16, 2008 7:15:10.538 with Calendar.MILLISECOND as fragment will return 0
	/// (a millisecond cannot be split in milliseconds)</li>
	/// </ul>
	/// @param date the date to work with, not null.
	/// @param fragment the {@link Calendar} field part of date to calculate.
	/// @return number of milliseconds within the fragment of date.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws IllegalArgumentException if the fragment is not supported.
	/// @since 2.4
	pub fn get_fragment_in_milliseconds(date: &java::util::Date, fragment: i32) -> i64 {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::get_fragment(date, fragment, TimeUnit::MILLISECONDS)?;
	}

	/// Gets the number of minutes within the
	/// fragment. All date fields greater than the fragment will be ignored.
	/// <p>Asking the minutes of any date will only return the number of minutes
	/// of the current hour (resulting in a number between 0 and 59). This
	/// method will retrieve the number of minutes for any fragment.
	/// For example, if you want to calculate the number of minutes past this month,
	/// your fragment is Calendar.MONTH. The result will be all minutes of the
	/// past day(s) and hour(s).</p>
	/// <p>Valid fragments are: Calendar.YEAR, Calendar.MONTH, both
	/// Calendar.DAY_OF_YEAR and Calendar.DATE, Calendar.HOUR_OF_DAY,
	/// Calendar.MINUTE, Calendar.SECOND and Calendar.MILLISECOND
	/// A fragment less than or equal to a MINUTE field will return 0.</p>
	/// <ul>
	/// <li>January 1, 2008 7:15:10.538 with Calendar.HOUR_OF_DAY as fragment will return 15
	/// (equivalent to calendar.get(Calendar.MINUTES))</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.HOUR_OF_DAY as fragment will return 15
	/// (equivalent to calendar.get(Calendar.MINUTES))</li>
	/// <li>January 1, 2008 7:15:10.538 with Calendar.MONTH as fragment will return 15</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.MONTH as fragment will return 435 (7*60 + 15)</li>
	/// <li>January 16, 2008 7:15:10.538 with Calendar.MILLISECOND as fragment will return 0
	/// (a millisecond cannot be split in minutes)</li>
	/// </ul>
	/// @param calendar the calendar to work with, not null.
	/// @param fragment the {@link Calendar} field part of calendar to calculate.
	/// @return number of minutes within the fragment of date.
	/// @throws NullPointerException if the date is {@code null} or
	/// fragment is not supported.
	/// @since 2.4
	pub fn get_fragment_in_minutes(calendar: &java::util::Calendar, fragment: i32) -> i64 {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::get_fragment(calendar, fragment, TimeUnit::MINUTES)?;
	}

	/// Gets the number of minutes within the
	/// fragment. All date fields greater than the fragment will be ignored.
	/// <p>Asking the minutes of any date will only return the number of minutes
	/// of the current hour (resulting in a number between 0 and 59). This
	/// method will retrieve the number of minutes for any fragment.
	/// For example, if you want to calculate the number of minutes past this month,
	/// your fragment is Calendar.MONTH. The result will be all minutes of the
	/// past day(s) and hour(s).</p>
	/// <p>Valid fragments are: Calendar.YEAR, Calendar.MONTH, both
	/// Calendar.DAY_OF_YEAR and Calendar.DATE, Calendar.HOUR_OF_DAY,
	/// Calendar.MINUTE, Calendar.SECOND and Calendar.MILLISECOND
	/// A fragment less than or equal to a MINUTE field will return 0.</p>
	/// <ul>
	/// <li>January 1, 2008 7:15:10.538 with Calendar.HOUR_OF_DAY as fragment will return 15
	/// (equivalent to deprecated date.getMinutes())</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.HOUR_OF_DAY as fragment will return 15
	/// (equivalent to deprecated date.getMinutes())</li>
	/// <li>January 1, 2008 7:15:10.538 with Calendar.MONTH as fragment will return 15</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.MONTH as fragment will return 435 (7*60 + 15)</li>
	/// <li>January 16, 2008 7:15:10.538 with Calendar.MILLISECOND as fragment will return 0
	/// (a millisecond cannot be split in minutes)</li>
	/// </ul>
	/// @param date the date to work with, not null.
	/// @param fragment the {@link Calendar} field part of date to calculate.
	/// @return number of minutes within the fragment of date.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws IllegalArgumentException if the fragment is not supported.
	/// @since 2.4
	pub fn get_fragment_in_minutes(date: &java::util::Date, fragment: i32) -> i64 {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::get_fragment(date, fragment, TimeUnit::MINUTES)?;
	}

	/// Gets the number of seconds within the
	/// fragment. All date fields greater than the fragment will be ignored.
	/// <p>Asking the seconds of any date will only return the number of seconds
	/// of the current minute (resulting in a number between 0 and 59). This
	/// method will retrieve the number of seconds for any fragment.
	/// For example, if you want to calculate the number of seconds past today,
	/// your fragment is Calendar.DATE or Calendar.DAY_OF_YEAR. The result will
	/// be all seconds of the past hour(s) and minutes(s).</p>
	/// <p>Valid fragments are: Calendar.YEAR, Calendar.MONTH, both
	/// Calendar.DAY_OF_YEAR and Calendar.DATE, Calendar.HOUR_OF_DAY,
	/// Calendar.MINUTE, Calendar.SECOND and Calendar.MILLISECOND
	/// A fragment less than or equal to a SECOND field will return 0.</p>
	/// <ul>
	/// <li>January 1, 2008 7:15:10.538 with Calendar.MINUTE as fragment will return 10
	/// (equivalent to calendar.get(Calendar.SECOND))</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.MINUTE as fragment will return 10
	/// (equivalent to calendar.get(Calendar.SECOND))</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.DAY_OF_YEAR as fragment will return 26110
	/// (7*3600 + 15*60 + 10)</li>
	/// <li>January 16, 2008 7:15:10.538 with Calendar.MILLISECOND as fragment will return 0
	/// (a millisecond cannot be split in seconds)</li>
	/// </ul>
	/// @param calendar the calendar to work with, not null.
	/// @param fragment the {@link Calendar} field part of calendar to calculate.
	/// @return number of seconds within the fragment of date.
	/// @throws NullPointerException if the date is {@code null} or
	/// fragment is not supported.
	/// @since 2.4
	pub fn get_fragment_in_seconds(calendar: &java::util::Calendar, fragment: i32) -> i64 {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::get_fragment(calendar, fragment, TimeUnit::SECONDS)?;
	}

	/// Gets the number of seconds within the
	/// fragment. All date fields greater than the fragment will be ignored.
	/// <p>Asking the seconds of any date will only return the number of seconds
	/// of the current minute (resulting in a number between 0 and 59). This
	/// method will retrieve the number of seconds for any fragment.
	/// For example, if you want to calculate the number of seconds past today,
	/// your fragment is Calendar.DATE or Calendar.DAY_OF_YEAR. The result will
	/// be all seconds of the past hour(s) and minutes(s).</p>
	/// <p>Valid fragments are: Calendar.YEAR, Calendar.MONTH, both
	/// Calendar.DAY_OF_YEAR and Calendar.DATE, Calendar.HOUR_OF_DAY,
	/// Calendar.MINUTE, Calendar.SECOND and Calendar.MILLISECOND
	/// A fragment less than or equal to a SECOND field will return 0.</p>
	/// <ul>
	/// <li>January 1, 2008 7:15:10.538 with Calendar.MINUTE as fragment will return 10
	/// (equivalent to deprecated date.getSeconds())</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.MINUTE as fragment will return 10
	/// (equivalent to deprecated date.getSeconds())</li>
	/// <li>January 6, 2008 7:15:10.538 with Calendar.DAY_OF_YEAR as fragment will return 26110
	/// (7*3600 + 15*60 + 10)</li>
	/// <li>January 16, 2008 7:15:10.538 with Calendar.MILLISECOND as fragment will return 0
	/// (a millisecond cannot be split in seconds)</li>
	/// </ul>
	/// @param date the date to work with, not null.
	/// @param fragment the {@link Calendar} field part of date to calculate.
	/// @return number of seconds within the fragment of date.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws IllegalArgumentException if the fragment is not supported.
	/// @since 2.4
	pub fn get_fragment_in_seconds(date: &java::util::Date, fragment: i32) -> i64 {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::get_fragment(date, fragment, TimeUnit::SECONDS)?;
	}

	/// Tests whether two calendar objects are on the same day ignoring time.
	/// <p>28 Mar 2002 13:45 and 28 Mar 2002 06:01 would return true.
	/// 28 Mar 2002 13:45 and 12 Mar 2002 13:45 would return false.
	/// </p>
	/// @param cal1  the first calendar, not altered, not null.
	/// @param cal2  the second calendar, not altered, not null.
	/// @return true if they represent the same day.
	/// @throws NullPointerException if either calendar is {@code null}.
	/// @since 2.1
	pub fn is_same_day(cal1: &java::util::Calendar, cal2: &java::util::Calendar) -> bool {
		Objects::requireNonNull(cal1, "cal1");
		Objects::requireNonNull(cal2, "cal2");
		return cal1.get(Calendar::ERA) == cal2.get(Calendar::ERA) && cal1.get(Calendar::YEAR) == cal2.get(Calendar::YEAR) && cal1.get(Calendar::DAY_OF_YEAR) == cal2.get(Calendar::DAY_OF_YEAR);
	}

	/// Tests whether two date objects are on the same day ignoring time.
	/// <p>28 Mar 2002 13:45 and 28 Mar 2002 06:01 would return true.
	/// 28 Mar 2002 13:45 and 12 Mar 2002 13:45 would return false.
	/// </p>
	/// @param date1  the first date, not altered, not null.
	/// @param date2  the second date, not altered, not null.
	/// @return true if they represent the same day.
	/// @throws NullPointerException if either date is {@code null}.
	/// @since 2.1
	pub fn is_same_day(date1: &java::util::Date, date2: &java::util::Date) -> bool {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::is_same_day(&crate::org::apache::commons::lang3::time::date_utils::DateUtils::to_calendar(date1), &crate::org::apache::commons::lang3::time::date_utils::DateUtils::to_calendar(date2));
	}

	/// Tests whether two calendar objects represent the same instant in time.
	/// <p>This method compares the long millisecond time of the two objects.</p>
	/// @param cal1  the first calendar, not altered, not null.
	/// @param cal2  the second calendar, not altered, not null.
	/// @return true if they represent the same millisecond instant.
	/// @throws NullPointerException if either date is {@code null}.
	/// @since 2.1
	pub fn is_same_instant(cal1: &java::util::Calendar, cal2: &java::util::Calendar) -> bool {
		Objects::requireNonNull(cal1, "cal1");
		Objects::requireNonNull(cal2, "cal2");
		return cal1.getTime().getTime() == cal2.getTime().getTime();
	}

	/// Tests whether two date objects represent the same instant in time.
	/// <p>This method compares the long millisecond time of the two objects.</p>
	/// @param date1  the first date, not altered, not null.
	/// @param date2  the second date, not altered, not null.
	/// @return true if they represent the same millisecond instant.
	/// @throws NullPointerException if either date is {@code null}.
	/// @since 2.1
	pub fn is_same_instant(date1: &java::util::Date, date2: &java::util::Date) -> bool {
		Objects::requireNonNull(date1, "date1");
		Objects::requireNonNull(date2, "date2");
		return date1.getTime() == date2.getTime();
	}

	/// Tests whether two calendar objects represent the same local time.
	/// <p>This method compares the values of the fields of the two objects.
	/// In addition, both calendars must be the same of the same type.</p>
	/// @param cal1  the first calendar, not altered, not null.
	/// @param cal2  the second calendar, not altered, not null.
	/// @return true if they represent the same millisecond instant.
	/// @throws NullPointerException if either date is {@code null}.
	/// @since 2.1
	pub fn is_same_local_time(cal1: &java::util::Calendar, cal2: &java::util::Calendar) -> bool {
		Objects::requireNonNull(cal1, "cal1");
		Objects::requireNonNull(cal2, "cal2");
		return cal1.get(Calendar::MILLISECOND) == cal2.get(Calendar::MILLISECOND) && cal1.get(Calendar::SECOND) == cal2.get(Calendar::SECOND) && cal1.get(Calendar::MINUTE) == cal2.get(Calendar::MINUTE) && cal1.get(Calendar::HOUR_OF_DAY) == cal2.get(Calendar::HOUR_OF_DAY) && cal1.get(Calendar::DAY_OF_YEAR) == cal2.get(Calendar::DAY_OF_YEAR) && cal1.get(Calendar::YEAR) == cal2.get(Calendar::YEAR) && cal1.get(Calendar::ERA) == cal2.get(Calendar::ERA) && cal1.getClass() == cal2.getClass();
	}

	/// Constructs an {@link Iterator} over each day in a date
	/// range defined by a focus date and range style.
	/// <p>For instance, passing Thursday, July 4, 2002 and a
	/// {@code RANGE_MONTH_SUNDAY} will return an {@link Iterator}
	/// that starts with Sunday, June 30, 2002 and ends with Saturday, August 3,
	/// 2002, returning a Calendar instance for each intermediate day.</p>
	/// <p>This method provides an iterator that returns Calendar objects.
	/// The days are progressed using {@link Calendar#add(int, int)}.</p>
	/// @param calendar  the date to work with, not null.
	/// @param rangeStyle  the style constant to use. Must be one of
	/// {@link DateUtils#RANGE_MONTH_SUNDAY},
	/// {@link DateUtils#RANGE_MONTH_MONDAY},
	/// {@link DateUtils#RANGE_WEEK_SUNDAY},
	/// {@link DateUtils#RANGE_WEEK_MONDAY},
	/// {@link DateUtils#RANGE_WEEK_RELATIVE},
	/// {@link DateUtils#RANGE_WEEK_CENTER}.
	/// @return the date iterator, not null.
	/// @throws NullPointerException if calendar is {@code null}.
	/// @throws IllegalArgumentException if the rangeStyle is invalid.
	pub fn iterator(calendar: &java::util::Calendar, range_style: i32) -> java::util::Iterator {
		Objects::requireNonNull(calendar, "calendar");
		/* final */ let mut start: Calendar;
		/* final */ let mut end: Calendar;
		let mut start_cutoff: i32 = Calendar::SUNDAY;
		let mut end_cutoff: i32 = Calendar::SATURDAY;
		match range_style {
			crate::org::apache::commons::lang3::time::date_utils::DateUtils::RANGE_MONTH_SUNDAY => {
			},
			crate::org::apache::commons::lang3::time::date_utils::DateUtils::RANGE_MONTH_MONDAY => {
				//Set start to the first of the month
				start = crate::org::apache::commons::lang3::time::date_utils::DateUtils::truncate(calendar, Calendar::MONTH);
				//Set end to the last of the month
				end = start.clone() as Calendar;
				end.add(Calendar::MONTH, 1);
				end.add(Calendar::DATE, -1);
				//Loop start back to the previous sunday or monday
				if range_style == crate::org::apache::commons::lang3::time::date_utils::DateUtils::RANGE_MONTH_MONDAY {
					start_cutoff = Calendar::MONDAY;
					end_cutoff = Calendar::SUNDAY;
				}
			},
			crate::org::apache::commons::lang3::time::date_utils::DateUtils::RANGE_WEEK_SUNDAY => {
			},
			crate::org::apache::commons::lang3::time::date_utils::DateUtils::RANGE_WEEK_MONDAY => {
			},
			crate::org::apache::commons::lang3::time::date_utils::DateUtils::RANGE_WEEK_RELATIVE => {
			},
			crate::org::apache::commons::lang3::time::date_utils::DateUtils::RANGE_WEEK_CENTER => {
				//Set start and end to the current date
				start = crate::org::apache::commons::lang3::time::date_utils::DateUtils::truncate(calendar, Calendar::DATE);
				end = crate::org::apache::commons::lang3::time::date_utils::DateUtils::truncate(calendar, Calendar::DATE);
				match range_style {
					crate::org::apache::commons::lang3::time::date_utils::DateUtils::RANGE_WEEK_SUNDAY => {
					},
					crate::org::apache::commons::lang3::time::date_utils::DateUtils::RANGE_WEEK_MONDAY => {
						start_cutoff = Calendar::MONDAY;
						end_cutoff = Calendar::SUNDAY;
					},
					crate::org::apache::commons::lang3::time::date_utils::DateUtils::RANGE_WEEK_RELATIVE => {
						start_cutoff = calendar.get(Calendar::DAY_OF_WEEK);
						end_cutoff = start_cutoff - 1;
					},
					crate::org::apache::commons::lang3::time::date_utils::DateUtils::RANGE_WEEK_CENTER => {
						start_cutoff = calendar.get(Calendar::DAY_OF_WEEK) - 3;
						end_cutoff = calendar.get(Calendar::DAY_OF_WEEK) + 3;
					},
					_ => {
					}
				}
			},
			_ => {
				return Err(IllegalArgumentException::new("The range style " + range_style + " is not valid."));
			}
		}
		if start_cutoff < Calendar::SUNDAY {
			start_cutoff += 7;
		}
		if start_cutoff > Calendar::SATURDAY {
			start_cutoff -= 7;
		}
		if end_cutoff < Calendar::SUNDAY {
			end_cutoff += 7;
		}
		if end_cutoff > Calendar::SATURDAY {
			end_cutoff -= 7;
		}
		while start.get(Calendar::DAY_OF_WEEK) != start_cutoff {
			start.add(Calendar::DATE, -1);
		}
		while end.get(Calendar::DAY_OF_WEEK) != end_cutoff {
			end.add(Calendar::DATE, 1);
		}
		return DateIterator::new(start, end);
	}

	/// Constructs an {@link Iterator} over each day in a date
	/// range defined by a focus date and range style.
	/// <p>For instance, passing Thursday, July 4, 2002 and a
	/// {@code RANGE_MONTH_SUNDAY} will return an {@link Iterator}
	/// that starts with Sunday, June 30, 2002 and ends with Saturday, August 3,
	/// 2002, returning a Calendar instance for each intermediate day.</p>
	/// <p>This method provides an iterator that returns Calendar objects.
	/// The days are progressed using {@link Calendar#add(int, int)}.</p>
	/// @param focus  the date to work with, not null.
	/// @param rangeStyle  the style constant to use. Must be one of
	/// {@link DateUtils#RANGE_MONTH_SUNDAY},
	/// {@link DateUtils#RANGE_MONTH_MONDAY},
	/// {@link DateUtils#RANGE_WEEK_SUNDAY},
	/// {@link DateUtils#RANGE_WEEK_MONDAY},
	/// {@link DateUtils#RANGE_WEEK_RELATIVE},
	/// {@link DateUtils#RANGE_WEEK_CENTER}.
	/// @return the date iterator, not null, not null.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws IllegalArgumentException if the rangeStyle is invalid.
	pub fn iterator(focus: &java::util::Date, range_style: i32) -> java::util::Iterator {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::iterator(&crate::org::apache::commons::lang3::time::date_utils::DateUtils::to_calendar(focus), range_style)?;
	}

	/// Constructs an {@link Iterator} over each day in a date
	/// range defined by a focus date and range style.
	/// <p>For instance, passing Thursday, July 4, 2002 and a
	/// {@code RANGE_MONTH_SUNDAY} will return an {@link Iterator}
	/// that starts with Sunday, June 30, 2002 and ends with Saturday, August 3,
	/// 2002, returning a Calendar instance for each intermediate day.</p>
	/// @param calendar  the date to work with, either {@link Date} or {@link Calendar}, not null.
	/// @param rangeStyle  the style constant to use. Must be one of the range
	/// styles listed for the {@link #iterator(Calendar, int)} method.
	/// @return the date iterator, not null.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws ClassCastException if the object type is not a {@link Date} or {@link Calendar}.
	pub fn iterator(calendar: &java::lang::Object, range_style: i32) -> java::util::Iterator {
		Objects::requireNonNull(calendar, "calendar");
		if java::lang::instance_of::<Date>(calendar) {
			return crate::org::apache::commons::lang3::time::date_utils::DateUtils::iterator(calendar as Date, range_style)?;
		}
		if java::lang::instance_of::<Calendar>(calendar) {
			return crate::org::apache::commons::lang3::time::date_utils::DateUtils::iterator(calendar as Calendar, range_style)?;
		}
		return Err(ClassCastException::new("Could not iterate based on " + calendar));
	}

	/// Internal calculation method.
	/// @param val  the calendar, not null.
	/// @param field  the field constant.
	/// @param modType  type to truncate, round or ceiling.
	/// @return the given calendar.
	/// @throws ArithmeticException if the year is over 280 million.
	fn modify(val: &java::util::Calendar, field: i32, mod_type: &crate::org::apache::commons::lang3::time::date_utils::ModifyType) -> java::util::Calendar {
		if val.get(Calendar::YEAR) > 280000000 {
			return Err(ArithmeticException::new("Calendar value too large for accurate calculations"));
		}
		if field == Calendar::MILLISECOND {
			return val;
		}
		// Fix for LANG-59 START
		// see https://issues.apache.org/jira/browse/LANG-59
		//
		// Manually truncate milliseconds, seconds and minutes, rather than using
		// Calendar methods.
		/* final */ let date: Date = val.getTime();
		let mut time: i64 = date.getTime();
		let mut done: bool = false;
		// truncate milliseconds
		/* final */ let millisecs: i32 = val.get(Calendar::MILLISECOND);
		if crate::org::apache::commons::lang3::time::date_utils::ModifyType::Truncate == mod_type || millisecs < 500 {
			time -= millisecs;
		}
		if field == Calendar::SECOND {
			done = true;
		}
		// truncate seconds
		/* final */ let seconds: i32 = val.get(Calendar::SECOND);
		if !done && (crate::org::apache::commons::lang3::time::date_utils::ModifyType::Truncate == mod_type || seconds < 30) {
			time = time - seconds * 1000;
		}
		if field == Calendar::MINUTE {
			done = true;
		}
		// truncate minutes
		/* final */ let minutes: i32 = val.get(Calendar::MINUTE);
		if !done && (crate::org::apache::commons::lang3::time::date_utils::ModifyType::Truncate == mod_type || minutes < 30) {
			time = time - minutes * 60000;
		}
		// reset time
		if date.getTime() != time {
			date.setTime(time);
			val.setTime(date);
		}
		// Fix for LANG-59 END
		let mut round_up: bool = false;
		for /* final */ a_field in crate::org::apache::commons::lang3::time::date_utils::fields {
			for /* final */ element in a_field {
				if element == field {
					//This is our field... we stop looping
					if mod_type == crate::org::apache::commons::lang3::time::date_utils::ModifyType::Ceiling || mod_type == crate::org::apache::commons::lang3::time::date_utils::ModifyType::Round && round_up {
						if field == crate::org::apache::commons::lang3::time::date_utils::DateUtils::SEMI_MONTH {
							//  we subtract 15 days and add 1 month
							if val.get(Calendar::DATE) == 1 {
								val.add(Calendar::DATE, 15);
							} else {
								val.add(Calendar::DATE, -15);
								val.add(Calendar::MONTH, 1);
							}
						// Fix for LANG-440 START
						} else if field == Calendar::AM_PM {
							//  we subtract 12 hours and add 1 day
							if val.get(Calendar::HOUR_OF_DAY) == 0 {
								val.add(Calendar::HOUR_OF_DAY, 12);
							} else {
								val.add(Calendar::HOUR_OF_DAY, -12);
								val.add(Calendar::DATE, 1);
							}
						// Fix for LANG-440 END
						} else {
							//We need at add one to this field since the
							//  last number causes us to round up
							val.add(a_field[0], 1);
						}
					}
					return val;
				}
			}
			//We have various fields that are not easy roundings
			let mut offset: i32 = 0;
			let mut offset_set: bool = false;
			//These are special types of fields that require different rounding rules
			match field {
				crate::org::apache::commons::lang3::time::date_utils::DateUtils::SEMI_MONTH => {
					if a_field[0] == Calendar::DATE {
						//If we're going to drop the DATE field's value,
						//  we want to do this our own way.
						//We need to subtract 1 since the date has a minimum of 1
						offset = val.get(Calendar::DATE) - 1;
						//  bottom half of the month and should stay accordingly.
						if offset >= 15 {
							offset -= 15;
						}
						//Record whether we're in the top or bottom half of that range
						round_up = offset > 7;
						offset_set = true;
					}
				},
				Calendar::AM_PM => {
					if a_field[0] == Calendar::HOUR_OF_DAY {
						//If we're going to drop the HOUR field's value,
						//  we want to do this our own way.
						offset = val.get(Calendar::HOUR_OF_DAY);
						if offset >= 12 {
							offset -= 12;
						}
						round_up = offset >= 6;
						offset_set = true;
					}
				},
				_ => {
				}
			}
			if !offset_set {
				/* final */ let min: i32 = val.getActualMinimum(a_field[0]);
				/* final */ let max: i32 = val.getActualMaximum(a_field[0]);
				//Calculate the offset from the minimum allowed value
				offset = val.get(a_field[0]) - min;
				//Set roundUp if this is more than halfway between the minimum and maximum
				round_up = offset > (max - min) / 2;
			}
			//We need to remove this field
			if offset != 0 {
				val.set(a_field[0], val.get(a_field[0]) - offset);
			}
		}
		return Err(IllegalArgumentException::new("The field " + field + " is not supported"));
	}

	/// Parses a string representing a date by trying a variety of different parsers,
	/// using the default date format symbols for the given locale.
	/// <p>The parse will try each parse pattern in turn.
	/// A parse is only deemed successful if it parses the whole of the input string.
	/// If no parse patterns match, a ParseException is thrown.</p>
	/// The parser will be lenient toward the parsed date.
	/// @param str  the date to parse, not null.
	/// @param locale the locale whose date format symbols should be used. If {@code null},
	/// the system locale is used (as per {@link #parseDate(String, String...)}).
	/// @param parsePatterns  the date format patterns to use, see SimpleDateFormat, not null.
	/// @return the parsed date.
	/// @throws NullPointerException if the date string or pattern array is null.
	/// @throws ParseException if none of the date patterns were suitable (or there were none).
	/// @since 3.2
	pub fn parse_date(str: &java::lang::String, locale: &java::util::Locale, parse_patterns: &[java::lang::String]) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::parse_date_with_leniency(str, locale, parse_patterns, true)?;
	}

	/// Parses a string representing a date by trying a variety of different parsers.
	/// <p>The parse will try each parse pattern in turn.
	/// A parse is only deemed successful if it parses the whole of the input string.
	/// If no parse patterns match, a ParseException is thrown.</p>
	/// The parser will be lenient toward the parsed date.
	/// @param str  the date to parse, not null.
	/// @param parsePatterns  the date format patterns to use, see SimpleDateFormat, not null.
	/// @return the parsed date.
	/// @throws NullPointerException if the date string or pattern array is null.
	/// @throws ParseException if none of the date patterns were suitable (or there were none).
	pub fn parse_date(str: &java::lang::String, parse_patterns: &[java::lang::String]) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::parse_date(str, null, parse_patterns)?;
	}

	/// Parses a string representing a date by trying a variety of different parsers,
	/// using the default date format symbols for the given locale.
	/// <p>The parse will try each parse pattern in turn.
	/// A parse is only deemed successful if it parses the whole of the input string.
	/// If no parse patterns match, a ParseException is thrown.</p>
	/// The parser parses strictly - it does not allow for dates such as "February 942, 1996".
	/// @param str  the date to parse, not null.
	/// @param locale the locale whose date format symbols should be used. If {@code null},
	/// the system locale is used (as per {@link #parseDateStrictly(String, String...)}).
	/// @param parsePatterns  the date format patterns to use, see SimpleDateFormat, not null.
	/// @return the parsed date.
	/// @throws NullPointerException if the date string or pattern array is null.
	/// @throws ParseException if none of the date patterns were suitable.
	/// @since 3.2
	pub fn parse_date_strictly(str: &java::lang::String, locale: &java::util::Locale, parse_patterns: &[java::lang::String]) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::parse_date_with_leniency(str, locale, parse_patterns, false)?;
	}

	/// Parses a string representing a date by trying a variety of different parsers.
	/// <p>The parse will try each parse pattern in turn.
	/// A parse is only deemed successful if it parses the whole of the input string.
	/// If no parse patterns match, a ParseException is thrown.</p>
	/// The parser parses strictly - it does not allow for dates such as "February 942, 1996".
	/// @param str  the date to parse, not null.
	/// @param parsePatterns  the date format patterns to use, see SimpleDateFormat, not null.
	/// @return the parsed date.
	/// @throws NullPointerException if the date string or pattern array is null.
	/// @throws ParseException if none of the date patterns were suitable.
	/// @since 2.5
	pub fn parse_date_strictly(str: &java::lang::String, parse_patterns: &[java::lang::String]) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::parse_date_strictly(str, null, parse_patterns)?;
	}

	/// Parses a string representing a date by trying a variety of different parsers.
	/// <p>The parse will try each parse pattern in turn.
	/// A parse is only deemed successful if it parses the whole of the input string.
	/// If no parse patterns match, a ParseException is thrown.</p>
	/// @param dateStr  the date to parse, not null.
	/// @param locale the locale to use when interpreting the pattern, can be null in which
	/// case the default system locale is used.
	/// @param parsePatterns  the date format patterns to use, see SimpleDateFormat, not null.
	/// @param lenient Specify whether or not date/time parsing is to be lenient.
	/// @return the parsed date.
	/// @throws NullPointerException if the date string or pattern array is null.
	/// @throws ParseException if none of the date patterns were suitable.
	/// @see java.util.Calendar#isLenient()
	fn parse_date_with_leniency(date_str: &java::lang::String, locale: &java::util::Locale, parse_patterns: &[java::lang::String], lenient: bool) -> java::util::Date {
		Objects::requireNonNull(date_str, "str");
		Objects::requireNonNull(parse_patterns, "parsePatterns");
		/* final */ let tz: TimeZone = TimeZone::getDefault();
		/* final */ let lcl: Locale = LocaleUtils::to_locale(locale);
		/* final */ let pos: ParsePosition = ParsePosition::new(0);
		/* final */ let calendar: Calendar = Calendar::getInstance(tz, lcl);
		calendar.setLenient(lenient);
		for /* final */ parse_pattern in parse_patterns {
			/* final */ let fdp: FastDateParser = FastDateParser::new(parse_pattern, tz, lcl);
			calendar.clear();
			let r0 = 'try0: {
				if fdp.parse(date_str, pos, calendar) && pos.getIndex() == date_str.length() {
					return calendar.getTime();
				}
				break 'try0 Ok(());
			};
			match r0 {
				Err(ignored) if java::lang::instance_of::<IllegalArgumentException>(ignored) => {// leniency is preventing calendar from being set
				},
				Err(_) => (),
				Ok(_) => (),
			}
			pos.setIndex(0);
		}
		break 'try0 Err(ParseException::new("Unable to parse the date: " + date_str, -1));
	}

	/// Rounds a date, leaving the field specified as the most
	/// significant field.
	/// <p>For example, if you had the date-time of 28 Mar 2002
	/// 13:45:01.231, if this was passed with HOUR, it would return
	/// 28 Mar 2002 14:00:00.000. If this was passed with MONTH, it
	/// would return 1 April 2002 0:00:00.000.</p>
	/// <p>For a date in a time zone that handles the change to daylight
	/// saving time, rounding to Calendar.HOUR_OF_DAY will behave as follows.
	/// Suppose daylight saving time begins at 02:00 on March 30. Rounding a
	/// date that crosses this time would produce the following values:
	/// </p>
	/// <ul>
	/// <li>March 30, 2003 01:10 rounds to March 30, 2003 01:00</li>
	/// <li>March 30, 2003 01:40 rounds to March 30, 2003 03:00</li>
	/// <li>March 30, 2003 02:10 rounds to March 30, 2003 03:00</li>
	/// <li>March 30, 2003 02:40 rounds to March 30, 2003 04:00</li>
	/// </ul>
	/// @param calendar  the date to work with, not null.
	/// @param field  the field from {@link Calendar} or {@code SEMI_MONTH}.
	/// @return the different rounded date, not null.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws ArithmeticException if the year is over 280 million.
	pub fn round(calendar: &java::util::Calendar, field: i32) -> java::util::Calendar {
		Objects::requireNonNull(calendar, "calendar");
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::modify(calendar.clone() as Calendar, field, crate::org::apache::commons::lang3::time::date_utils::ModifyType::Round)?;
	}

	/// Rounds a date, leaving the field specified as the most
	/// significant field.
	/// <p>For example, if you had the date-time of 28 Mar 2002
	/// 13:45:01.231, if this was passed with HOUR, it would return
	/// 28 Mar 2002 14:00:00.000. If this was passed with MONTH, it
	/// would return 1 April 2002 0:00:00.000.</p>
	/// <p>For a date in a time zone that handles the change to daylight
	/// saving time, rounding to Calendar.HOUR_OF_DAY will behave as follows.
	/// Suppose daylight saving time begins at 02:00 on March 30. Rounding a
	/// date that crosses this time would produce the following values:
	/// </p>
	/// <ul>
	/// <li>March 30, 2003 01:10 rounds to March 30, 2003 01:00</li>
	/// <li>March 30, 2003 01:40 rounds to March 30, 2003 03:00</li>
	/// <li>March 30, 2003 02:10 rounds to March 30, 2003 03:00</li>
	/// <li>March 30, 2003 02:40 rounds to March 30, 2003 04:00</li>
	/// </ul>
	/// @param date  the date to work with, not null.
	/// @param field  the field from {@link Calendar} or {@code SEMI_MONTH}.
	/// @return the different rounded date, not null.
	/// @throws NullPointerException if the date is null.
	/// @throws ArithmeticException if the year is over 280 million.
	pub fn round(date: &java::util::Date, field: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::modify(&crate::org::apache::commons::lang3::time::date_utils::DateUtils::to_calendar(date), field, crate::org::apache::commons::lang3::time::date_utils::ModifyType::Round)?.getTime();
	}

	/// Rounds a date, leaving the field specified as the most
	/// significant field.
	/// <p>For example, if you had the date-time of 28 Mar 2002
	/// 13:45:01.231, if this was passed with HOUR, it would return
	/// 28 Mar 2002 14:00:00.000. If this was passed with MONTH, it
	/// would return 1 April 2002 0:00:00.000.</p>
	/// <p>For a date in a time zone that handles the change to daylight
	/// saving time, rounding to Calendar.HOUR_OF_DAY will behave as follows.
	/// Suppose daylight saving time begins at 02:00 on March 30. Rounding a
	/// date that crosses this time would produce the following values:
	/// </p>
	/// <ul>
	/// <li>March 30, 2003 01:10 rounds to March 30, 2003 01:00</li>
	/// <li>March 30, 2003 01:40 rounds to March 30, 2003 03:00</li>
	/// <li>March 30, 2003 02:10 rounds to March 30, 2003 03:00</li>
	/// <li>March 30, 2003 02:40 rounds to March 30, 2003 04:00</li>
	/// </ul>
	/// @param date  the date to work with, either {@link Date} or {@link Calendar}, not null.
	/// @param field  the field from {@link Calendar} or {@code SEMI_MONTH}.
	/// @return the different rounded date, not null.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws ClassCastException if the object type is not a {@link Date} or {@link Calendar}.
	/// @throws ArithmeticException if the year is over 280 million.
	pub fn round(date: &java::lang::Object, field: i32) -> java::util::Date {
		Objects::requireNonNull(date, "date");
		if java::lang::instance_of::<Date>(date) {
			return crate::org::apache::commons::lang3::time::date_utils::DateUtils::round(date as Date, field)?;
		}
		if java::lang::instance_of::<Calendar>(date) {
			return crate::org::apache::commons::lang3::time::date_utils::DateUtils::round(date as Calendar, field)?.getTime();
		}
		return Err(ClassCastException::new("Could not round " + date));
	}

	/// Sets the specified field to a date returning a new object.
	/// This does not use a lenient calendar.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param calendarField  the {@link Calendar} field to set the amount to.
	/// @param amount the amount to set.
	/// @return a new {@link Date} set with the specified value.
	/// @throws NullPointerException if the date is null.
	/// @since 2.4
	fn set(date: &java::util::Date, calendar_field: i32, amount: i32) -> java::util::Date {
		crate::org::apache::commons::lang3::time::date_utils::DateUtils::validate_date_not_null(date);
		// getInstance() returns a new object, so this method is thread safe.
		/* final */ let c: Calendar = Calendar::getInstance();
		c.setLenient(false);
		c.setTime(date);
		c.set(calendar_field, amount);
		return c.getTime();
	}

	/// Sets the day of month field to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount the amount to set.
	/// @return a new {@link Date} set with the specified value.
	/// @throws NullPointerException if the date is null.
	/// @throws IllegalArgumentException if {@code amount} is not in the range
	/// {@code 1 <= amount <= 31}.
	/// @since 2.4
	pub fn set_days(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::set(date, Calendar::DAY_OF_MONTH, amount);
	}

	/// Sets the hours field to a date returning a new object.  Hours range
	/// from  0-23.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount the amount to set.
	/// @return a new {@link Date} set with the specified value.
	/// @throws NullPointerException if the date is null.
	/// @throws IllegalArgumentException if {@code amount} is not in the range
	/// {@code 0 <= amount <= 23}.
	/// @since 2.4
	pub fn set_hours(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::set(date, Calendar::HOUR_OF_DAY, amount);
	}

	/// Sets the milliseconds field to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount the amount to set.
	/// @return a new {@link Date} set with the specified value.
	/// @throws NullPointerException if the date is null.
	/// @throws IllegalArgumentException if {@code amount} is not in the range
	/// {@code 0 <= amount <= 999}.
	/// @since 2.4
	pub fn set_milliseconds(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::set(date, Calendar::MILLISECOND, amount);
	}

	/// Sets the minute field to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount the amount to set.
	/// @return a new {@link Date} set with the specified value.
	/// @throws NullPointerException if the date is null.
	/// @throws IllegalArgumentException if {@code amount} is not in the range
	/// {@code 0 <= amount <= 59}.
	/// @since 2.4
	pub fn set_minutes(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::set(date, Calendar::MINUTE, amount);
	}

	/// Sets the months field to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount the amount to set.
	/// @return a new {@link Date} set with the specified value.
	/// @throws NullPointerException if the date is null.
	/// @throws IllegalArgumentException if {@code amount} is not in the range
	/// {@code 0 <= amount <= 11}.
	/// @since 2.4
	pub fn set_months(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::set(date, Calendar::MONTH, amount);
	}

	/// Sets the seconds field to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount the amount to set.
	/// @return a new {@link Date} set with the specified value.
	/// @throws NullPointerException if the date is null.
	/// @throws IllegalArgumentException if {@code amount} is not in the range
	/// {@code 0 <= amount <= 59}.
	/// @since 2.4
	pub fn set_seconds(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::set(date, Calendar::SECOND, amount);
	}

	/// Sets the years field to a date returning a new object.
	/// The original {@link Date} is unchanged.
	/// @param date  the date, not null.
	/// @param amount the amount to set.
	/// @return a new {@link Date} set with the specified value.
	/// @throws NullPointerException if the date is null.
	/// @since 2.4
	pub fn set_years(date: &java::util::Date, amount: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::set(date, Calendar::YEAR, amount);
	}

	/// Converts a {@link Date} into a {@link Calendar}.
	/// @param date the date to convert to a Calendar.
	/// @return the created Calendar.
	/// @throws NullPointerException if null is passed in.
	/// @since 3.0
	pub fn to_calendar(date: &java::util::Date) -> java::util::Calendar {
		/* final */ let c: Calendar = Calendar::getInstance();
		c.setTime(&Objects::requireNonNull(date, "date"));
		return c;
	}

	/// Converts a {@link Date} of a given {@link TimeZone} into a {@link Calendar}.
	/// @param date the date to convert to a Calendar.
	/// @param tz the time zone of the {@code date}.
	/// @return the created Calendar.
	/// @throws NullPointerException if {@code date} or {@code tz} is null.
	pub fn to_calendar(date: &java::util::Date, tz: &java::util::TimeZone) -> java::util::Calendar {
		/* final */ let c: Calendar = Calendar::getInstance(tz);
		c.setTime(&Objects::requireNonNull(date, "date"));
		return c;
	}

	/// Converts a {@link Date} to a {@link LocalDateTime}.
	/// @param date the Date to convert, not null.
	/// @return a new LocalDateTime.
	/// @since 3.19.0
	pub fn to_local_date_time(date: &java::util::Date) -> java::time::LocalDateTime {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::to_local_date_time(date, &TimeZone::getDefault());
	}

	/// Converts a {@link Date} to a {@link LocalDateTime}.
	/// @param date     the Date to convert to a LocalDateTime, not null.
	/// @param timeZone the time zone, null maps to to the default time zone.
	/// @return a new LocalDateTime.
	/// @since 3.19.0
	pub fn to_local_date_time(date: &java::util::Date, time_zone: &java::util::TimeZone) -> java::time::LocalDateTime {
		return LocalDateTime::ofInstant(&date.toInstant(), &crate::org::apache::commons::lang3::time::date_utils::DateUtils::to_zone_id(time_zone));
	}

	/// Converts a {@link Date} to a {@link OffsetDateTime}.
	/// @param date the Date to convert, not null.
	/// @return a new OffsetDateTime.
	/// @since 3.19.0
	pub fn to_offset_date_time(date: &java::util::Date) -> java::time::OffsetDateTime {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::to_offset_date_time(date, &TimeZone::getDefault());
	}

	/// Converts a {@link Date} to a {@link OffsetDateTime}.
	/// @param date     the Date to convert to a OffsetDateTime, not null.
	/// @param timeZone the time zone, null maps to to the default time zone.
	/// @return a new OffsetDateTime.
	/// @since 3.19.0
	pub fn to_offset_date_time(date: &java::util::Date, time_zone: &java::util::TimeZone) -> java::time::OffsetDateTime {
		return OffsetDateTime::ofInstant(&date.toInstant(), &crate::org::apache::commons::lang3::time::date_utils::DateUtils::to_zone_id(time_zone));
	}

	/// Converts a {@link Date} to a {@link ZonedDateTime}.
	/// @param date the Date to convert, not null.
	/// @return a new ZonedDateTime.
	/// @since 3.19.0
	pub fn to_zoned_date_time(date: &java::util::Date) -> java::time::ZonedDateTime {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::to_zoned_date_time(date, &TimeZone::getDefault());
	}

	/// Converts a {@link Date} to a {@link ZonedDateTime}.
	/// @param date     the Date to convert to a ZonedDateTime, not null.
	/// @param timeZone the time zone, null maps to to the default time zone.
	/// @return a new ZonedDateTime.
	/// @since 3.19.0
	pub fn to_zoned_date_time(date: &java::util::Date, time_zone: &java::util::TimeZone) -> java::time::ZonedDateTime {
		return ZonedDateTime::ofInstant(&date.toInstant(), &crate::org::apache::commons::lang3::time::date_utils::DateUtils::to_zone_id(time_zone));
	}

	fn to_zone_id(time_zone: &java::util::TimeZone) -> java::time::ZoneId {
		return TimeZones::to_time_zone(time_zone).toZoneId();
	}

	/// Truncates a date, leaving the field specified as the most
	/// significant field.
	/// <p>For example, if you had the date-time of 28 Mar 2002
	/// 13:45:01.231, if you passed with HOUR, it would return 28 Mar
	/// 2002 13:00:00.000.  If this was passed with MONTH, it would
	/// return 1 Mar 2002 0:00:00.000.</p>
	/// @param date  the date to work with, not null.
	/// @param field  the field from {@link Calendar} or {@code SEMI_MONTH}.
	/// @return the different truncated date, not null.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws ArithmeticException if the year is over 280 million.
	pub fn truncate(date: &java::util::Calendar, field: i32) -> java::util::Calendar {
		Objects::requireNonNull(date, "date");
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::modify(date.clone() as Calendar, field, crate::org::apache::commons::lang3::time::date_utils::ModifyType::Truncate)?;
	}

	/// Truncates a date, leaving the field specified as the most
	/// significant field.
	/// <p>For example, if you had the date-time of 28 Mar 2002
	/// 13:45:01.231, if you passed with HOUR, it would return 28 Mar
	/// 2002 13:00:00.000.  If this was passed with MONTH, it would
	/// return 1 Mar 2002 0:00:00.000.</p>
	/// @param date  the date to work with, not null.
	/// @param field  the field from {@link Calendar} or {@code SEMI_MONTH}.
	/// @return the different truncated date, not null.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws ArithmeticException if the year is over 280 million.
	pub fn truncate(date: &java::util::Date, field: i32) -> java::util::Date {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::modify(&crate::org::apache::commons::lang3::time::date_utils::DateUtils::to_calendar(date), field, crate::org::apache::commons::lang3::time::date_utils::ModifyType::Truncate)?.getTime();
	}

	/// Truncates a date, leaving the field specified as the most
	/// significant field.
	/// <p>For example, if you had the date-time of 28 Mar 2002
	/// 13:45:01.231, if you passed with HOUR, it would return 28 Mar
	/// 2002 13:00:00.000.  If this was passed with MONTH, it would
	/// return 1 Mar 2002 0:00:00.000.</p>
	/// @param date  the date to work with, either {@link Date} or {@link Calendar}, not null.
	/// @param field  the field from {@link Calendar} or {@code SEMI_MONTH}.
	/// @return the different truncated date, not null.
	/// @throws NullPointerException if the date is {@code null}.
	/// @throws ClassCastException if the object type is not a {@link Date} or {@link Calendar}.
	/// @throws ArithmeticException if the year is over 280 million.
	pub fn truncate(date: &java::lang::Object, field: i32) -> java::util::Date {
		Objects::requireNonNull(date, "date");
		if java::lang::instance_of::<Date>(date) {
			return crate::org::apache::commons::lang3::time::date_utils::DateUtils::truncate(date as Date, field)?;
		}
		if java::lang::instance_of::<Calendar>(date) {
			return crate::org::apache::commons::lang3::time::date_utils::DateUtils::truncate(date as Calendar, field)?.getTime();
		}
		return Err(ClassCastException::new("Could not truncate " + date));
	}

	/// Determines how two calendars compare up to no more than the specified
	/// most significant field.
	/// @param cal1 the first calendar, not {@code null}.
	/// @param cal2 the second calendar, not {@code null}.
	/// @param field the field from {@link Calendar}.
	/// @return a negative integer, zero, or a positive integer as the first
	/// calendar is less than, equal to, or greater than the second.
	/// @throws NullPointerException if any argument is {@code null}.
	/// @see #truncate(Calendar, int)
	/// @see #truncatedCompareTo(Date, Date, int)
	/// @since 3.0
	pub fn truncated_compare_to(cal1: &java::util::Calendar, cal2: &java::util::Calendar, field: i32) -> i32 {
		/* final */ let truncated_cal1: Calendar = crate::org::apache::commons::lang3::time::date_utils::DateUtils::truncate(cal1, field)?;
		/* final */ let truncated_cal2: Calendar = crate::org::apache::commons::lang3::time::date_utils::DateUtils::truncate(cal2, field)?;
		return truncated_cal1.compareTo(truncated_cal2);
	}

	/// Determines how two dates compare up to no more than the specified
	/// most significant field.
	/// @param date1 the first date, not {@code null}.
	/// @param date2 the second date, not {@code null}.
	/// @param field the field from {@link Calendar}.
	/// @return a negative integer, zero, or a positive integer as the first
	/// date is less than, equal to, or greater than the second.
	/// @throws NullPointerException if any argument is {@code null}.
	/// @see #truncate(Calendar, int)
	/// @see #truncatedCompareTo(Date, Date, int)
	/// @since 3.0
	pub fn truncated_compare_to(date1: &java::util::Date, date2: &java::util::Date, field: i32) -> i32 {
		/* final */ let truncated_date1: Date = crate::org::apache::commons::lang3::time::date_utils::DateUtils::truncate(date1, field)?;
		/* final */ let truncated_date2: Date = crate::org::apache::commons::lang3::time::date_utils::DateUtils::truncate(date2, field)?;
		return truncated_date1.compareTo(truncated_date2);
	}

	/// Determines if two calendars are equal up to no more than the specified
	/// most significant field.
	/// @param cal1 the first calendar, not {@code null}.
	/// @param cal2 the second calendar, not {@code null}.
	/// @param field the field from {@link Calendar}.
	/// @return {@code true} if equal; otherwise {@code false}.
	/// @throws NullPointerException if any argument is {@code null}.
	/// @see #truncate(Calendar, int)
	/// @see #truncatedEquals(Date, Date, int)
	/// @since 3.0
	pub fn truncated_equals(cal1: &java::util::Calendar, cal2: &java::util::Calendar, field: i32) -> bool {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::truncated_compare_to(cal1, cal2, field)? == 0;
	}

	/// Determines if two dates are equal up to no more than the specified
	/// most significant field.
	/// @param date1 the first date, not {@code null}.
	/// @param date2 the second date, not {@code null}.
	/// @param field the field from {@link Calendar}.
	/// @return {@code true} if equal; otherwise {@code false}.
	/// @throws NullPointerException if any argument is {@code null}.
	/// @see #truncate(Date, int)
	/// @see #truncatedEquals(Calendar, Calendar, int)
	/// @since 3.0
	pub fn truncated_equals(date1: &java::util::Date, date2: &java::util::Date, field: i32) -> bool {
		return crate::org::apache::commons::lang3::time::date_utils::DateUtils::truncated_compare_to(date1, date2, field)? == 0;
	}

	/// @param date Date to validate.
	/// @throws NullPointerException if {@code date == null}
	fn validate_date_not_null(date: &java::util::Date) {
		Objects::requireNonNull(date, "date");
	}

	pub fn new() -> crate::org::apache::commons::lang3::time::date_utils::DateUtils {
		let mut self_ = DateUtils;
	// empty
		self_
	}
}

static fields: &[&[i32]] = &[&[Calendar::MILLISECOND], &[Calendar::SECOND], &[Calendar::MINUTE], &[Calendar::HOUR_OF_DAY, Calendar::HOUR], &[Calendar::DATE, Calendar::DAY_OF_MONTH, Calendar::AM_PM], &[Calendar::MONTH, crate::org::apache::commons::lang3::time::date_utils::DateUtils::SEMI_MONTH], &[Calendar::YEAR], &[Calendar::ERA]];

/// Date iterator.
struct DateIterator {
	end_final: java::util::Calendar,
	spot: java::util::Calendar,
}

impl DateIterator {
	fn new(start_final: &java::util::Calendar, end_final: &java::util::Calendar) -> crate::org::apache::commons::lang3::time::date_utils::DateIterator {
		let mut self_ = DateIterator {
			end_final: null,
			spot: null,
		};

		self_.endFinal = end_final;
		self_.spot = start_final;
		self_.spot.add(Calendar::DATE, -1);
		self_
	}

	/// Has the iterator not reached the end date yet?
	/// @return {@code true} if the iterator has yet to reach the end date.
	pub fn has_next(&self) -> bool {
		return self.spot.before(self.end_final);
	}

	/// Returns the next calendar in the iteration.
	/// @return Object calendar for the next date.
	pub fn next(&self) -> java::util::Calendar {
		if self.spot.equals(self.end_final) {
			return Err(NoSuchElementException::new());
		}
		self.spot.add(Calendar::DATE, 1);
		return self.spot.clone() as Calendar;
	}

	/// Always throws UnsupportedOperationException.
	/// @throws UnsupportedOperationException Always thrown.
	/// @see java.util.Iterator#remove()
	pub fn remove(&self) /* thrown(java.lang.UnsupportedOperationException) */ {
		return Err(UnsupportedOperationException::new());
	}
}

impl java::util::Iterator for DateIterator {}

/// Calendar modification types.
enum ModifyType {
	Truncate,
	Round,
	Ceiling
}