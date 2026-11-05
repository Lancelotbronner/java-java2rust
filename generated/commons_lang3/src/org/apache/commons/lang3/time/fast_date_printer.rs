use java::io::IOException;
use java::io::ObjectInputStream;
use java::io::Serializable;
use java::text::DateFormat;
use java::text::DateFormatSymbols;
use java::text::FieldPosition;
use java::text::SimpleDateFormat;
use java::util::ArrayList;
use java::util::Calendar;
use java::util::Date;
use java::util::List;
use java::util::Locale;
use java::util::TimeZone;
use java::util::concurrent::ConcurrentHashMap;
use java::util::concurrent::ConcurrentMap;
use crate::org::apache::commons::lang3::char_utils::CharUtils;
use crate::org::apache::commons::lang3::class_utils::ClassUtils;
use crate::org::apache::commons::lang3::locale_utils::LocaleUtils;
use crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils;

/// FastDatePrinter is a fast and thread-safe version of
/// {@link java.text.SimpleDateFormat}.
/// <p>To obtain a FastDatePrinter, use {@link FastDateFormat#getInstance(String, TimeZone, Locale)}
/// or another variation of the factory methods of {@link FastDateFormat}.</p>
/// <p>Since FastDatePrinter is thread safe, you can use a static member instance:</p>
/// {@code
/// private static final DatePrinter DATE_PRINTER = FastDateFormat.getInstance("yyyy-MM-dd");
/// }
/// <p>This class can be used as a direct replacement to
/// {@link SimpleDateFormat} in most formatting situations.
/// This class is especially useful in multi-threaded server environments.
/// {@link SimpleDateFormat} is not thread-safe in any JDK version,
/// nor will it be as Sun have closed the bug/RFE.
/// </p>
/// <p>Only formatting is supported by this class, but all patterns are compatible with
/// SimpleDateFormat (except time zones and some year patterns - see below).</p>
/// <p>Java 1.4 introduced a new pattern letter, {@code 'Z'}, to represent
/// time zones in RFC822 format (for example, {@code +0800} or {@code -1100}).
/// This pattern letter can be used here (on all JDK versions).</p>
/// <p>In addition, the pattern {@code 'ZZ'} has been made to represent
/// ISO 8601 extended format time zones (for example, {@code +08:00} or {@code -11:00}).
/// This introduces a minor incompatibility with Java 1.4, but at a gain of
/// useful functionality.</p>
/// <p>Starting with JDK7, ISO 8601 support was added using the pattern {@code 'X'}.
/// To maintain compatibility, {@code 'ZZ'} will continue to be supported, but using
/// one of the {@code 'X'} formats is recommended.
/// <p>Javadoc cites for the year pattern: <i>For formatting, if the number of
/// pattern letters is 2, the year is truncated to 2 digits; otherwise it is
/// interpreted as a number.</i> Starting with Java 1.7 a pattern of 'Y' or
/// 'YYY' will be formatted as '2003', while it was '03' in former Java
/// versions. FastDatePrinter implements the behavior of Java 7.</p>
/// @since 3.2
/// @see FastDateParser
pub struct FastDatePrinter {
	pattern: java::lang::String,
	time_zone: java::util::TimeZone,
	locale: java::util::Locale,
	rules: &[crate::org::apache::commons::lang3::time::fast_date_printer::Rule],
	max_length_estimate: i32,
}

impl FastDatePrinter {
	const serialVersionUID: i64 = 1;

	pub const FULL: i32 = DateFormat::FULL;

	pub const LONG: i32 = DateFormat::LONG;

	pub const MEDIUM: i32 = DateFormat::MEDIUM;

	pub const SHORT: i32 = DateFormat::SHORT;

	const MAX_DIGITS: i32 = 10;

	// A lot of the speed in this class comes from caching, but some comes
	// from the special int to StringBuffer conversion.
	//
	// The following produces a padded 2-digit number:
	//   buffer.append((char)(value / 10 + '0'));
	//   buffer.append((char)(value % 10 + '0'));
	//
	// Note that the fastest append to StringBuffer is a single char (used here).
	// Note that Integer.toString() is not called, the conversion is simply
	// taking the value and adding (mathematically) the ASCII value for '0'.
	// So, don't change this code! It works and is very fast.
	/// Appends two digits to the given buffer.
	/// @param buffer the buffer to append to.
	/// @param value the value to append digits from.
	/// @throws IOException If an I/O error occurs.
	fn append_digits(buffer: &java::lang::Appendable, value: i32) /* thrown(java.io.IOException) */ {
		buffer.append((value / 10 + '0') as char);
		buffer.append((value % 10 + '0') as char);
	}

	/// Appends all digits to the given buffer.
	/// @param buffer the buffer to append to.
	/// @param value the value to append digits from.
	/// @param minFieldWidth Minimum field width.
	/// @throws IOException If an I/O error occurs.
	fn append_full_digits(buffer: &java::lang::Appendable, mut value: i32, mut min_field_width: i32) /* thrown(java.io.IOException) */ {
		// see LANG-1248
		if value < 10000 {
			// less memory allocation path works for four digits or less
			let mut n_digits: i32 = 4;
			if value < 1000 {
				n_digits -= 1;
				if value < 100 {
					n_digits -= 1;
					if value < 10 {
						n_digits -= 1;
					}
				}
			}
			// left zero pad
			for i in ((0 + 1)..(minFieldWidth - nDigits + 1)).rev() {
				buffer.append('0');
			}
			match n_digits {
				4 => {
					buffer.append((value / 1000 + '0') as char);
					value %= 1000;
				},
				// falls-through
				3 => {
					if value >= 100 {
						buffer.append((value / 100 + '0') as char);
						value %= 100;
					} else {
						buffer.append('0');
					}
				},
				// falls-through
				2 => {
					if value >= 10 {
						buffer.append((value / 10 + '0') as char);
						value %= 10;
					} else {
						buffer.append('0');
					}
				},
				// falls-through
				1 => buffer.append((value + '0') as char),
			}
		} else {
			// more memory allocation path works for any digits
			// build up decimal representation in reverse
			/* final */ let work: [Option<char>; crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::MAX_DIGITS] = [None; crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::MAX_DIGITS];
			let mut digit: i32 = 0;
			while value != 0 {
				work[{ let digit_ = digit; digit += 1; digit_ }] = (value % 10 + '0') as char;
				value /= 10;
			}
			// pad with zeros
			while digit < min_field_width {
				buffer.append('0');
				min_field_width -= 1;
			}
			// reverse
			while { digit -= 1; digit } >= 0 {
				buffer.append(work[digit]);
			}
		}
	}

	fn clear() {
		crate::org::apache::commons::lang3::time::fast_date_printer::timeZoneDisplayCache.clear();
	}

	/// Gets the time zone display name, using a cache for performance.
	/// @param tz  the zone to query.
	/// @param daylight  true if daylight savings.
	/// @param style  the style to use {@link TimeZone#LONG} or {@link TimeZone#SHORT}.
	/// @param locale  the locale to use.
	/// @return the textual name of the time zone.
	fn get_time_zone_display(tz: &java::util::TimeZone, daylight: bool, style: i32, locale: &java::util::Locale) -> java::lang::String {
		/* final */ let key: TimeZoneDisplayKey = TimeZoneDisplayKey::new(tz, daylight, style, locale);
		// This is a very slow call, so cache the results.
		return crate::org::apache::commons::lang3::time::fast_date_printer::timeZoneDisplayCache.computeIfAbsent(key, |k| tz.getDisplayName(daylight, style, locale));
	}

	fn new(pattern: &java::lang::String, time_zone: &java::util::TimeZone, locale: &java::util::Locale) -> crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter {
		let mut self_ = FastDatePrinter {
			pattern: null,
			time_zone: null,
			locale: null,
			rules: null,
			max_length_estimate: 0,
		};

		self_.pattern = pattern;
		self_.timeZone = time_zone;
		self_.locale = LocaleUtils::to_locale(locale);
		self_.init();
		self_
	}

	/// Performs the formatting by applying the rules to the
	/// specified calendar.
	/// @param calendar  the calendar to format.
	/// @param buf  the buffer to format into.
	/// @param <B> the Appendable class type, usually StringBuilder or StringBuffer.
	/// @return the specified string buffer.
	fn apply_rules<B: java::lang::Appendable>(&self, calendar: &java::util::Calendar, buf: B) -> B {
		let r0 = 'try0: {
			for /* final */ rule in self.rules {
				rule.append_to(buf, calendar);
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(ioe) if java::lang::instance_of::<IOException>(ioe) => {
				match ExceptionUtils::as_runtime_exception(ioe) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return buf;
	}

	/// Performs the formatting by applying the rules to the
	/// specified calendar.
	/// @param calendar the calendar to format.
	/// @param buf the buffer to format into.
	/// @return the specified string buffer.
	/// @deprecated Use {@link #format(Calendar)} or {@link #format(Calendar, Appendable)}
	fn apply_rules(&self, calendar: &java::util::Calendar, buf: &java::lang::StringBuffer) -> java::lang::StringBuffer {
		return self.apply_rules(calendar, buf as Appendable)? as StringBuffer;
	}

	/// Creates a String representation of the given Calendar by applying the rules of this printer to it.
	/// @param c the Calendar to apply the rules to.
	/// @return a String representation of the given Calendar.
	fn apply_rules_to_string(&self, c: &java::util::Calendar) -> java::lang::String {
		return self.apply_rules(c, StringBuilder::new(self.max_length_estimate))?.toString();
	}

	// Basics
	/// Compares two objects for equality.
	/// @param obj  the object to compare to.
	/// @return {@code true} if equal.
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if !(java::lang::instance_of::<FastDatePrinter>(obj)) {
			return false;
		}
		/* final */ let other: FastDatePrinter = obj as FastDatePrinter;
		return self.pattern.equals(other.pattern) && self.time_zone.equals(other.timeZone) && self.locale.equals(other.locale);
	}

	/* (non-Javadoc)
	     * @see org.apache.commons.lang3.time.DatePrinter#format(java.util.Calendar)
	     */
	pub fn format(&self, calendar: &java::util::Calendar) -> java::lang::String {
		return self.format(calendar, StringBuilder::new(self.max_length_estimate)).toString();
	}

	/* (non-Javadoc)
	     * @see org.apache.commons.lang3.time.DatePrinter#format(java.util.Calendar, Appendable)
	     */
	pub fn format<B: java::lang::Appendable>(&self, calendar: &java::util::Calendar, buf: B) -> B {
		// Don't edit the given Calendar, clone it only if needed.
		let mut actual: Calendar = calendar;
		if !calendar.getTimeZone().equals(self.time_zone) {
			actual = calendar.clone() as Calendar;
			actual.setTimeZone(self.time_zone);
		}
		return self.apply_rules(actual, buf)?;
	}

	/* (non-Javadoc)
	     * @see org.apache.commons.lang3.time.DatePrinter#format(java.util.Calendar, StringBuffer)
	     */
	pub fn format(&self, calendar: &java::util::Calendar, buf: &java::lang::StringBuffer) -> java::lang::StringBuffer {
		// do not pass in calendar directly, this will cause TimeZone of FastDatePrinter to be ignored
		return self.format(&calendar.getTime(), buf);
	}

	/* (non-Javadoc)
	     * @see org.apache.commons.lang3.time.DatePrinter#format(java.util.Date)
	     */
	pub fn format(&self, date: &java::util::Date) -> java::lang::String {
		/* final */ let c: Calendar = self.new_calendar();
		c.setTime(date);
		return self.apply_rules_to_string(c)?;
	}

	/* (non-Javadoc)
	     * @see org.apache.commons.lang3.time.DatePrinter#format(java.util.Date, Appendable)
	     */
	pub fn format<B: java::lang::Appendable>(&self, date: &java::util::Date, buf: B) -> B {
		/* final */ let c: Calendar = self.new_calendar();
		c.setTime(date);
		return self.apply_rules(c, buf)?;
	}

	/* (non-Javadoc)
	     * @see org.apache.commons.lang3.time.DatePrinter#format(java.util.Date, StringBuffer)
	     */
	pub fn format(&self, date: &java::util::Date, buf: &java::lang::StringBuffer) -> java::lang::StringBuffer {
		/* final */ let c: Calendar = self.new_calendar();
		c.setTime(date);
		return self.apply_rules(c, buf as Appendable)? as StringBuffer;
	}

	/* (non-Javadoc)
	     * @see org.apache.commons.lang3.time.DatePrinter#format(long)
	     */
	pub fn format(&self, millis: i64) -> java::lang::String {
		/* final */ let c: Calendar = self.new_calendar();
		c.setTimeInMillis(millis);
		return self.apply_rules_to_string(c)?;
	}

	/* (non-Javadoc)
	     * @see org.apache.commons.lang3.time.DatePrinter#format(long, Appendable)
	     */
	pub fn format<B: java::lang::Appendable>(&self, millis: i64, buf: B) -> B {
		/* final */ let c: Calendar = self.new_calendar();
		c.setTimeInMillis(millis);
		return self.apply_rules(c, buf)?;
	}

	/* (non-Javadoc)
	     * @see org.apache.commons.lang3.time.DatePrinter#format(long, StringBuffer)
	     */
	pub fn format(&self, millis: i64, buf: &java::lang::StringBuffer) -> java::lang::StringBuffer {
		/* final */ let c: Calendar = self.new_calendar();
		c.setTimeInMillis(millis);
		return self.apply_rules(c, buf as Appendable)? as StringBuffer;
	}

	/// Formats a {@link Date}, {@link Calendar} or
	/// {@link Long} (milliseconds) object.
	/// @param obj  the object to format.
	/// @return The formatted value.
	/// @since 3.5
	fn format(&self, obj: &java::lang::Object) -> java::lang::String {
		if java::lang::instance_of::<Date>(obj) {
			return self.format(obj as Date);
		}
		if java::lang::instance_of::<Calendar>(obj) {
			return self.format(obj as Calendar);
		}
		if java::lang::instance_of::<Long>(obj) {
			return self.format(&(obj as Long).longValue());
		}
		return Err(IllegalArgumentException::new("Unknown class: " + ClassUtils::get_name(obj, "<null>")));
	}

	/// Formats a {@link Date}, {@link Calendar} or
	/// {@link Long} (milliseconds) object.
	/// @deprecated Use {{@link #format(Date)}, {{@link #format(Calendar)}, {{@link #format(long)}.
	/// @param obj  the object to format.
	/// @param toAppendTo  the buffer to append to.
	/// @param pos  the position; ignored.
	/// @return the buffer passed in.
	pub fn format(&self, obj: &java::lang::Object, to_append_to: &java::lang::StringBuffer, pos: &java::text::FieldPosition) -> java::lang::StringBuffer {
		if java::lang::instance_of::<Date>(obj) {
			return self.format(obj as Date, to_append_to);
		}
		if java::lang::instance_of::<Calendar>(obj) {
			return self.format(obj as Calendar, to_append_to);
		}
		if java::lang::instance_of::<Long>(obj) {
			return self.format(&(obj as Long).longValue(), to_append_to);
		}
		return Err(IllegalArgumentException::new("Unknown class: " + ClassUtils::get_name(obj, "<null>")));
	}

	/* (non-Javadoc)
	     * @see org.apache.commons.lang3.time.DatePrinter#getLocale()
	     */
	pub fn get_locale(&self) -> java::util::Locale {
		return self.locale;
	}

	/// Gets an estimate for the maximum string length that the
	/// formatter will produce.
	/// <p>The actual formatted length will almost always be less than or
	/// equal to this amount.</p>
	/// @return the maximum formatted length.
	pub fn get_max_length_estimate(&self) -> i32 {
		return self.max_length_estimate;
	}

	/* (non-Javadoc)
	     * @see org.apache.commons.lang3.time.DatePrinter#getPattern()
	     */
	pub fn get_pattern(&self) -> java::lang::String {
		return self.pattern;
	}

	/* (non-Javadoc)
	     * @see org.apache.commons.lang3.time.DatePrinter#getTimeZone()
	     */
	pub fn get_time_zone(&self) -> java::util::TimeZone {
		return self.time_zone;
	}

	/// Returns a hash code compatible with equals.
	/// @return a hash code compatible with equals.
	pub fn hash_code(&self) -> i32 {
		return self.pattern.hashCode() + 13 * (self.time_zone.hashCode() + 13 * self.locale.hashCode());
	}

	/// Initializes the instance for first use.
	fn init(&mut self) /* thrown(java.lang.IllegalArgumentException) */ {
		/* final */ let rules_list: List = self.parse_pattern()?;
		self.rules = rules_list.toArray(crate::org::apache::commons::lang3::time::fast_date_printer::EMPTY_RULE_ARRAY);
		let mut len: i32 = 0;
		{
			let mut i: i32 = self.rules.length;
			while { i -= 1; i } >= 0 {
				len += self.rules[i].estimate_length();
			}
		}
		self.max_length_estimate = len;
	}

	/// Creates a new Calendar instance.
	/// @return a new Calendar instance.
	fn new_calendar(&self) -> java::util::Calendar {
		return Calendar::getInstance(self.time_zone, self.locale);
	}

	// Parse the pattern
	/// Returns a list of Rules given a pattern.
	/// @return a {@link List} of Rule objects.
	/// @throws IllegalArgumentException if pattern is invalid.
	fn parse_pattern(&self) -> java::util::List {
		/* final */ let symbols: DateFormatSymbols = DateFormatSymbols::new(self.locale);
		/* final */ let rules: List = ArrayList::new();
		/* final */ let ERAs: [String; _] = symbols.getEras();
		/* final */ let months: [String; _] = symbols.getMonths();
		/* final */ let short_months: [String; _] = symbols.getShortMonths();
		/* final */ let weekdays: [String; _] = symbols.getWeekdays();
		/* final */ let short_weekdays: [String; _] = symbols.getShortWeekdays();
		/* final */ let AmPmStrings: [String; _] = symbols.getAmPmStrings();
		/* final */ let length: i32 = self.pattern.length();
		/* final */ let index_ref: [i32; 1] = [0; 1];
		for i in 0..length {
			index_ref[0] = i;
			/* final */ let token: String = self.parse_token(self.pattern, index_ref);
			i = index_ref[0];
			/* final */ let token_len: i32 = token.length();
			if token_len == 0 {
				break;
			}
			let mut rule: Rule;
			/* final */ let c: char = token.charAt(0);
			match c {
				// era designator (text)
				'G' => {
					rule = TextField::new(Calendar::ERA, ERAs);
				},
				// year (number)
				'y' => {
				},
				// week year
				'Y' => {
					if token_len == 2 {
						rule = crate::org::apache::commons::lang3::time::fast_date_printer::INSTANCE;
					} else {
						rule = self.select_number_rule(Calendar::YEAR, &Math::max(token_len, 4));
					}
					if c == 'Y' {
						rule = WeekYear::new(rule as NumberRule);
					}
				},
				// month in year (text and number)
				'M' => {
					if token_len >= 4 {
						rule = TextField::new(Calendar::MONTH, months);
					} else if token_len == 3 {
						rule = TextField::new(Calendar::MONTH, short_months);
					} else if token_len == 2 {
						rule = crate::org::apache::commons::lang3::time::fast_date_printer::INSTANCE;
					} else {
						rule = crate::org::apache::commons::lang3::time::fast_date_printer::INSTANCE;
					}
				},
				// month in year (text and number)
				'L' => {
					if token_len >= 4 {
						rule = TextField::new(Calendar::MONTH, &CalendarUtils::get_instance(self.locale).get_standalone_long_month_names());
					} else if token_len == 3 {
						rule = TextField::new(Calendar::MONTH, &CalendarUtils::get_instance(self.locale).get_standalone_short_month_names());
					} else if token_len == 2 {
						rule = crate::org::apache::commons::lang3::time::fast_date_printer::INSTANCE;
					} else {
						rule = crate::org::apache::commons::lang3::time::fast_date_printer::INSTANCE;
					}
				},
				// day in month (number)
				'd' => {
					rule = self.select_number_rule(Calendar::DAY_OF_MONTH, token_len);
				},
				// hour in am/pm (number, 1..12)
				'h' => {
					rule = TwelveHourField::new(&self.select_number_rule(Calendar::HOUR, token_len));
				},
				// hour in day (number, 0..23)
				'H' => {
					rule = self.select_number_rule(Calendar::HOUR_OF_DAY, token_len);
				},
				// minute in hour (number)
				'm' => {
					rule = self.select_number_rule(Calendar::MINUTE, token_len);
				},
				// second in minute (number)
				's' => {
					rule = self.select_number_rule(Calendar::SECOND, token_len);
				},
				// millisecond (number)
				'S' => {
					rule = self.select_number_rule(Calendar::MILLISECOND, token_len);
				},
				// day in week (text)
				'E' => {
					rule = TextField::new(Calendar::DAY_OF_WEEK, if token_len < 4 { short_weekdays } else { weekdays });
				},
				// day in week (number)
				'u' => {
					rule = DayInWeekField::new(&self.select_number_rule(Calendar::DAY_OF_WEEK, token_len));
				},
				// day in year (number)
				'D' => {
					rule = self.select_number_rule(Calendar::DAY_OF_YEAR, token_len);
				},
				// day of week in month (number)
				'F' => {
					rule = self.select_number_rule(Calendar::DAY_OF_WEEK_IN_MONTH, token_len);
				},
				// week in year (number)
				'w' => {
					rule = self.select_number_rule(Calendar::WEEK_OF_YEAR, token_len);
				},
				// week in month (number)
				'W' => {
					rule = self.select_number_rule(Calendar::WEEK_OF_MONTH, token_len);
				},
				// am/pm marker (text)
				'a' => {
					rule = TextField::new(Calendar::AM_PM, AmPmStrings);
				},
				// hour in day (1..24)
				'k' => {
					rule = TwentyFourHourField::new(&self.select_number_rule(Calendar::HOUR_OF_DAY, token_len));
				},
				// hour in am/pm (0..11)
				'K' => {
					rule = self.select_number_rule(Calendar::HOUR, token_len);
				},
				// ISO 8601
				'X' => {
					rule = Iso8601_Rule::get_rule(token_len)?;
				},
				// time zone (text)
				'z' => {
					rule = TimeZoneNameRule::new(self.time_zone, self.locale, if token_len >= 4 { TimeZone::LONG } else { TimeZone::SHORT });
				},
				// time zone (value)
				'Z' => {
					if token_len == 1 {
						rule = crate::org::apache::commons::lang3::time::fast_date_printer::INSTANCE_NO_COLON;
					} else if token_len == 2 {
						rule = crate::org::apache::commons::lang3::time::fast_date_printer::ISO8601_HOURS_COLON_MINUTES;
					} else {
						rule = crate::org::apache::commons::lang3::time::fast_date_printer::INSTANCE_COLON;
					}
				},
				// literal text
				'\'' => {
					/* final */ let sub: String = token.substring(1);
					if sub.length() == 1 {
						rule = CharacterLiteral::new(&sub.charAt(0));
					} else {
						rule = StringLiteral::new(sub);
					}
				},
				_ => {
					return Err(IllegalArgumentException::new("Illegal pattern component: " + token));
				}
			}
			rules.add(rule);
		}
		return rules;
	}

	/// Performs the parsing of tokens.
	/// @param pattern  the pattern.
	/// @param indexRef  index references.
	/// @return parsed token.
	fn parse_token(&self, pattern: &java::lang::String, index_ref: &mut [i32]) -> java::lang::String {
		/* final */ let buf: StringBuilder = StringBuilder::new();
		let mut i: i32 = index_ref[0];
		/* final */ let length: i32 = pattern.length();
		let mut c: char = pattern.charAt(i);
		/* final */ let c1: char = c;
		if CharUtils::is_ascii_alpha(c1) {
			// Scan a run of the same character, which indicates a time
			// pattern.
			buf.append(c);
			while i + 1 < length {
				/* final */ let peek: char = pattern.charAt(i + 1);
				if peek != c {
					break;
				}
				buf.append(c);
				i += 1;
			}
		} else {
			// This will identify token as text.
			buf.append('\'');
			let mut in_literal: bool = false;
			{
				while i < length {
					c = pattern.charAt(i);
					if c == '\'' {
						if i + 1 < length && pattern.charAt(i + 1) == '\'' {
							// '' is treated as escaped '
							i += 1;
							buf.append(c);
						} else {
							in_literal = !in_literal;
						}
					} else {
						/* final */ let c2: char = c;
						if !in_literal && CharUtils::is_ascii_alpha(c2) {
							i -= 1;
							break;
						}
						buf.append(c);
					}
					i += 1;
				}
			}
		}
		index_ref[0] = i;
		return buf.toString();
	}

	/// Create the object after serialization. This implementation reinitializes the
	/// transient properties.
	/// @param in ObjectInputStream from which the object is being deserialized.
	/// @throws IOException if there is an IO issue.
	/// @throws ClassNotFoundException if a class cannot be found.
	fn read_object(&mut self, r#in: &java::io::ObjectInputStream) /* thrown(java.io.IOException | java.lang.ClassNotFoundException | java.lang.IllegalArgumentException) */ {
		r#in.defaultReadObject();
		self.init()?;
	}

	/// Gets an appropriate rule for the padding required.
	/// @param field  the field to get a rule for.
	/// @param padding  the padding required.
	/// @return a new rule with the correct padding.
	fn select_number_rule(&self, field: i32, padding: i32) -> crate::org::apache::commons::lang3::time::fast_date_printer::NumberRule {
		match padding {
			1 => UnpaddedNumberField::new(field),
			2 => TwoDigitNumberField::new(field),
			_ => PaddedNumberField::new(field, padding),
		}
	}

	/// Gets a debugging string version of this formatter.
	/// @return a debugging string.
	pub fn to_string(&self) -> java::lang::String {
		return "FastDatePrinter[" + self.pattern + "," + self.locale + "," + self.time_zone.getID() + "]";
	}
}

impl crate::org::apache::commons::lang3::time::date_printer::DatePrinter for FastDatePrinter {}

impl java::io::Serializable for FastDatePrinter {}

static EMPTY_RULE_ARRAY: &[crate::org::apache::commons::lang3::time::fast_date_printer::Rule] = ;

static timeZoneDisplayCache: java::util::concurrent::ConcurrentMap = ConcurrentHashMap::new(7);

/// Inner class to output a constant single character.
struct CharacterLiteral {
	value: u16,
}

impl CharacterLiteral {
	fn new(value: u16) -> crate::org::apache::commons::lang3::time::fast_date_printer::CharacterLiteral {
		let mut self_ = CharacterLiteral {
			value: 0,
		};

		self_.value = value;
		self_
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		buffer.append(self.value);
	}

	/// {@inheritDoc}
	pub fn estimate_length(&self) -> i32 {
		return 1;
	}
}

impl Rule for CharacterLiteral {}

/// Inner class to output the numeric day in week.
struct DayInWeekField {
	rule: crate::org::apache::commons::lang3::time::fast_date_printer::NumberRule,
}

impl DayInWeekField {
	fn new(rule: &crate::org::apache::commons::lang3::time::fast_date_printer::NumberRule) -> crate::org::apache::commons::lang3::time::fast_date_printer::DayInWeekField {
		let mut self_ = DayInWeekField {
			rule: null,
		};

		self_.rule = rule;
		self_
	}

	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		/* final */ let value: i32 = calendar.get(Calendar::DAY_OF_WEEK);
		self.rule.append_to(buffer, if value == Calendar::SUNDAY { 7 } else { value - 1 });
	}

	pub fn append_to(&self, buffer: &java::lang::Appendable, value: i32) /* thrown(java.io.IOException) */ {
		self.rule.append_to(buffer, value);
	}

	pub fn estimate_length(&self) -> i32 {
		return self.rule.estimate_length();
	}
}

impl NumberRule for DayInWeekField {}

impl Rule for DayInWeekField {}

/// Inner class to output a time zone as a number {@code +/-HHMM}
/// or {@code +/-HH:MM}.
struct Iso8601_Rule {
	length: i32,
}

impl Iso8601_Rule {
	/// Factory method for Iso8601_Rules.
	/// @param tokenLen a token indicating the length of the TimeZone String to be formatted.
	/// @return an Iso8601_Rule that can format TimeZone String of length {@code tokenLen}. If no such
	/// rule exists, an IllegalArgumentException will be thrown.
	fn get_rule(token_len: i32) -> crate::org::apache::commons::lang3::time::fast_date_printer::Iso8601_Rule {
		match token_len {
			1 => crate::org::apache::commons::lang3::time::fast_date_printer::ISO8601_HOURS,
			2 => crate::org::apache::commons::lang3::time::fast_date_printer::ISO8601_HOURS_MINUTES,
			3 => crate::org::apache::commons::lang3::time::fast_date_printer::ISO8601_HOURS_COLON_MINUTES,
			_ => {
				return Err(IllegalArgumentException::new("invalid number of X"));
			}
		}
	}

	fn new(length: i32) -> crate::org::apache::commons::lang3::time::fast_date_printer::Iso8601_Rule {
		let mut self_ = Iso8601_Rule {
			length: 0,
		};

		self_.length = length;
		self_
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		let mut offset: i32 = calendar.get(Calendar::ZONE_OFFSET) + calendar.get(Calendar::DST_OFFSET);
		if offset == 0 {
			buffer.append("Z");
			return;
		}
		if offset < 0 {
			buffer.append('-');
			offset = -offset;
		} else {
			buffer.append('+');
		}
		/* final */ let hours: i32 = offset / (60 * 60 * 1000);
		crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::append_digits(buffer, hours)?;
		if self.length < 5 {
			return;
		}
		if self.length == 6 {
			buffer.append(':');
		}
		/* final */ let minutes: i32 = offset / (60 * 1000) - 60 * hours;
		crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::append_digits(buffer, minutes)?;
	}

	/// {@inheritDoc}
	pub fn estimate_length(&self) -> i32 {
		return self.length;
	}
}

impl Rule for Iso8601_Rule {}

static ISO8601_HOURS: crate::org::apache::commons::lang3::time::fast_date_printer::Iso8601_Rule = Iso8601_Rule::new(3);

static ISO8601_HOURS_MINUTES: crate::org::apache::commons::lang3::time::fast_date_printer::Iso8601_Rule = Iso8601_Rule::new(5);

static ISO8601_HOURS_COLON_MINUTES: crate::org::apache::commons::lang3::time::fast_date_printer::Iso8601_Rule = Iso8601_Rule::new(6);

/// Inner class defining a numeric rule.
trait NumberRule: Rule {
	/// Appends the specified value to the output buffer based on the rule implementation.
	/// @param buffer the output buffer.
	/// @param value the value to be appended.
	/// @throws IOException if an I/O error occurs.
	fn append_to(&self, buffer: &java::lang::Appendable, value: i32) /* thrown(java.io.IOException) */;
}

/// Inner class to output a padded number.
struct PaddedNumberField {
	field: i32,
	size: i32,
}

impl PaddedNumberField {
	fn new(field: i32, size: i32) /* thrown(java.lang.IllegalArgumentException) */ -> crate::org::apache::commons::lang3::time::fast_date_printer::PaddedNumberField {
		let mut self_ = PaddedNumberField {
			field: 0,
			size: 0,
		};

		if size < 3 {
			// Should use UnpaddedNumberField or TwoDigitNumberField.
			return Err(IllegalArgumentException::new());
		}
		self_.field = field;
		self_.size = size;
		self_
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		self.append_to(buffer, &calendar.get(self.field));
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, value: i32) /* thrown(java.io.IOException) */ {
		// Checkstyle complains about redundant qualifier
		crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::append_full_digits(buffer, value, self.size)?;
	}

	/// {@inheritDoc}
	pub fn estimate_length(&self) -> i32 {
		return self.size;
	}
}

impl NumberRule for PaddedNumberField {}

impl Rule for PaddedNumberField {}

/// Inner class defining a rule.
trait Rule {
	/// Appends the value of the specified calendar to the output buffer based on the rule implementation.
	/// @param buf the output buffer.
	/// @param calendar calendar to be appended.
	/// @throws IOException if an I/O error occurs.
	fn append_to(&self, buf: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */;

	/// Returns the estimated length of the result.
	/// @return the estimated length of the result.
	fn estimate_length(&self) -> i32;
}

/// Inner class to output a constant string.
struct StringLiteral {
	value: java::lang::String,
}

impl StringLiteral {
	fn new(value: &java::lang::String) -> crate::org::apache::commons::lang3::time::fast_date_printer::StringLiteral {
		let mut self_ = StringLiteral {
			value: null,
		};

		self_.value = value;
		self_
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		buffer.append(self.value);
	}

	/// {@inheritDoc}
	pub fn estimate_length(&self) -> i32 {
		return self.value.length();
	}
}

impl Rule for StringLiteral {}

/// Inner class to output one of a set of values.
struct TextField {
	field: i32,
	values: &[java::lang::String],
}

impl TextField {
	fn new(field: i32, values: &[java::lang::String]) -> crate::org::apache::commons::lang3::time::fast_date_printer::TextField {
		let mut self_ = TextField {
			field: 0,
			values: null,
		};

		self_.field = field;
		self_.values = values;
		self_
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		buffer.append(self.values[calendar.get(self.field)]);
	}

	/// {@inheritDoc}
	pub fn estimate_length(&self) -> i32 {
		let mut max: i32 = 0;
		{
			let mut i: i32 = self.values.length;
			while { i -= 1; i } >= 0 {
				/* final */ let len: i32 = self.values[i].length();
				if len > max {
					max = len;
				}
			}
		}
		return max;
	}
}

impl Rule for TextField {}

/// Inner class that acts as a compound key for time zone names.
struct TimeZoneDisplayKey {
	time_zone: java::util::TimeZone,
	style: i32,
	locale: java::util::Locale,
}

impl TimeZoneDisplayKey {
	fn new(time_zone: &java::util::TimeZone, daylight: bool, style: i32, locale: &java::util::Locale) -> crate::org::apache::commons::lang3::time::fast_date_printer::TimeZoneDisplayKey {
		let mut self_ = TimeZoneDisplayKey {
			time_zone: null,
			style: 0,
			locale: null,
		};

		self_.timeZone = time_zone;
		if daylight {
			self_.style = style | 0x80000000;
		} else {
			self_.style = style;
		}
		self_.locale = LocaleUtils::to_locale(locale);
		self_
	}

	/// {@inheritDoc}
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if self == obj {
			return true;
		}
		if java::lang::instance_of::<TimeZoneDisplayKey>(obj) {
			/* final */ let other: TimeZoneDisplayKey = obj as TimeZoneDisplayKey;
			return self.time_zone.equals(other.timeZone) && self.style == other.style && self.locale.equals(other.locale);
		}
		return false;
	}

	/// {@inheritDoc}
	pub fn hash_code(&self) -> i32 {
		return (self.style * 31 + self.locale.hashCode()) * 31 + self.time_zone.hashCode();
	}
}

/// Inner class to output a time zone name.
struct TimeZoneNameRule {
	locale: java::util::Locale,
	style: i32,
	standard: java::lang::String,
	daylight: java::lang::String,
}

impl TimeZoneNameRule {
	fn new(time_zone: &java::util::TimeZone, locale: &java::util::Locale, style: i32) -> crate::org::apache::commons::lang3::time::fast_date_printer::TimeZoneNameRule {
		let mut self_ = TimeZoneNameRule {
			locale: null,
			style: 0,
			standard: null,
			daylight: null,
		};

		self_.locale = LocaleUtils::to_locale(locale);
		self_.style = style;
		self_.standard = crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::get_time_zone_display(time_zone, false, style, locale);
		self_.daylight = crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::get_time_zone_display(time_zone, true, style, locale);
		self_
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		/* final */ let zone: TimeZone = calendar.getTimeZone();
		/* final */ let daylight: bool = calendar.get(Calendar::DST_OFFSET) != 0;
		buffer.append(&crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::get_time_zone_display(zone, daylight, self.style, self.locale));
	}

	/// {@inheritDoc}
	pub fn estimate_length(&self) -> i32 {
		// constructor
		return Math::max(&self.standard.length(), &self.daylight.length());
	}
}

impl Rule for TimeZoneNameRule {}

/// Inner class to output a time zone as a number {@code +/-HHMM}
/// or {@code +/-HH:MM}.
struct TimeZoneNumberRule {
	colon: bool,
}

impl TimeZoneNumberRule {
	fn new(colon: bool) -> crate::org::apache::commons::lang3::time::fast_date_printer::TimeZoneNumberRule {
		let mut self_ = TimeZoneNumberRule {
			colon: false,
		};

		self_.colon = colon;
		self_
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		let mut offset: i32 = calendar.get(Calendar::ZONE_OFFSET) + calendar.get(Calendar::DST_OFFSET);
		if offset < 0 {
			buffer.append('-');
			offset = -offset;
		} else {
			buffer.append('+');
		}
		/* final */ let hours: i32 = offset / (60 * 60 * 1000);
		crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::append_digits(buffer, hours)?;
		if self.colon {
			buffer.append(':');
		}
		/* final */ let minutes: i32 = offset / (60 * 1000) - 60 * hours;
		crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::append_digits(buffer, minutes)?;
	}

	/// {@inheritDoc}
	pub fn estimate_length(&self) -> i32 {
		return 5;
	}
}

impl Rule for TimeZoneNumberRule {}

static INSTANCE_COLON: crate::org::apache::commons::lang3::time::fast_date_printer::TimeZoneNumberRule = TimeZoneNumberRule::new(true);

static INSTANCE_NO_COLON: crate::org::apache::commons::lang3::time::fast_date_printer::TimeZoneNumberRule = TimeZoneNumberRule::new(false);

/// Inner class to output the twelve hour field.
struct TwelveHourField {
	rule: crate::org::apache::commons::lang3::time::fast_date_printer::NumberRule,
}

impl TwelveHourField {
	fn new(rule: &crate::org::apache::commons::lang3::time::fast_date_printer::NumberRule) -> crate::org::apache::commons::lang3::time::fast_date_printer::TwelveHourField {
		let mut self_ = TwelveHourField {
			rule: null,
		};

		self_.rule = rule;
		self_
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		let mut value: i32 = calendar.get(Calendar::HOUR);
		if value == 0 {
			value = calendar.getLeastMaximum(Calendar::HOUR) + 1;
		}
		self.rule.append_to(buffer, value)?;
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, value: i32) /* thrown(java.io.IOException) */ {
		self.rule.append_to(buffer, value)?;
	}

	/// {@inheritDoc}
	pub fn estimate_length(&self) -> i32 {
		return self.rule.estimate_length();
	}
}

impl NumberRule for TwelveHourField {}

impl Rule for TwelveHourField {}

/// Inner class to output the twenty four hour field.
struct TwentyFourHourField {
	rule: crate::org::apache::commons::lang3::time::fast_date_printer::NumberRule,
}

impl TwentyFourHourField {
	fn new(rule: &crate::org::apache::commons::lang3::time::fast_date_printer::NumberRule) -> crate::org::apache::commons::lang3::time::fast_date_printer::TwentyFourHourField {
		let mut self_ = TwentyFourHourField {
			rule: null,
		};

		self_.rule = rule;
		self_
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		let mut value: i32 = calendar.get(Calendar::HOUR_OF_DAY);
		if value == 0 {
			value = calendar.getMaximum(Calendar::HOUR_OF_DAY) + 1;
		}
		self.rule.append_to(buffer, value)?;
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, value: i32) /* thrown(java.io.IOException) */ {
		self.rule.append_to(buffer, value)?;
	}

	/// {@inheritDoc}
	pub fn estimate_length(&self) -> i32 {
		return self.rule.estimate_length();
	}
}

impl NumberRule for TwentyFourHourField {}

impl Rule for TwentyFourHourField {}

/// Inner class to output a two digit month.
struct TwoDigitMonthField;

impl TwoDigitMonthField {
	fn new() -> crate::org::apache::commons::lang3::time::fast_date_printer::TwoDigitMonthField {
		let mut self_ = TwoDigitMonthField;
		self_
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		self.append_to(buffer, calendar.get(Calendar::MONTH) + 1);
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, value: i32) /* thrown(java.io.IOException) */ {
		crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::append_digits(buffer, value)?;
	}

	/// {@inheritDoc}
	pub fn estimate_length(&self) -> i32 {
		return 2;
	}
}

impl NumberRule for TwoDigitMonthField {}

impl Rule for TwoDigitMonthField {}

static INSTANCE: crate::org::apache::commons::lang3::time::fast_date_printer::TwoDigitMonthField = TwoDigitMonthField::new();

/// Inner class to output a two digit number.
struct TwoDigitNumberField {
	field: i32,
}

impl TwoDigitNumberField {
	fn new(field: i32) -> crate::org::apache::commons::lang3::time::fast_date_printer::TwoDigitNumberField {
		let mut self_ = TwoDigitNumberField {
			field: 0,
		};

		self_.field = field;
		self_
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		self.append_to(buffer, &calendar.get(self.field));
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, value: i32) /* thrown(java.io.IOException) */ {
		if value < 100 {
			crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::append_digits(buffer, value)?;
		} else {
			crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::append_full_digits(buffer, value, 2)?;
		}
	}

	/// {@inheritDoc}
	pub fn estimate_length(&self) -> i32 {
		return 2;
	}
}

impl NumberRule for TwoDigitNumberField {}

impl Rule for TwoDigitNumberField {}

/// Inner class to output a two digit year.
struct TwoDigitYearField;

impl TwoDigitYearField {
	fn new() -> crate::org::apache::commons::lang3::time::fast_date_printer::TwoDigitYearField {
		let mut self_ = TwoDigitYearField;
		self_
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		self.append_to(buffer, calendar.get(Calendar::YEAR) % 100);
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, value: i32) /* thrown(java.io.IOException) */ {
		crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::append_digits(buffer, value % 100)?;
	}

	/// {@inheritDoc}
	pub fn estimate_length(&self) -> i32 {
		return 2;
	}
}

impl NumberRule for TwoDigitYearField {}

impl Rule for TwoDigitYearField {}

static INSTANCE: crate::org::apache::commons::lang3::time::fast_date_printer::TwoDigitYearField = TwoDigitYearField::new();

/// Inner class to output an unpadded month.
struct UnpaddedMonthField;

impl UnpaddedMonthField {
	fn new() -> crate::org::apache::commons::lang3::time::fast_date_printer::UnpaddedMonthField {
		let mut self_ = UnpaddedMonthField;
		self_
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		self.append_to(buffer, calendar.get(Calendar::MONTH) + 1);
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, value: i32) /* thrown(java.io.IOException) */ {
		if value < 10 {
			buffer.append((value + '0') as char);
		} else {
			crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::append_digits(buffer, value)?;
		}
	}

	/// {@inheritDoc}
	pub fn estimate_length(&self) -> i32 {
		return 2;
	}
}

impl NumberRule for UnpaddedMonthField {}

impl Rule for UnpaddedMonthField {}

static INSTANCE: crate::org::apache::commons::lang3::time::fast_date_printer::UnpaddedMonthField = UnpaddedMonthField::new();

/// Inner class to output an unpadded number.
struct UnpaddedNumberField {
	field: i32,
}

impl UnpaddedNumberField {
	fn new(field: i32) -> crate::org::apache::commons::lang3::time::fast_date_printer::UnpaddedNumberField {
		let mut self_ = UnpaddedNumberField {
			field: 0,
		};

		self_.field = field;
		self_
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		self.append_to(buffer, &calendar.get(self.field));
	}

	/// {@inheritDoc}
	pub fn append_to(&self, buffer: &java::lang::Appendable, value: i32) /* thrown(java.io.IOException) */ {
		if value < 10 {
			buffer.append((value + '0') as char);
		} else if value < 100 {
			crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::append_digits(buffer, value)?;
		} else {
			crate::org::apache::commons::lang3::time::fast_date_printer::FastDatePrinter::append_full_digits(buffer, value, 1)?;
		}
	}

	/// {@inheritDoc}
	pub fn estimate_length(&self) -> i32 {
		return 4;
	}
}

impl NumberRule for UnpaddedNumberField {}

impl Rule for UnpaddedNumberField {}

/// Inner class to output the numeric day in week.
struct WeekYear {
	rule: crate::org::apache::commons::lang3::time::fast_date_printer::NumberRule,
}

impl WeekYear {
	fn new(rule: &crate::org::apache::commons::lang3::time::fast_date_printer::NumberRule) -> crate::org::apache::commons::lang3::time::fast_date_printer::WeekYear {
		let mut self_ = WeekYear {
			rule: null,
		};

		self_.rule = rule;
		self_
	}

	pub fn append_to(&self, buffer: &java::lang::Appendable, calendar: &java::util::Calendar) /* thrown(java.io.IOException) */ {
		self.rule.append_to(buffer, &calendar.getWeekYear())?;
	}

	pub fn append_to(&self, buffer: &java::lang::Appendable, value: i32) /* thrown(java.io.IOException) */ {
		self.rule.append_to(buffer, value)?;
	}

	pub fn estimate_length(&self) -> i32 {
		return self.rule.estimate_length();
	}
}

impl NumberRule for WeekYear {}

impl Rule for WeekYear {}