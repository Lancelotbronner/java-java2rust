use java::time::LocalDate;
use java::time::LocalDateTime;
use java::time::OffsetDateTime;
use java::time::ZoneId;
use java::time::ZonedDateTime;
use java::util::Calendar;
use java::util::Locale;
use java::util::Locale::Category;
use java::util::Map;
use java::util::Objects;

/// Helps use {@link Calendar}s.
/// @since 3.10
pub struct CalendarUtils {
	calendar: java::util::Calendar,
	locale: java::util::Locale,
}

impl CalendarUtils {
	/// Creates a new instance based on the current time in the default time zone with the default {@link Category#FORMAT} locale.
	/// @return a new instance.
	/// @since 3.14.0
	pub fn get_instance() -> crate::org::apache::commons::lang3::time::calendar_utils::CalendarUtils {
		return CalendarUtils::new(&Calendar::getInstance());
	}

	/// Gets a CalendarUtils using the default time zone and specified locale. The {@code CalendarUtils} returned is based on the current time in the
	/// default time zone with the given locale.
	/// @param locale the locale for the week data
	/// @return a Calendar.
	fn get_instance(locale: &java::util::Locale) -> crate::org::apache::commons::lang3::time::calendar_utils::CalendarUtils {
		return CalendarUtils::new(&Calendar::getInstance(locale), locale);
	}

	/// Converts a Calendar to a LocalDateTime.
	/// @param calendar the Calendar to convert.
	/// @return a LocalDateTime.
	/// @since 3.17.0
	pub fn to_local_date_time(calendar: &java::util::Calendar) -> java::time::LocalDateTime {
		return LocalDateTime::ofInstant(&calendar.toInstant(), &crate::org::apache::commons::lang3::time::calendar_utils::CalendarUtils::to_zone_id(calendar));
	}

	/// Converts a Calendar to a OffsetDateTime.
	/// @param calendar the Calendar to convert.
	/// @return a OffsetDateTime.
	/// @since 3.17.0
	pub fn to_offset_date_time(calendar: &java::util::Calendar) -> java::time::OffsetDateTime {
		return OffsetDateTime::ofInstant(&calendar.toInstant(), &crate::org::apache::commons::lang3::time::calendar_utils::CalendarUtils::to_zone_id(calendar));
	}

	/// Converts a Calendar to a ZonedDateTime.
	/// @param calendar the Calendar to convert.
	/// @return a ZonedDateTime.
	/// @since 3.17.0
	pub fn to_zoned_date_time(calendar: &java::util::Calendar) -> java::time::ZonedDateTime {
		return ZonedDateTime::ofInstant(&calendar.toInstant(), &crate::org::apache::commons::lang3::time::calendar_utils::CalendarUtils::to_zone_id(calendar));
	}

	fn to_zone_id(calendar: &java::util::Calendar) -> java::time::ZoneId {
		return calendar.getTimeZone().toZoneId();
	}

	pub fn new(calendar: &java::util::Calendar) -> crate::org::apache::commons::lang3::time::calendar_utils::CalendarUtils {
		let mut self_ = CalendarUtils::new(calendar, &Locale::getDefault());
		self_
	}

	fn new(calendar: &java::util::Calendar, locale: &java::util::Locale) -> crate::org::apache::commons::lang3::time::calendar_utils::CalendarUtils {
		let mut self_ = CalendarUtils {
			calendar: null,
			locale: null,
		};

		self_.calendar = Objects::requireNonNull(calendar, "calendar");
		self_.locale = Objects::requireNonNull(locale, "locale");
		self_
	}

	/// Gets the current day of month.
	/// @return the current day of month.
	pub fn get_day_of_month(&self) -> i32 {
		return self.calendar.get(Calendar::DAY_OF_MONTH);
	}

	/// Gets the current day of year.
	/// @return the current day of year.
	/// @since 3.13.0
	pub fn get_day_of_year(&self) -> i32 {
		return self.calendar.get(Calendar::DAY_OF_YEAR);
	}

	/// Gets the current month.
	/// @return the current month.
	pub fn get_month(&self) -> i32 {
		return self.calendar.get(Calendar::MONTH);
	}

	/// Gets month names in the requested style.
	/// @param style Must be a valid {@link Calendar#getDisplayNames(int, int, Locale)} month style.
	/// @return Styled names of months
	fn get_month_display_names(&self, style: i32) -> &[java::lang::String] {
		// Unfortunately standalone month names are not available in DateFormatSymbols,
		// so we have to extract them.
		/* final */ let display_names: Map = self.calendar.getDisplayNames(Calendar::MONTH, style, self.locale);
		if display_names == null {
			unimplemented!();
		}
		/* final */ let month_names: [Option<String>; display_names.size()] = [None; display_names.size()];
		display_names.forEach(|k, v| month_names[v] = k);
		return month_names;
	}

	/// Gets full standalone month names as used in "LLLL" date formatting.
	/// @return Long names of months
	fn get_standalone_long_month_names(&self) -> &[java::lang::String] {
		return self.get_month_display_names(Calendar::LONG_STANDALONE);
	}

	/// Gets short standalone month names as used in "LLLL" date formatting.
	/// @return Short names of months
	fn get_standalone_short_month_names(&self) -> &[java::lang::String] {
		return self.get_month_display_names(Calendar::SHORT_STANDALONE);
	}

	/// Gets the current year.
	/// @return the current year.
	pub fn get_year(&self) -> i32 {
		return self.calendar.get(Calendar::YEAR);
	}

	/// Converts this instance to a {@link LocalDate}.
	/// @return a LocalDate.
	/// @since 3.18.0
	pub fn to_local_date(&self) -> java::time::LocalDate {
		return self.to_local_date_time().toLocalDate();
	}

	/// Converts this instance to a {@link LocalDateTime}.
	/// @return a LocalDateTime.
	/// @since 3.17.0
	pub fn to_local_date_time(&self) -> java::time::LocalDateTime {
		return crate::org::apache::commons::lang3::time::calendar_utils::CalendarUtils::to_local_date_time(self.calendar);
	}

	/// Converts this instance to a {@link OffsetDateTime}.
	/// @return a OffsetDateTime.
	/// @since 3.17.0
	pub fn to_offset_date_time(&self) -> java::time::OffsetDateTime {
		return crate::org::apache::commons::lang3::time::calendar_utils::CalendarUtils::to_offset_date_time(self.calendar);
	}

	/// Converts this instance to a {@link ZonedDateTime}.
	/// @return a ZonedDateTime.
	/// @since 3.17.0
	pub fn to_zoned_date_time(&self) -> java::time::ZonedDateTime {
		return crate::org::apache::commons::lang3::time::calendar_utils::CalendarUtils::to_zoned_date_time(self.calendar);
	}
}

pub static INSTANCE: crate::org::apache::commons::lang3::time::calendar_utils::CalendarUtils = crate::org::apache::commons::lang3::time::calendar_utils::CalendarUtils::get_instance();