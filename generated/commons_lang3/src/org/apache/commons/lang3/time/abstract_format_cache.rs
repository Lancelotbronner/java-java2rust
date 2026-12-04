use java::text::DateFormat;
use java::text::Format;
use java::text::SimpleDateFormat;
use java::util::Arrays;
use java::util::Locale;
use java::util::Objects;
use java::util::TimeZone;
use java::util::concurrent::ConcurrentHashMap;
use java::util::concurrent::ConcurrentMap;
use crate::org::apache::commons::lang3::locale_utils::LocaleUtils;

// TODO: Before making public move from getDateTimeInstance(Integer, ...) to int; or some other approach.
struct AbstractFormatCache<F: java::text::Format> {
	instance_cache: java::util::concurrent::ConcurrentMap = ConcurrentHashMap::new(7),
}

impl<F: java::text::Format> AbstractFormatCache {
	const NONE: i32 = -1;

	/// Clears the cache.
	fn clear() {
		crate::org::apache::commons::lang3::time::abstract_format_cache::dateTimeInstanceCache.clear();
	}

	/// Gets a date/time format for the specified styles and locale.
	/// @param dateStyle  date style: FULL, LONG, MEDIUM, or SHORT, null indicates no date in format.
	/// @param timeStyle  time style: FULL, LONG, MEDIUM, or SHORT, null indicates no time in format.
	/// @param locale  The non-null locale of the desired format.
	/// @return a localized standard date/time format.
	/// @throws IllegalArgumentException if the Locale has no date/time pattern defined.
	// package protected, for access from test code; do not make public or protected
	fn get_pattern_for_style(date_style: &java::lang::Integer, time_style: &java::lang::Integer, locale: &java::util::Locale) -> java::lang::String {
		/* final */ let safe_locale: Locale = LocaleUtils::to_locale(locale);
		/* final */ let key: ArrayKey = ArrayKey::new(date_style, time_style, safe_locale);
		return crate::org::apache::commons::lang3::time::abstract_format_cache::dateTimeInstanceCache.computeIfAbsent(key, |k| {
			let r0 = 'try0: {
				/* final */ let mut formatter: DateFormat;
				if date_style == null {
					formatter = DateFormat::getTimeInstance(&time_style.intValue(), safe_locale);
				} else if time_style == null {
					formatter = DateFormat::getDateInstance(&date_style.intValue(), safe_locale);
				} else {
					formatter = DateFormat::getDateTimeInstance(&date_style.intValue(), &time_style.intValue(), safe_locale);
				}
				return (formatter as SimpleDateFormat).toPattern();
				break 'try0 Ok(());
			};
			match r0 {
				Err(ex) if java::lang::instance_of::<ClassCastException>(ex) => {
					break 'try0 Err(IllegalArgumentException::new("No date time pattern for locale: " + safe_locale));
				},
				Err(_) => (),
				Ok(_) => {
					return (formatter as SimpleDateFormat).toPattern();
				}
			}
		});
	}

	/// Clears the cache.
	fn clear_instance(&self) {
		self.instance_cache.clear();
	}

	/// Create a format instance using the specified pattern, time zone
	/// and locale.
	/// @param pattern  {@link java.text.SimpleDateFormat} compatible pattern, this will not be null.
	/// @param timeZone  time zone, this will not be null.
	/// @param locale  locale, this will not be null.
	/// @return a pattern based date/time formatter.
	/// @throws IllegalArgumentException if pattern is invalid or {@code null}.
	fn create_instance(&self, pattern: &java::lang::String, time_zone: &java::util::TimeZone, locale: &java::util::Locale) -> F {}

	/// Gets a date formatter instance using the specified style,
	/// time zone and locale.
	/// @param dateStyle  date style: FULL, LONG, MEDIUM, or SHORT.
	/// @param timeZone  optional time zone, overrides time zone of formatted date, null means use default Locale.
	/// @param locale  optional locale, overrides system locale.
	/// @return a localized standard date/time formatter.
	/// @throws IllegalArgumentException if the Locale has no date/time pattern defined.
	// package protected, for access from FastDateFormat; do not make public or protected
	fn get_date_instance(&self, date_style: i32, time_zone: &java::util::TimeZone, locale: &java::util::Locale) -> F {
		return self.get_date_time_instance(&Integer::valueOf(date_style), null, time_zone, locale);
	}

	/// Gets a date/time formatter instance using the specified style,
	/// time zone and locale.
	/// @param dateStyle  date style: FULL, LONG, MEDIUM, or SHORT.
	/// @param timeStyle  time style: FULL, LONG, MEDIUM, or SHORT.
	/// @param timeZone  optional time zone, overrides time zone of formatted date, null means use default Locale.
	/// @param locale  optional locale, overrides system locale.
	/// @return a localized standard date/time formatter.
	/// @throws IllegalArgumentException if the Locale has no date/time pattern defined.
	// package protected, for access from FastDateFormat; do not make public or protected
	fn get_date_time_instance(&self, date_style: i32, time_style: i32, time_zone: &java::util::TimeZone, locale: &java::util::Locale) -> F {
		return self.get_date_time_instance(&Integer::valueOf(date_style), &Integer::valueOf(time_style), time_zone, locale);
	}

	/// Gets a date/time formatter instance using the specified style,
	/// time zone and locale.
	/// @param dateStyle  date style: FULL, LONG, MEDIUM, or SHORT, null indicates no date in format.
	/// @param timeStyle  time style: FULL, LONG, MEDIUM, or SHORT, null indicates no time in format.
	/// @param timeZone  optional time zone, overrides time zone of formatted date, null means use default Locale.
	/// @param locale  optional locale, overrides system locale.
	/// @return a localized standard date/time formatter.
	/// @throws IllegalArgumentException if the Locale has no date/time pattern defined.
	// This must remain private, see LANG-884
	fn get_date_time_instance(&self, date_style: &java::lang::Integer, time_style: &java::lang::Integer, time_zone: &java::util::TimeZone, locale: &mut java::util::Locale) -> F {
		locale = LocaleUtils::to_locale(locale);
		return self.get_instance(&crate::org::apache::commons::lang3::time::abstract_format_cache::AbstractFormatCache::get_pattern_for_style(date_style, time_style, locale), time_zone, locale);
	}

	/// Gets a formatter instance using the default pattern in the
	/// default time zone and locale.
	/// @return a date/time formatter.
	pub fn get_instance(&self) -> F {
		return self.get_date_time_instance(DateFormat::SHORT, DateFormat::SHORT, &TimeZone::getDefault(), &Locale::getDefault());
	}

	/// Gets a formatter instance using the specified pattern, time zone
	/// and locale.
	/// @param pattern  {@link java.text.SimpleDateFormat} compatible pattern, non-null.
	/// @param timeZone  the time zone, null means use the default TimeZone.
	/// @param locale  the locale, null means use the default Locale.
	/// @return a pattern based date/time formatter.
	/// @throws NullPointerException if pattern is {@code null}.
	/// @throws IllegalArgumentException if pattern is invalid.
	pub fn get_instance(&self, pattern: &java::lang::String, time_zone: &java::util::TimeZone, locale: &java::util::Locale) -> F {
		Objects::requireNonNull(pattern, "pattern");
		/* final */ let actual_time_zone: TimeZone = TimeZones::to_time_zone(time_zone);
		/* final */ let actual_locale: Locale = LocaleUtils::to_locale(locale);
		/* final */ let key: ArrayKey = ArrayKey::new(pattern, actual_time_zone, actual_locale);
		return self.instance_cache.computeIfAbsent(key, |k| self.create_instance(pattern, actual_time_zone, actual_locale));
	}

	/// Gets a time formatter instance using the specified style,
	/// time zone and locale.
	/// @param timeStyle  time style: FULL, LONG, MEDIUM, or SHORT.
	/// @param timeZone  optional time zone, overrides time zone of formatted date, null means use default Locale.
	/// @param locale  optional locale, overrides system locale.
	/// @return a localized standard date/time formatter.
	/// @throws IllegalArgumentException if the Locale has no date/time pattern defined.
	// package protected, for access from FastDateFormat; do not make public or protected
	fn get_time_instance(&self, time_style: i32, time_zone: &java::util::TimeZone, locale: &java::util::Locale) -> F {
		return self.get_date_time_instance(null, &Integer::valueOf(time_style), time_zone, locale);
	}
}

static dateTimeInstanceCache: java::util::concurrent::ConcurrentMap = ConcurrentHashMap::new(7);

/// Helper class to hold multipart Map keys as arrays.
struct ArrayKey {
	keys: &[java::lang::Object],
	hash_code: i32,
}

impl ArrayKey {
	fn new(keys: &[java::lang::Object]) -> crate::org::apache::commons::lang3::time::abstract_format_cache::ArrayKey {
		let mut self_ = ArrayKey {
			keys: null,
			hash_code: 0,
		};

		self_.keys = keys;
		self_.hashCode = Objects::hash(keys);
		self_
	}

	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if self == obj {
			return true;
		}
		if obj == null {
			return false;
		}
		if self.getClass() != obj.getClass() {
			return false;
		}
		/* final */ let other: ArrayKey = obj as ArrayKey;
		return Arrays::deepEquals(self.keys, other.keys);
	}

	pub fn hash_code(&self) -> i32 {
		return self.hash_code;
	}
}