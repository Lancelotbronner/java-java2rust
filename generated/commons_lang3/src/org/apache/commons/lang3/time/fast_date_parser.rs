use java::io::IOException;
use java::io::ObjectInputStream;
use java::io::Serializable;
use java::text::DateFormatSymbols;
use java::text::ParseException;
use java::text::ParsePosition;
use java::text::SimpleDateFormat;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::Calendar;
use java::util::Comparator;
use java::util::Date;
use java::util::HashMap;
use java::util::List;
use java::util::ListIterator;
use java::util::Locale;
use java::util::Map;
use java::util::Objects;
use java::util::Set;
use java::util::TimeZone;
use java::util::TreeMap;
use java::util::TreeSet;
use java::util::concurrent::ConcurrentHashMap;
use java::util::concurrent::ConcurrentMap;
use java::util::regex::Matcher;
use java::util::regex::Pattern;
use java::util::stream::Stream;
use crate::org::apache::commons::lang3::array_sorter::ArraySorter;
use crate::org::apache::commons::lang3::char_utils::CharUtils;
use crate::org::apache::commons::lang3::locale_utils::LocaleUtils;

/// FastDateParser is a fast and thread-safe version of {@link java.text.SimpleDateFormat}.
/// <p>
/// To obtain a proxy to a FastDateParser, use {@link FastDateFormat#getInstance(String, TimeZone, Locale)} or another variation of the factory methods of
/// {@link FastDateFormat}.
/// </p>
/// <p>
/// Since FastDateParser is thread safe, you can use a static member instance:
/// </p>
/// {@code
/// private static final DateParser DATE_PARSER = FastDateFormat.getInstance("yyyy-MM-dd");
/// }
/// <p>
/// This class can be used as a direct replacement for {@link SimpleDateFormat} in most parsing situations. This class is especially useful in multi-threaded
/// server environments. {@link SimpleDateFormat} is not thread-safe in any JDK version, nor will it be as Sun has closed the
/// <a href="https://bugs.openjdk.org/browse/JDK-4228335">bug</a>/RFE.
/// </p>
/// <p>
/// Only parsing is supported by this class, but all patterns are compatible with SimpleDateFormat.
/// </p>
/// <p>
/// The class operates in lenient mode, so for example a time of 90 minutes is treated as 1 hour 30 minutes.
/// </p>
/// <p>
/// Timing tests indicate this class is as about as fast as SimpleDateFormat in single thread applications and about 25% faster in multi-thread applications.
/// </p>
/// @since 3.2
/// @see FastDatePrinter
pub struct FastDateParser {
	pattern: java::lang::String,
	time_zone: java::util::TimeZone,
	locale: java::util::Locale,
	century: i32,
	start_year: i32,
	patterns: java::util::List,
}

impl FastDateParser {
	const serialVersionUID: i64 = 3;

	// helper classes to parse the format string
	/// Gets the short and long values displayed for a field
	/// @param calendar The calendar to obtain the short and long values
	/// @param locale   The locale of display names
	/// @param field    The field of interest
	/// @param regex    The regular expression to build
	/// @return The map of string display names to field values
	fn append_display_names(calendar: &java::util::Calendar, locale: &java::util::Locale, field: i32, regex: &java::lang::StringBuilder) -> java::util::Map {
		Objects::requireNonNull(calendar, "calendar");
		/* final */ let values: Map = HashMap::new();
		/* final */ let actual_locale: Locale = LocaleUtils::to_locale(locale);
		/* final */ let display_names: Map = calendar.getDisplayNames(field, Calendar::ALL_STYLES, actual_locale);
		/* final */ let sorted: TreeSet = TreeSet::new(crate::org::apache::commons::lang3::time::fast_date_parser::LONGER_FIRST_LOWERCASE);
		display_names.forEach(|k, v| {
			/* final */ let key_lc: String = k.toLowerCase(actual_locale);
			if sorted.add(key_lc) {
				values.put(key_lc, v);
			}
		});
		sorted.forEach(|symbol| crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser::simple_quote(regex, symbol).append('|'));
		return values;
	}

	/// Clears the cache.
	fn clear() {
		Stream::of(crate::org::apache::commons::lang3::time::fast_date_parser::CACHES).filter(Objects::nonNull).forEach(ConcurrentMap::clear);
	}

	/// Gets a cache of Strategies for a particular field
	/// @param field The Calendar field
	/// @return a cache of Locale to Strategy
	fn get_cache(mut field: i32) -> java::util::concurrent::ConcurrentMap {
		synchronized (crate::org::apache::commons::lang3::time::fast_date_parser::CACHES) {
			if crate::org::apache::commons::lang3::time::fast_date_parser::CACHES[field] == null {
				crate::org::apache::commons::lang3::time::fast_date_parser::CACHES[field] = ConcurrentHashMap::new(3);
			}
			return crate::org::apache::commons::lang3::time::fast_date_parser::CACHES[field];
		}
	}

	fn simple_quote(sb: &java::lang::StringBuilder, value: &java::lang::String) -> java::lang::StringBuilder {
		for i in 0..value.length() {
			/* final */ let c: char = value.charAt(i);
			match c {
				'\\' => {
				},
				'^' => {
				},
				'$' => {
				},
				'.' => {
				},
				'|' => {
				},
				'?' => {
				},
				'*' => {
				},
				'+' => {
				},
				'(' => {
				},
				')' => {
				},
				'[' => {
				},
				'{' => sb.append('\\'),
				// falls-through
				_ => sb.append(c),
			}
		}
		if sb.charAt(sb.length() - 1) == '.' {
			// trailing '.' is optional
			sb.append('?');
		}
		return sb;
	}

	fn new(pattern: &java::lang::String, time_zone: &java::util::TimeZone, locale: &java::util::Locale) -> crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser {
		let mut self_ = FastDateParser::new(pattern, time_zone, locale, null);
		self_
	}

	fn new(pattern: &java::lang::String, time_zone: &java::util::TimeZone, locale: &java::util::Locale, century_start: &java::util::Date) -> crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser {
		let mut self_ = FastDateParser {
			pattern: null,
			time_zone: null,
			locale: null,
			century: 0,
			start_year: 0,
			patterns: null,
		};

		self_.pattern = Objects::requireNonNull(pattern, "pattern");
		self_.timeZone = Objects::requireNonNull(time_zone, "timeZone");
		self_.locale = LocaleUtils::to_locale(locale);
		/* final */ let defining_calendar: Calendar = Calendar::getInstance(time_zone, self_.locale);
		/* final */ let mut century_start_year: i32;
		if century_start != null {
			defining_calendar.setTime(century_start);
			century_start_year = defining_calendar.get(Calendar::YEAR);
		} else if self_.locale.equals(crate::org::apache::commons::lang3::time::fast_date_parser::JAPANESE_IMPERIAL) {
			century_start_year = 0;
		} else {
			// from 80 years ago to 20 years from now
			defining_calendar.setTime(Date::new());
			century_start_year = defining_calendar.get(Calendar::YEAR) - 80;
		}
		self_.century = century_start_year / 100 * 100;
		self_.start_year = century_start_year - self_.century;
		self_.init(defining_calendar);
		self_
	}

	/// Adjusts dates to be within appropriate century
	/// @param twoDigitYear The year to adjust
	/// @return A value between centuryStart(inclusive) to centuryStart+100(exclusive)
	fn adjust_year(&self, two_digit_year: i32) -> i32 {
		/* final */ let trial: i32 = self.century + two_digit_year;
		return if two_digit_year >= self.start_year { trial } else { trial + 100 };
	}

	/// Compares another object for equality with this object.
	/// @param obj the object to compare to
	/// @return {@code true}if equal to this instance
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if !(java::lang::instance_of::<FastDateParser>(obj)) {
			return false;
		}
		/* final */ let other: FastDateParser = obj as FastDateParser;
		return self.pattern.equals(other.pattern) && self.time_zone.equals(other.timeZone) && self.locale.equals(other.locale);
	}

	/*
	     * (non-Javadoc)
	     *
	     * @see org.apache.commons.lang3.time.DateParser#getLocale()
	     */
	pub fn get_locale(&self) -> java::util::Locale {
		return self.locale;
	}

	/// Constructs a Strategy that parses a Text field
	/// @param field            The Calendar field
	/// @param definingCalendar The calendar to obtain the short and long values
	/// @return a TextStrategy for the field and Locale
	fn get_locale_specific_strategy(&self, field: i32, defining_calendar: &java::util::Calendar) -> crate::org::apache::commons::lang3::time::fast_date_parser::Strategy {
		/* final */ let cache: ConcurrentMap = crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser::get_cache(field);
		return cache.computeIfAbsent(self.locale, |k| if field == Calendar::ZONE_OFFSET { TimeZoneStrategy::new(self.locale) } else { CaseInsensitiveTextStrategy::new(field, defining_calendar, self.locale) });
	}

	/*
	     * (non-Javadoc)
	     *
	     * @see org.apache.commons.lang3.time.DateParser#getPattern()
	     */
	pub fn get_pattern(&self) -> java::lang::String {
		return self.pattern;
	}

	/// Gets a Strategy given a field from a SimpleDateFormat pattern
	/// @param f                A sub-sequence of the SimpleDateFormat pattern
	/// @param width            formatting width
	/// @param definingCalendar The calendar to obtain the short and long values
	/// @return The Strategy that will handle parsing for the field
	fn get_strategy(&self, f: u16, width: i32, defining_calendar: &java::util::Calendar) -> crate::org::apache::commons::lang3::time::fast_date_parser::Strategy {
		match f {
			'D' => crate::org::apache::commons::lang3::time::fast_date_parser::DAY_OF_YEAR_STRATEGY,
			'E' => self.get_locale_specific_strategy(Calendar::DAY_OF_WEEK, defining_calendar),
			'F' => crate::org::apache::commons::lang3::time::fast_date_parser::DAY_OF_WEEK_IN_MONTH_STRATEGY,
			'G' => self.get_locale_specific_strategy(Calendar::ERA, defining_calendar),
			// Hour in day (0-23)
			'H' => crate::org::apache::commons::lang3::time::fast_date_parser::HOUR_OF_DAY_STRATEGY,
			// Hour in am/pm (0-11)
			'K' => crate::org::apache::commons::lang3::time::fast_date_parser::HOUR_STRATEGY,
			'M' => {
			},
			'L' => if width >= 3 { self.get_locale_specific_strategy(Calendar::MONTH, defining_calendar) } else { crate::org::apache::commons::lang3::time::fast_date_parser::NUMBER_MONTH_STRATEGY },
			'S' => crate::org::apache::commons::lang3::time::fast_date_parser::MILLISECOND_STRATEGY,
			'W' => crate::org::apache::commons::lang3::time::fast_date_parser::WEEK_OF_MONTH_STRATEGY,
			'a' => self.get_locale_specific_strategy(Calendar::AM_PM, defining_calendar),
			'd' => crate::org::apache::commons::lang3::time::fast_date_parser::DAY_OF_MONTH_STRATEGY,
			// Hour in am/pm (1-12), i.e. midday/midnight is 12, not 0
			'h' => crate::org::apache::commons::lang3::time::fast_date_parser::HOUR12_STRATEGY,
			// Hour in day (1-24), i.e. midnight is 24, not 0
			'k' => crate::org::apache::commons::lang3::time::fast_date_parser::HOUR24_OF_DAY_STRATEGY,
			'm' => crate::org::apache::commons::lang3::time::fast_date_parser::MINUTE_STRATEGY,
			's' => crate::org::apache::commons::lang3::time::fast_date_parser::SECOND_STRATEGY,
			'u' => crate::org::apache::commons::lang3::time::fast_date_parser::DAY_OF_WEEK_STRATEGY,
			'w' => crate::org::apache::commons::lang3::time::fast_date_parser::WEEK_OF_YEAR_STRATEGY,
			'y' => {
			},
			'Y' => if width > 2 { crate::org::apache::commons::lang3::time::fast_date_parser::LITERAL_YEAR_STRATEGY } else { crate::org::apache::commons::lang3::time::fast_date_parser::ABBREVIATED_YEAR_STRATEGY },
			'X' => ISO8601TimeZoneStrategy::get_strategy(width)?,
			'Z' => {
				if width == 2 {
					return crate::org::apache::commons::lang3::time::fast_date_parser::ISO_8601_3_STRATEGY;
				}
			},
			// falls-through
			'z' => self.get_locale_specific_strategy(Calendar::ZONE_OFFSET, defining_calendar),
			_ => {
				return Err(IllegalArgumentException::new("Format '" + f + "' not supported"));
			}
		}
	}

	/*
	     * (non-Javadoc)
	     *
	     * @see org.apache.commons.lang3.time.DateParser#getTimeZone()
	     */
	pub fn get_time_zone(&self) -> java::util::TimeZone {
		return self.time_zone;
	}

	/// Returns a hash code compatible with equals.
	/// @return a hash code compatible with equals
	pub fn hash_code(&self) -> i32 {
		return self.pattern.hashCode() + 13 * (self.time_zone.hashCode() + 13 * self.locale.hashCode());
	}

	/// Initializes derived fields from defining fields. This is called from constructor and from readObject (de-serialization)
	/// @param definingCalendar the {@link java.util.Calendar} instance used to initialize this FastDateParser
	fn init(&mut self, defining_calendar: &java::util::Calendar) {
		self.patterns = ArrayList::new();
		/* final */ let strategy_parser: StrategyParser = StrategyParser::new(defining_calendar);
		loop {
			/* final */ let field: StrategyAndWidth = strategy_parser.get_next_strategy();
			if field == null {
				break;
			}
			self.patterns.add(field);
		}
	}

	/*
	     * (non-Javadoc)
	     *
	     * @see org.apache.commons.lang3.time.DateParser#parse(String)
	     */
	pub fn parse(&self, source: &java::lang::String) -> java::util::Date {
		/* final */ let pp: ParsePosition = ParsePosition::new(0);
		/* final */ let date: Date = self.parse(source, pp);
		if date == null {
			// Add a note regarding supported date range
			if self.locale.equals(crate::org::apache::commons::lang3::time::fast_date_parser::JAPANESE_IMPERIAL) {
				return Err(ParseException::new("(The " + self.locale + " locale does not support dates before 1868 AD)\nUnparseable date: \"" + source, &pp.getErrorIndex()));
			}
			return Err(ParseException::new("Unparseable date: " + source, &pp.getErrorIndex()));
		}
		return date;
	}

	/// This implementation updates the ParsePosition if the parse succeeds. However, it sets the error index to the position before the failed field unlike the
	/// method {@link java.text.SimpleDateFormat#parse(String, ParsePosition)} which sets the error index to after the failed field.
	/// <p>
	/// To determine if the parse has succeeded, the caller must check if the current parse position given by {@link ParsePosition#getIndex()} has been updated.
	/// If the input buffer has been fully parsed, then the index will point to just after the end of the input buffer.
	/// </p>
	/// @see org.apache.commons.lang3.time.DateParser#parse(String, java.text.ParsePosition)
	pub fn parse(&self, source: &java::lang::String, pos: &java::text::ParsePosition) -> java::util::Date {
		// timing tests indicate getting new instance is 19% faster than cloning
		/* final */ let cal: Calendar = Calendar::getInstance(self.time_zone, self.locale);
		cal.clear();
		return if self.parse(source, pos, cal) { cal.getTime() } else { null };
	}

	/// Parses a formatted date string according to the format. Updates the Calendar with parsed fields. Upon success, the ParsePosition index is updated to
	/// indicate how much of the source text was consumed. Not all source text needs to be consumed. Upon parse failure, ParsePosition error index is updated to
	/// the offset of the source text which does not match the supplied format.
	/// @param source   The text to parse.
	/// @param pos      On input, the position in the source to start parsing, on output, updated position.
	/// @param calendar The calendar into which to set parsed fields.
	/// @return true, if source has been parsed (pos parsePosition is updated); otherwise false (and pos errorIndex is updated)
	/// @throws IllegalArgumentException when Calendar has been set to be not lenient, and a parsed field is out of range.
	pub fn parse(&self, source: &java::lang::String, pos: &java::text::ParsePosition, calendar: &java::util::Calendar) -> bool {
		/* final */ let lt: ListIterator = self.patterns.listIterator();
		while lt.hasNext() {
			/* final */ let strategy_and_width: StrategyAndWidth = lt.next();
			/* final */ let max_width: i32 = strategy_and_width.get_max_width(lt);
			if !strategy_and_width.strategy.parse(self, calendar, source, pos, max_width) {
				return false;
			}
		}
		return true;
	}

	/*
	     * (non-Javadoc)
	     *
	     * @see org.apache.commons.lang3.time.DateParser#parseObject(String)
	     */
	pub fn parse_object(&self, source: &java::lang::String) -> java::lang::Object {
		return self.parse(source)?;
	}

	/*
	     * (non-Javadoc)
	     *
	     * @see org.apache.commons.lang3.time.DateParser#parseObject(String, java.text.ParsePosition)
	     */
	pub fn parse_object(&self, source: &java::lang::String, pos: &java::text::ParsePosition) -> java::lang::Object {
		return self.parse(source, pos);
	}

	// Serializing
	/// Creates the object after serialization. This implementation reinitializes the transient properties.
	/// @param in ObjectInputStream from which the object is being deserialized.
	/// @throws IOException            if there is an IO issue.
	/// @throws ClassNotFoundException if a class cannot be found.
	fn read_object(&mut self, r#in: &java::io::ObjectInputStream) /* thrown(java.io.IOException | java.lang.ClassNotFoundException) */ {
		r#in.defaultReadObject();
		/* final */ let defining_calendar: Calendar = Calendar::getInstance(self.time_zone, self.locale);
		self.init(defining_calendar);
	}

	/// Gets a string version of this formatter.
	/// @return a debugging string
	pub fn to_string(&self) -> java::lang::String {
		return "FastDateParser[" + self.pattern + ", " + self.locale + ", " + self.time_zone.getID() + "]";
	}

	/// Converts all state of this instance to a String handy for debugging.
	/// @return a string.
	/// @since 3.12.0
	pub fn to_string_all(&self) -> java::lang::String {
		return "FastDateParser [pattern=" + self.pattern + ", timeZone=" + self.time_zone + ", locale=" + self.locale + ", century=" + self.century + ", startYear=" + self.start_year + ", patterns=" + self.patterns + "]";
	}
}

impl crate::org::apache::commons::lang3::time::date_parser::DateParser for FastDateParser {}

impl java::io::Serializable for FastDateParser {}

static JAPANESE_IMPERIAL: java::util::Locale = Locale::new("ja", "JP", "JP");

static LONGER_FIRST_LOWERCASE: java::util::Comparator = Comparator::reverseOrder();

static CACHES: &[java::util::concurrent::ConcurrentMap] = &[None; Calendar::FIELD_COUNT];

static ABBREVIATED_YEAR_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = Anon::new(Calendar::YEAR);

static NUMBER_MONTH_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = Anon::new(Calendar::MONTH);

static LITERAL_YEAR_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = NumberStrategy::new(Calendar::YEAR);

static WEEK_OF_YEAR_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = NumberStrategy::new(Calendar::WEEK_OF_YEAR);

static WEEK_OF_MONTH_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = NumberStrategy::new(Calendar::WEEK_OF_MONTH);

static DAY_OF_YEAR_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = NumberStrategy::new(Calendar::DAY_OF_YEAR);

static DAY_OF_MONTH_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = NumberStrategy::new(Calendar::DAY_OF_MONTH);

static DAY_OF_WEEK_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = Anon::new(Calendar::DAY_OF_WEEK);

static DAY_OF_WEEK_IN_MONTH_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = NumberStrategy::new(Calendar::DAY_OF_WEEK_IN_MONTH);

static HOUR_OF_DAY_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = NumberStrategy::new(Calendar::HOUR_OF_DAY);

static HOUR24_OF_DAY_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = Anon::new(Calendar::HOUR_OF_DAY);

static HOUR12_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = Anon::new(Calendar::HOUR);

static HOUR_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = NumberStrategy::new(Calendar::HOUR);

static MINUTE_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = NumberStrategy::new(Calendar::MINUTE);

static SECOND_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = NumberStrategy::new(Calendar::SECOND);

static MILLISECOND_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = NumberStrategy::new(Calendar::MILLISECOND);

/// A strategy that handles a text field in the parsing pattern
struct CaseInsensitiveTextStrategy {
	base: PatternStrategy,
	field: i32,
	locale: java::util::Locale,
	l_key_values: java::util::Map,
}

impl CaseInsensitiveTextStrategy {
	fn new(field: i32, defining_calendar: &java::util::Calendar, locale: &java::util::Locale) -> crate::org::apache::commons::lang3::time::fast_date_parser::CaseInsensitiveTextStrategy {
		let mut self_ = CaseInsensitiveTextStrategy {
			base: PatternStrategy::new(),
			field: 0,
			locale: null,
			l_key_values: null,
		};

		self_.field = field;
		self_.locale = LocaleUtils::to_locale(locale);
		/* final */ let regex: StringBuilder = StringBuilder::new();
		regex.append("((?iu)");
		self_.l_key_values = crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser::append_display_names(defining_calendar, locale, field, regex);
		regex.setLength(regex.length() - 1);
		regex.append(")");
		self_.create_pattern(regex);
		self_
	}

	/// {@inheritDoc}
	fn set_calendar(&self, parser: &crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser, calendar: &java::util::Calendar, value: &java::lang::String) {
		/* final */ let lower_case: String = value.toLowerCase(self.locale);
		let mut i_val: Integer = self.l_key_values.get(lower_case);
		if i_val == null {
			// match missing the optional trailing period
			i_val = self.l_key_values.get(lower_case + '.');
		}
		// LANG-1669: Mimic fix done in OpenJDK 17 to resolve issue with parsing newly supported day periods added in OpenJDK 16
		if Calendar::AM_PM != self.field || i_val <= 1 {
			calendar.set(self.field, &i_val.intValue());
		}
	}

	/// Converts this instance to a handy debug string.
	/// @since 3.12.0
	pub fn to_string(&self) -> java::lang::String {
		return "CaseInsensitiveTextStrategy [field=" + self.field + ", locale=" + self.locale + ", lKeyValues=" + self.l_key_values + ", pattern=" + self.base.pattern + "]";
	}
}

/// A strategy that copies the static or quoted field in the parsing pattern
struct CopyQuotedStrategy {
	base: Strategy,
	format_field: java::lang::String,
}

impl CopyQuotedStrategy {
	fn new(format_field: &java::lang::String) -> crate::org::apache::commons::lang3::time::fast_date_parser::CopyQuotedStrategy {
		let mut self_ = CopyQuotedStrategy {
			base: Strategy::new(),
			format_field: null,
		};

		self_.formatField = format_field;
		self_
	}

	/// {@inheritDoc}
	fn is_number(&self) -> bool {
		return false;
	}

	fn parse(&self, parser: &crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser, calendar: &java::util::Calendar, source: &java::lang::String, pos: &java::text::ParsePosition, max_width: i32) -> bool {
		for idx in 0..self.format_field.length() {
			/* final */ let s_idx: i32 = idx + pos.getIndex();
			if s_idx == source.length() {
				pos.setErrorIndex(s_idx);
				return false;
			}
			if self.format_field.charAt(idx) != source.charAt(s_idx) {
				pos.setErrorIndex(s_idx);
				return false;
			}
		}
		pos.setIndex(self.format_field.length() + pos.getIndex());
		return true;
	}

	/// Converts this instance to a handy debug string.
	/// @since 3.12.0
	pub fn to_string(&self) -> java::lang::String {
		return "CopyQuotedStrategy [formatField=" + self.format_field + "]";
	}
}

struct ISO8601TimeZoneStrategy {
	base: PatternStrategy,
}

impl ISO8601TimeZoneStrategy {
	// Z, +hh, -hh, +hhmm, -hhmm, +hh:mm or -hh:mm
	/// Factory method for ISO8601TimeZoneStrategies.
	/// @param tokenLen a token indicating the length of the TimeZone String to be formatted.
	/// @return a ISO8601TimeZoneStrategy that can format TimeZone String of length {@code tokenLen}. If no such strategy exists, an IllegalArgumentException
	/// will be thrown.
	fn get_strategy(token_len: i32) -> crate::org::apache::commons::lang3::time::fast_date_parser::Strategy {
		match token_len {
			1 => crate::org::apache::commons::lang3::time::fast_date_parser::ISO_8601_1_STRATEGY,
			2 => crate::org::apache::commons::lang3::time::fast_date_parser::ISO_8601_2_STRATEGY,
			3 => crate::org::apache::commons::lang3::time::fast_date_parser::ISO_8601_3_STRATEGY,
			_ => {
				return Err(IllegalArgumentException::new("invalid number of X"));
			}
		}
	}

	fn new(pattern: &java::lang::String) -> crate::org::apache::commons::lang3::time::fast_date_parser::ISO8601TimeZoneStrategy {
		let mut self_ = ISO8601TimeZoneStrategy {
			base: PatternStrategy::new(),
		};

		self_.create_pattern(pattern);
		self_
	}

	/// {@inheritDoc}
	fn set_calendar(&self, parser: &crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser, calendar: &java::util::Calendar, value: &java::lang::String) {
		calendar.setTimeZone(&FastTimeZone::get_gmt_time_zone(value));
	}
}

static ISO_8601_1_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = ISO8601TimeZoneStrategy::new("(Z|(?:[+-]\\d{2}))");

static ISO_8601_2_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = ISO8601TimeZoneStrategy::new("(Z|(?:[+-]\\d{2}\\d{2}))");

static ISO_8601_3_STRATEGY: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy = ISO8601TimeZoneStrategy::new("(Z|(?:[+-]\\d{2}(?::)\\d{2}))");

/// A strategy that handles a number field in the parsing pattern
struct NumberStrategy {
	base: Strategy,
	field: i32,
}

impl NumberStrategy {
	fn new(field: i32) -> crate::org::apache::commons::lang3::time::fast_date_parser::NumberStrategy {
		let mut self_ = NumberStrategy {
			base: Strategy::new(),
			field: 0,
		};

		self_.field = field;
		self_
	}

	/// {@inheritDoc}
	fn is_number(&self) -> bool {
		return true;
	}

	/// Make any modifications to parsed integer
	/// @param parser The parser
	/// @param iValue The parsed integer
	/// @return The modified value
	fn modify(&self, parser: &crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser, i_value: i32) -> i32 {
		return i_value;
	}

	fn parse(&self, parser: &crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser, calendar: &java::util::Calendar, source: &java::lang::String, pos: &java::text::ParsePosition, max_width: i32) -> bool {
		let mut idx: i32 = pos.getIndex();
		let mut last: i32 = source.length();
		if max_width == 0 {
			// if no maxWidth, strip leading white space
			{
				while idx < last {
					/* final */ let c: char = source.charAt(idx);
					if !Character::isWhitespace(c) {
						break;
					}
					idx += 1;
				}
			}
			pos.setIndex(idx);
		} else {
			/* final */ let end: i32 = idx + max_width;
			if last > end {
				last = end;
			}
		}
		{
			while idx < last {
				/* final */ let c: char = source.charAt(idx);
				if !Character::isDigit(c) {
					break;
				}
				idx += 1;
			}
		}
		if pos.getIndex() == idx {
			pos.setErrorIndex(idx);
			return false;
		}
		/* final */ let value: i32 = Integer::parseInt(&source.substring(&pos.getIndex(), idx));
		pos.setIndex(idx);
		calendar.set(self.field, &self.modify(parser, value));
		return true;
	}

	/// Converts this instance to a handy debug string.
	/// @since 3.12.0
	pub fn to_string(&self) -> java::lang::String {
		return "NumberStrategy [field=" + self.field + "]";
	}
}

/// A strategy to parse a single field from the parsing pattern
struct PatternStrategy {
	base: Strategy,
	pattern: java::util::regex::Pattern,
}

impl PatternStrategy {
	fn create_pattern(&mut self, regex: &java::lang::String) {
		self.pattern = Pattern::compile(regex);
	}

	fn create_pattern(&mut self, regex: &java::lang::StringBuilder) {
		self.create_pattern(&regex.toString());
	}

	/// Is this field a number? The default implementation returns false.
	/// @return true, if field is a number
	fn is_number(&self) -> bool {
		return false;
	}

	fn parse(&self, parser: &crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser, calendar: &java::util::Calendar, source: &java::lang::String, pos: &java::text::ParsePosition, max_width: i32) -> bool {
		/* final */ let matcher: Matcher = self.pattern.matcher(&source.substring(&pos.getIndex()));
		if !matcher.lookingAt() {
			pos.setErrorIndex(&pos.getIndex());
			return false;
		}
		pos.setIndex(pos.getIndex() + matcher.end(1));
		self.set_calendar(parser, calendar, &matcher.group(1));
		return true;
	}

	fn set_calendar(&self, parser: &crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser, calendar: &java::util::Calendar, value: &java::lang::String) {}

	/// Converts this instance to a handy debug string.
	/// @since 3.12.0
	pub fn to_string(&self) -> java::lang::String {
		return self.getClass().getSimpleName() + " [pattern=" + self.pattern + "]";
	}
}

/// A strategy to parse a single field from the parsing pattern
struct Strategy;

impl Strategy {
	/// Is this field a number? The default implementation returns false.
	/// @return true, if field is a number
	fn is_number(&self) -> bool {
		return false;
	}

	fn parse(&self, parser: &crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser, calendar: &java::util::Calendar, source: &java::lang::String, pos: &java::text::ParsePosition, max_width: i32) -> bool {}
}

/// Holds strategy and field width
struct StrategyAndWidth {
	strategy: crate::org::apache::commons::lang3::time::fast_date_parser::Strategy,
	width: i32,
}

impl StrategyAndWidth {
	fn new(strategy: &crate::org::apache::commons::lang3::time::fast_date_parser::Strategy, width: i32) -> crate::org::apache::commons::lang3::time::fast_date_parser::StrategyAndWidth {
		let mut self_ = StrategyAndWidth {
			strategy: null,
			width: 0,
		};

		self_.strategy = Objects::requireNonNull(strategy, "strategy");
		self_.width = width;
		self_
	}

	fn get_max_width(&self, lt: &java::util::ListIterator) -> i32 {
		if !self.strategy.is_number() || !lt.hasNext() {
			return 0;
		}
		/* final */ let next_strategy: Strategy = lt.next().strategy;
		lt.previous();
		return if next_strategy.is_number() { self.width } else { 0 };
	}

	pub fn to_string(&self) -> java::lang::String {
		return "StrategyAndWidth [strategy=" + self.strategy + ", width=" + self.width + "]";
	}
}

/// Parse format into Strategies
struct StrategyParser {
	defining_calendar: java::util::Calendar,
	current_idx: i32,
}

impl StrategyParser {
	fn new(defining_calendar: &java::util::Calendar) -> crate::org::apache::commons::lang3::time::fast_date_parser::StrategyParser {
		let mut self_ = StrategyParser {
			defining_calendar: null,
			current_idx: 0,
		};

		self_.definingCalendar = Objects::requireNonNull(defining_calendar, "definingCalendar");
		self_
	}

	fn get_next_strategy(&mut self) -> crate::org::apache::commons::lang3::time::fast_date_parser::StrategyAndWidth {
		if self.current_idx >= pattern.length() {
			unimplemented!();
		}
		/* final */ let c: char = pattern.charAt(self.current_idx);
		if CharUtils::is_ascii_alpha(c) {
			return self.letter_pattern(c);
		}
		return self.literal()?;
	}

	fn letter_pattern(&mut self, c: u16) -> crate::org::apache::commons::lang3::time::fast_date_parser::StrategyAndWidth {
		/* final */ let begin: i32 = self.current_idx;
		while { self.current_idx += 1; self.current_idx } < pattern.length() {
			if pattern.charAt(self.current_idx) != c {
				break;
			}
		}
		/* final */ let width: i32 = self.current_idx - begin;
		return StrategyAndWidth::new(&self.get_strategy(c, width, self.defining_calendar)?, width);
	}

	fn literal(&mut self) -> crate::org::apache::commons::lang3::time::fast_date_parser::StrategyAndWidth {
		let mut active_quote: bool = false;
		/* final */ let sb: StringBuilder = StringBuilder::new();
		while self.current_idx < pattern.length() {
			/* final */ let c: char = pattern.charAt(self.current_idx);
			if !active_quote && CharUtils::is_ascii_alpha(c) {
				break;
			}
			if c == '\'' && ({ self.current_idx += 1; self.current_idx } == pattern.length() || pattern.charAt(self.current_idx) != '\'') {
				active_quote = !active_quote;
				continue;
			}
			self.current_idx += 1;
			sb.append(c);
		}
		if active_quote {
			return Err(IllegalArgumentException::new("Unterminated quote"));
		}
		/* final */ let format_field: String = sb.toString();
		return StrategyAndWidth::new(CopyQuotedStrategy::new(format_field), &format_field.length());
	}
}

/// A strategy that handles a time zone field in the parsing pattern
struct TimeZoneStrategy {
	base: PatternStrategy,
	locale: java::util::Locale,
	tz_names: java::util::Map = TreeMap::new(String::CASE_INSENSITIVE_ORDER),
}

impl TimeZoneStrategy {
	const RFC_822_TIME_ZONE: java::lang::String = "[+-]\\d{4}";

	const GMT_OPTION: java::lang::String = crate::org::apache::commons::lang3::time::time_zones::TimeZones::GMT_ID + "[+-]\\d{1,2}:\\d{2}";

	const ID: i32 = 0;

	/// Tests whether to skip the given time zone, true if TimeZone.getTimeZone().
	/// <p>
	/// On Java 25 and up, skips short IDs if {@code ignoreTimeZoneShortIDs} is true.
	/// </p>
	/// <p>
	/// This method is package private only for testing.
	/// </p>
	/// @param tzId the ID to test.
	/// @return Whether to skip the given time zone ID.
	fn skip_time_zone(tz_id: &java::lang::String) -> bool {
		return tz_id.equalsIgnoreCase(crate::org::apache::commons::lang3::time::time_zones::TimeZones::GMT_ID);
	}

	fn new(locale: &java::util::Locale) -> crate::org::apache::commons::lang3::time::fast_date_parser::TimeZoneStrategy {
		let mut self_ = TimeZoneStrategy {
			base: PatternStrategy::new(),
			locale: null,
			..
		};

		self_.locale = LocaleUtils::to_locale(locale);
		/* final */ let sb: StringBuilder = StringBuilder::new();
		sb.append("((?iu)" + crate::org::apache::commons::lang3::time::fast_date_parser::TimeZoneStrategy::RFC_822_TIME_ZONE + "|" + crate::org::apache::commons::lang3::time::fast_date_parser::TimeZoneStrategy::GMT_OPTION);
		/* final */ let sorted: Set = TreeSet::new(crate::org::apache::commons::lang3::time::fast_date_parser::LONGER_FIRST_LOWERCASE);
		// Order is undefined.
		// TODO Use of getZoneStrings() is discouraged per its Javadoc.
		/* final */ let zones: [[String; _]; _] = DateFormatSymbols::getInstance(locale).getZoneStrings();
		for /* final */ zone_names in zones {
			// offset 0 is the time zone ID and is not localized
			/* final */ let tz_id: String = zone_names[crate::org::apache::commons::lang3::time::fast_date_parser::TimeZoneStrategy::ID];
			if crate::org::apache::commons::lang3::time::fast_date_parser::TimeZoneStrategy::skip_time_zone(tz_id) {
				continue;
			}
			/* final */ let tz: TimeZone = TimeZones::get_time_zone(tz_id);
			// offset 1 is long standard name
			// offset 2 is short standard name
			/* final */ let standard: TzInfo = TzInfo::new(tz, false);
			let mut tz_info: TzInfo = standard;
			for i in 1..zone_names.length {
				match i {
					// offset 3 is long daylight savings (or summertime) name
					3 => {
						// offset 4 is the short summertime name
						tz_info = TzInfo::new(tz, true);
					},
					// offset 5 starts additional names, probably standard time
					5 => {
						tz_info = standard;
					},
					_ => {
					}
				}
				/* final */ let zone_name: String = zone_names[i];
				// ignore the data associated with duplicates supplied in the additional names
				if zone_name != null && sorted.add(zone_name) {
					self_.tz_names.put(zone_name, tz_info);
				}
			}
		}
		// Order is undefined.
		for /* final */ tz_id in ArraySorter::sort(&TimeZone::getAvailableIDs()) {
			if crate::org::apache::commons::lang3::time::fast_date_parser::TimeZoneStrategy::skip_time_zone(tz_id) {
				continue;
			}
			/* final */ let tz: TimeZone = TimeZones::get_time_zone(tz_id);
			/* final */ let zone_name: String = tz.getDisplayName(locale);
			if sorted.add(zone_name) {
				self_.tz_names.put(zone_name, TzInfo::new(tz, &tz.observesDaylightTime()));
			}
		}
		// order the regex alternatives with longer strings first, greedy
		// match will ensure the longest string will be consumed
		sorted.forEach(|zone_name| crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser::simple_quote(&sb.append('|'), zone_name));
		sb.append(")");
		self_.create_pattern(sb);
		self_
	}

	/// {@inheritDoc}
	fn set_calendar(&self, parser: &crate::org::apache::commons::lang3::time::fast_date_parser::FastDateParser, calendar: &java::util::Calendar, time_zone: &java::lang::String) /* thrown(java.lang.IllegalStateException) */ {
		/* final */ let tz: TimeZone = FastTimeZone::get_gmt_time_zone(time_zone);
		if tz != null {
			calendar.setTimeZone(tz);
		} else {
			let mut tz_info: TzInfo = self.tz_names.get(time_zone);
			if tz_info == null {
				// match missing the optional trailing period
				tz_info = self.tz_names.get(time_zone + '.');
				if tz_info == null {
					// show chars in case this is multiple byte character issue
					/* final */ let char_array: [char; _] = time_zone.toCharArray();
					return Err(IllegalStateException::new(&String::format("Can't find time zone '%s' (%d %s) in %s", time_zone, char_array.length, &Arrays::toString(char_array), TreeSet::new(&self.tz_names.keySet()))));
				}
			}
			calendar.set(Calendar::DST_OFFSET, tz_info.dstOffset);
			calendar.set(Calendar::ZONE_OFFSET, &tz_info.zone.getRawOffset());
		}
	}

	/// Converts this instance to a handy debug string.
	/// @since 3.12.0
	pub fn to_string(&self) -> java::lang::String {
		return "TimeZoneStrategy [locale=" + self.locale + ", tzNames=" + self.tz_names + ", pattern=" + self.base.pattern + "]";
	}
}

struct TzInfo {
	zone: java::util::TimeZone,
	dst_offset: i32,
}

impl TzInfo {
	fn new(tz: &java::util::TimeZone, use_dst: bool) -> crate::org::apache::commons::lang3::time::fast_date_parser::TzInfo {
		let mut self_ = TzInfo {
			zone: null,
			dst_offset: 0,
		};

		self_.zone = tz;
		self_.dst_offset = if use_dst { tz.getDSTSavings() } else { 0 };
		self_
	}

	pub fn to_string(&self) -> java::lang::String {
		return "TzInfo [zone=" + self.zone + ", dstOffset=" + self.dst_offset + "]";
	}
}