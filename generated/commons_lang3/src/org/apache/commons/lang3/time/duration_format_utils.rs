use java::text::SimpleDateFormat;
use java::util::ArrayList;
use java::util::Calendar;
use java::util::Date;
use java::util::GregorianCalendar;
use java::util::Objects;
use java::util::TimeZone;
use java::util::stream::Stream;
use crate::org::apache::commons::lang3::string_utils::StringUtils;
use crate::org::apache::commons::lang3::strings::Strings;
use crate::org::apache::commons::lang3::validate::Validate;

/// Duration formatting utilities and constants. The following table describes the tokens
/// used in the pattern language for formatting.
/// <table border="1">
/// <caption>Pattern Tokens</caption>
/// <tr><th>character</th><th>duration element</th></tr>
/// <tr><td>y</td><td>years</td></tr>
/// <tr><td>M</td><td>months</td></tr>
/// <tr><td>d</td><td>days</td></tr>
/// <tr><td>H</td><td>hours</td></tr>
/// <tr><td>m</td><td>minutes</td></tr>
/// <tr><td>s</td><td>seconds</td></tr>
/// <tr><td>S</td><td>milliseconds</td></tr>
/// <tr><td>'text'</td><td>arbitrary text content</td></tr>
/// </table>
/// <strong>Note: It's not currently possible to include a single-quote in a format.</strong>
/// <br>
/// Token values are printed using decimal digits.
/// A token character can be repeated to ensure that the field occupies a certain minimum
/// size. Values will be left-padded with 0 unless padding is disabled in the method invocation.
/// <br>
/// Tokens can be marked as optional by surrounding them with brackets [ ]. These tokens will
/// only be printed if the token value is non-zero. Literals within optional blocks will only be
/// printed if the preceding non-literal token is non-zero. Leading optional literals will only
/// be printed if the following non-literal is non-zero.
/// Multiple optional blocks can be used to group literals with the desired token.
/// <p>
/// Notes on Optional Tokens:<br>
/// <strong>Multiple optional tokens without literals can result in impossible to understand output.</strong><br>
/// <strong>Patterns where all tokens are optional can produce empty strings.</strong><br>
/// (See examples below)
/// </p>
/// <br>
/// <table border="1">
/// <caption>Example Output</caption>
/// <tr><th>pattern</th><th>Duration.ofDays(1)</th><th>Duration.ofHours(1)</th><th>Duration.ofMinutes(1)</th><th>Duration.ZERO</th></tr>
/// <tr><td>d'd'H'h'm'm's's'</td><td>1d0h0m0s</td><td>0d1h0m0s</td><td>0d0h1m0s</td><td>0d0h0m0s</td></tr>
/// <tr><td>d'd'[H'h'm'm']s's'</td><td>1d0s</td><td>0d1h0s</td><td>0d1m0s</td><td>0d0s</td></tr>
/// <tr><td>[d'd'H'h'm'm']s's'</td><td>1d0s</td><td>1h0s</td><td>1m0s</td><td>0s</td></tr>
/// <tr><td>[d'd'H'h'm'm's's']</td><td>1d</td><td>1h</td><td>1m</td><td></td></tr>
/// <tr><td>['{'d'}']HH':'mm</td><td>{1}00:00</td><td>01:00</td><td>00:01</td><td>00:00</td></tr>
/// <tr><td>['{'dd'}']['&lt;'HH'&gt;']['('mm')']</td><td>{01}</td><td>&lt;01&gt;</td><td>(00)</td><td></td></tr>
/// <tr><td>[dHms]</td><td>1</td><td>1</td><td>1</td><td></td></tr>
/// </table>
/// <strong>Note: Optional blocks cannot be nested.</strong>
/// @since 2.1
pub struct DurationFormatUtils;

impl DurationFormatUtils {
	const MINUTES_PER_HOUR: i32 = 60;

	const SECONDS_PER_MINUTES: i32 = 60;

	const HOURS_PER_DAY: i32 = 24;

	pub const ISO_EXTENDED_FORMAT_PATTERN: java::lang::String = "'P'yyyy'Y'M'M'd'DT'H'H'm'M's.SSS'S'";

	const y: java::lang::String = "y";

	const M: java::lang::String = "M";

	const d: java::lang::String = "d";

	const H: java::lang::String = "H";

	const m: java::lang::String = "m";

	const s: java::lang::String = "s";

	const S: java::lang::String = "S";

	/// The internal method to do the formatting.
	/// @param tokens  the tokens
	/// @param years  the number of years
	/// @param months  the number of months
	/// @param days  the number of days
	/// @param hours  the number of hours
	/// @param minutes  the number of minutes
	/// @param seconds  the number of seconds
	/// @param milliseconds  the number of millis
	/// @param padWithZeros  whether to pad
	/// @return the formatted string
	fn format(tokens: &[crate::org::apache::commons::lang3::time::duration_format_utils::Token], years: i64, months: i64, days: i64, hours: i64, minutes: i64, seconds: i64, milliseconds: i64, pad_with_zeros: bool) -> java::lang::String {
		/* final */ let buffer: StringBuilder = StringBuilder::new();
		let mut last_output_seconds: bool = false;
		let mut last_output_zero: bool = false;
		let mut optional_start: i32 = -1;
		let mut first_optional_non_literal: bool = false;
		let mut optional_index: i32 = -1;
		let mut in_optional: bool = false;
		for /* final */ token in tokens {
			/* final */ let value: Object = token.get_value();
			/* final */ let is_literal: bool = java::lang::instance_of::<StringBuilder>(value);
			/* final */ let count: i32 = token.get_count();
			if optional_index != token.optionalIndex {
				optional_index = token.optionalIndex;
				if optional_index > -1 {
					//entering new optional block
					optional_start = buffer.length();
					last_output_zero = false;
					in_optional = true;
					first_optional_non_literal = false;
				} else {
					//leaving optional block
					in_optional = false;
				}
			}
			if is_literal {
				if !in_optional || !last_output_zero {
					buffer.append(&value.toString());
				}
			} else if value.equals(crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::y) {
				last_output_seconds = false;
				last_output_zero = years == 0;
				if !in_optional || !last_output_zero {
					buffer.append(&crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::padded_value(years, pad_with_zeros, count));
				}
			} else if value.equals(crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::M) {
				last_output_seconds = false;
				last_output_zero = months == 0;
				if !in_optional || !last_output_zero {
					buffer.append(&crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::padded_value(months, pad_with_zeros, count));
				}
			} else if value.equals(crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::d) {
				last_output_seconds = false;
				last_output_zero = days == 0;
				if !in_optional || !last_output_zero {
					buffer.append(&crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::padded_value(days, pad_with_zeros, count));
				}
			} else if value.equals(crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::H) {
				last_output_seconds = false;
				last_output_zero = hours == 0;
				if !in_optional || !last_output_zero {
					buffer.append(&crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::padded_value(hours, pad_with_zeros, count));
				}
			} else if value.equals(crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::m) {
				last_output_seconds = false;
				last_output_zero = minutes == 0;
				if !in_optional || !last_output_zero {
					buffer.append(&crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::padded_value(minutes, pad_with_zeros, count));
				}
			} else if value.equals(crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::s) {
				last_output_seconds = true;
				last_output_zero = seconds == 0;
				if !in_optional || !last_output_zero {
					buffer.append(&crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::padded_value(seconds, pad_with_zeros, count));
				}
			} else if value.equals(crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::S) {
				last_output_zero = milliseconds == 0;
				if !in_optional || !last_output_zero {
					if last_output_seconds {
						// ensure at least 3 digits are displayed even if padding is not selected
						/* final */ let width: i32 = if pad_with_zeros { Math::max(3, count) } else { 3 };
						buffer.append(&crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::padded_value(milliseconds, true, width));
					} else {
						buffer.append(&crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::padded_value(milliseconds, pad_with_zeros, count));
					}
				}
				last_output_seconds = false;
			}
			//as soon as we hit first nonliteral in optional, check for literal prefix
			if in_optional && !is_literal && !first_optional_non_literal {
				first_optional_non_literal = true;
				if last_output_zero {
					buffer.delete(optional_start, &buffer.length());
				}
			}
		}
		return buffer.toString();
	}

	/// Formats the time gap as a string, using the specified format, and padding with zeros.
	/// <p>This method formats durations using the days and lower fields of the
	/// format pattern. Months and larger are not used.</p>
	/// @param durationMillis  the duration to format
	/// @param format  the way in which to format the duration, not null
	/// @return the formatted duration, not null
	/// @throws IllegalArgumentException if durationMillis is negative
	pub fn format_duration(duration_millis: i64, format: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::format_duration(duration_millis, format, true);
	}

	/// Formats the time gap as a string, using the specified format.
	/// Padding the left-hand side side of numbers with zeroes is optional.
	/// <p>This method formats durations using the days and lower fields of the
	/// format pattern. Months and larger are not used.</p>
	/// @param durationMillis  the duration to format
	/// @param format  the way in which to format the duration, not null
	/// @param padWithZeros  whether to pad the left-hand side side of numbers with 0's
	/// @return the formatted duration, not null
	/// @throws IllegalArgumentException if durationMillis is negative
	pub fn format_duration(duration_millis: i64, format: &java::lang::String, pad_with_zeros: bool) -> java::lang::String {
		Validate::inclusive_between(0, Long::MAX_VALUE, duration_millis, "durationMillis must not be negative")?;
		/* final */ let tokens: [Token; _] = crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::lexx(format)?;
		let mut days: i64 = 0;
		let mut hours: i64 = 0;
		let mut minutes: i64 = 0;
		let mut seconds: i64 = 0;
		let mut milliseconds: i64 = duration_millis;
		if Token::contains_token_with_value(tokens, crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::d) {
			days = milliseconds / crate::org::apache::commons::lang3::time::date_utils::DateUtils::MILLIS_PER_DAY;
			milliseconds -= days * crate::org::apache::commons::lang3::time::date_utils::DateUtils::MILLIS_PER_DAY;
		}
		if Token::contains_token_with_value(tokens, crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::H) {
			hours = milliseconds / crate::org::apache::commons::lang3::time::date_utils::DateUtils::MILLIS_PER_HOUR;
			milliseconds -= hours * crate::org::apache::commons::lang3::time::date_utils::DateUtils::MILLIS_PER_HOUR;
		}
		if Token::contains_token_with_value(tokens, crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::m) {
			minutes = milliseconds / crate::org::apache::commons::lang3::time::date_utils::DateUtils::MILLIS_PER_MINUTE;
			milliseconds -= minutes * crate::org::apache::commons::lang3::time::date_utils::DateUtils::MILLIS_PER_MINUTE;
		}
		if Token::contains_token_with_value(tokens, crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::s) {
			seconds = milliseconds / crate::org::apache::commons::lang3::time::date_utils::DateUtils::MILLIS_PER_SECOND;
			milliseconds -= seconds * crate::org::apache::commons::lang3::time::date_utils::DateUtils::MILLIS_PER_SECOND;
		}
		return crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::format(tokens, 0, 0, days, hours, minutes, seconds, milliseconds, pad_with_zeros);
	}

	/// Formats the time gap as a string.
	/// <p>The format used is ISO 8601-like: {@code HH:mm:ss.SSS}.</p>
	/// @param durationMillis  the duration to format
	/// @return the formatted duration, not null
	/// @throws IllegalArgumentException if durationMillis is negative
	pub fn format_duration_h_m_s(duration_millis: i64) -> java::lang::String {
		return crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::format_duration(duration_millis, "HH:mm:ss.SSS");
	}

	/// Formats the time gap as a string.
	/// <p>The format used is the ISO 8601 period format.</p>
	/// <p>This method formats durations using the days and lower fields of the
	/// ISO format pattern, such as P7D6TH5M4.321S.</p>
	/// @param durationMillis  the duration to format
	/// @return the formatted duration, not null
	/// @throws IllegalArgumentException if durationMillis is negative
	pub fn format_duration_i_s_o(duration_millis: i64) -> java::lang::String {
		return crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::format_duration(duration_millis, crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::ISO_EXTENDED_FORMAT_PATTERN, false)?;
	}

	/// Formats an elapsed time into a pluralization correct string.
	/// <p>This method formats durations using the days and lower fields of the
	/// format pattern. Months and larger are not used.</p>
	/// @param durationMillis  the elapsed time to report in milliseconds
	/// @param suppressLeadingZeroElements  suppresses leading 0 elements
	/// @param suppressTrailingZeroElements  suppresses trailing 0 elements
	/// @return the formatted text in days/hours/minutes/seconds, not null
	/// @throws IllegalArgumentException if durationMillis is negative
	pub fn format_duration_words(duration_millis: i64, suppress_leading_zero_elements: bool, suppress_trailing_zero_elements: bool) -> java::lang::String {
		// This method is generally replaceable by the format method, but
		// there are a series of tweaks and special cases that require
		// trickery to replicate.
		let mut duration: String = crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::format_duration(duration_millis, "d' days 'H' hours 'm' minutes 's' seconds'");
		if suppress_leading_zero_elements {
			// this is a temporary marker on the front. Like ^ in regexp.
			duration = " " + duration;
			/* final */ let text: String = duration;
			let mut tmp: String = crate::org::apache::commons::lang3::strings::CS.replace_once(text, " 0 days", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
			if tmp.length() != duration.length() {
				duration = tmp;
				/* final */ let text1: String = duration;
				tmp = crate::org::apache::commons::lang3::strings::CS.replace_once(text1, " 0 hours", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
				if tmp.length() != duration.length() {
					duration = tmp;
					/* final */ let text2: String = duration;
					tmp = crate::org::apache::commons::lang3::strings::CS.replace_once(text2, " 0 minutes", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
					duration = tmp;
				}
			}
			if !duration.isEmpty() {
				// strip the space off again
				duration = duration.substring(1);
			}
		}
		if suppress_trailing_zero_elements {
			/* final */ let text: String = duration;
			let mut tmp: String = crate::org::apache::commons::lang3::strings::CS.replace_once(text, " 0 seconds", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
			if tmp.length() != duration.length() {
				duration = tmp;
				/* final */ let text1: String = duration;
				tmp = crate::org::apache::commons::lang3::strings::CS.replace_once(text1, " 0 minutes", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
				if tmp.length() != duration.length() {
					duration = tmp;
					/* final */ let text2: String = duration;
					tmp = crate::org::apache::commons::lang3::strings::CS.replace_once(text2, " 0 hours", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
					if tmp.length() != duration.length() {
						/* final */ let text3: String = tmp;
						duration = crate::org::apache::commons::lang3::strings::CS.replace_once(text3, " 0 days", crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
					}
				}
			}
		}
		// handle plurals
		duration = " " + duration;
		/* final */ let text: String = duration;
		duration = crate::org::apache::commons::lang3::strings::CS.replace_once(text, " 1 seconds", " 1 second");
		/* final */ let text1: String = duration;
		duration = crate::org::apache::commons::lang3::strings::CS.replace_once(text1, " 1 minutes", " 1 minute");
		/* final */ let text2: String = duration;
		duration = crate::org::apache::commons::lang3::strings::CS.replace_once(text2, " 1 hours", " 1 hour");
		/* final */ let text3: String = duration;
		duration = crate::org::apache::commons::lang3::strings::CS.replace_once(text3, " 1 days", " 1 day");
		return duration.trim();
	}

	/// Formats the time gap as a string, using the specified format.
	/// Padding the left-hand side side of numbers with zeroes is optional.
	/// @param startMillis  the start of the duration
	/// @param endMillis  the end of the duration
	/// @param format  the way in which to format the duration, not null
	/// @return the formatted duration, not null
	/// @throws IllegalArgumentException if startMillis is greater than endMillis
	pub fn format_period(start_millis: i64, end_millis: i64, format: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::format_period(start_millis, end_millis, format, true, &TimeZone::getDefault());
	}

	/// <p>Formats the time gap as a string, using the specified format.
	/// Padding the left-hand side side of numbers with zeroes is optional and
	/// the time zone may be specified.
	/// <p>When calculating the difference between months/days, it chooses to
	/// calculate months first. So when working out the number of months and
	/// days between January 15th and March 10th, it choose 1 month and
	/// 23 days gained by choosing January-&gt;February = 1 month and then
	/// calculating days forwards, and not the 1 month and 26 days gained by
	/// choosing March -&gt; February = 1 month and then calculating days
	/// backwards.</p>
	/// <p>For more control, the <a href="https://www.joda.org/joda-time/">Joda-Time</a>
	/// library is recommended.</p>
	/// @param startMillis  the start of the duration
	/// @param endMillis  the end of the duration
	/// @param format  the way in which to format the duration, not null
	/// @param padWithZeros  whether to pad the left-hand side side of numbers with 0's
	/// @param timezone  the millis are defined in
	/// @return the formatted duration, not null
	/// @throws IllegalArgumentException if startMillis is greater than endMillis
	pub fn format_period(start_millis: i64, end_millis: i64, format: &java::lang::String, pad_with_zeros: bool, timezone: &java::util::TimeZone) -> java::lang::String {
		Validate::is_true(start_millis <= end_millis, "startMillis must not be greater than endMillis")?;
		// Used to optimize for differences under 28 days and
		// called formatDuration(millis, format); however this did not work
		// over leap years.
		// TODO: Compare performance to see if anything was lost by
		// losing this optimization.
		/* final */ let tokens: [Token; _] = crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::lexx(format)?;
		// time zones get funky around 0, so normalizing everything to GMT
		// stops the hours being off
		/* final */ let start: Calendar = Calendar::getInstance(timezone);
		start.setTime(Date::new(start_millis));
		/* final */ let end: Calendar = Calendar::getInstance(timezone);
		end.setTime(Date::new(end_millis));
		// initial estimates
		let mut milliseconds: i64 = end.get(Calendar::MILLISECOND) - start.get(Calendar::MILLISECOND);
		let mut seconds: i32 = end.get(Calendar::SECOND) - start.get(Calendar::SECOND);
		let mut minutes: i32 = end.get(Calendar::MINUTE) - start.get(Calendar::MINUTE);
		let mut hours: i32 = end.get(Calendar::HOUR_OF_DAY) - start.get(Calendar::HOUR_OF_DAY);
		let mut days: i32 = end.get(Calendar::DAY_OF_MONTH) - start.get(Calendar::DAY_OF_MONTH);
		let mut months: i32 = end.get(Calendar::MONTH) - start.get(Calendar::MONTH);
		let mut years: i32 = end.get(Calendar::YEAR) - start.get(Calendar::YEAR);
		// each initial estimate is adjusted in case it is under 0
		while milliseconds < 0 {
			milliseconds += crate::org::apache::commons::lang3::time::date_utils::DateUtils::MILLIS_PER_SECOND;
			seconds -= 1;
		}
		while seconds < 0 {
			seconds += crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::SECONDS_PER_MINUTES;
			minutes -= 1;
		}
		while minutes < 0 {
			minutes += crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::MINUTES_PER_HOUR;
			hours -= 1;
		}
		while hours < 0 {
			hours += crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::HOURS_PER_DAY;
			days -= 1;
		}
		if Token::contains_token_with_value(tokens, crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::M) {
			while days < 0 {
				days += start.getActualMaximum(Calendar::DAY_OF_MONTH);
				months -= 1;
				start.add(Calendar::MONTH, 1);
			}
			while months < 0 {
				months += 12;
				years -= 1;
			}
			if !Token::contains_token_with_value(tokens, crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::y) && years != 0 {
				while years != 0 {
					months += 12 * years;
					years = 0;
				}
			}
		} else {
			if !Token::contains_token_with_value(tokens, crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::y) {
				let mut target: i32 = end.get(Calendar::YEAR);
				if months < 0 {
					// target is end-year -1
					target -= 1;
				}
				while start.get(Calendar::YEAR) != target {
					days += start.getActualMaximum(Calendar::DAY_OF_YEAR) - start.get(Calendar::DAY_OF_YEAR);
					// Not sure I grok why this is needed, but the brutal tests show it is
					if java::lang::instance_of::<GregorianCalendar>(start) && start.get(Calendar::MONTH) == Calendar::FEBRUARY && start.get(Calendar::DAY_OF_MONTH) == 29 {
						days += 1;
					}
					start.add(Calendar::YEAR, 1);
					days += start.get(Calendar::DAY_OF_YEAR);
				}
				years = 0;
			}
			while start.get(Calendar::MONTH) != end.get(Calendar::MONTH) {
				days += start.getActualMaximum(Calendar::DAY_OF_MONTH);
				start.add(Calendar::MONTH, 1);
			}
			months = 0;
			while days < 0 {
				days += start.getActualMaximum(Calendar::DAY_OF_MONTH);
				months -= 1;
				start.add(Calendar::MONTH, 1);
			}
		}
		if !Token::contains_token_with_value(tokens, crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::d) {
			hours += crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::HOURS_PER_DAY * days;
			days = 0;
		}
		if !Token::contains_token_with_value(tokens, crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::H) {
			minutes += crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::MINUTES_PER_HOUR * hours;
			hours = 0;
		}
		if !Token::contains_token_with_value(tokens, crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::m) {
			seconds += crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::SECONDS_PER_MINUTES * minutes;
			minutes = 0;
		}
		if !Token::contains_token_with_value(tokens, crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::s) {
			milliseconds += crate::org::apache::commons::lang3::time::date_utils::DateUtils::MILLIS_PER_SECOND * seconds;
			seconds = 0;
		}
		return crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::format(tokens, years, months, days, hours, minutes, seconds, milliseconds, pad_with_zeros);
	}

	/// Formats the time gap as a string.
	/// <p>The format used is the ISO 8601 period format.</p>
	/// @param startMillis  the start of the duration to format
	/// @param endMillis  the end of the duration to format
	/// @return the formatted duration, not null
	/// @throws IllegalArgumentException if startMillis is greater than endMillis
	pub fn format_period_i_s_o(start_millis: i64, end_millis: i64) -> java::lang::String {
		return crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::format_period(start_millis, end_millis, crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::ISO_EXTENDED_FORMAT_PATTERN, false, &TimeZone::getDefault())?;
	}

	/// Parses a classic date format string into Tokens
	/// @param format  the format to parse, not null
	/// @return array of Token[]
	fn lexx(format: &java::lang::String) -> &[crate::org::apache::commons::lang3::time::duration_format_utils::Token] {
		/* final */ let list: ArrayList = ArrayList::new(&format.length());
		let mut in_literal: bool = false;
		// Although the buffer is stored in a Token, the Tokens are only
		// used internally, so cannot be accessed by other threads
		let mut buffer: StringBuilder = null;
		let mut previous: Token = null;
		let mut in_optional: bool = false;
		let mut optional_index: i32 = -1;
		for i in 0..format.length() {
			/* final */ let ch: char = format.charAt(i);
			if in_literal && ch != '\'' {
				// buffer can't be null if inLiteral is true
				buffer.append(ch);
				continue;
			}
			let mut value: String = null;
			match ch {
				// TODO: Need to handle escaping of '
				'[' => {
					if in_optional {
						return Err(IllegalArgumentException::new("Nested optional block at index: " + i));
					}
					optional_index += 1;
					in_optional = true;
				},
				']' => {
					if !in_optional {
						return Err(IllegalArgumentException::new("Attempting to close unopened optional block at index: " + i));
					}
					in_optional = false;
				},
				'\'' => {
					if in_literal {
						buffer = null;
						in_literal = false;
					} else {
						buffer = StringBuilder::new();
						list.add(Token::new(buffer, in_optional, optional_index));
						in_literal = true;
					}
				},
				'y' => {
					value = crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::y;
				},
				'M' => {
					value = crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::M;
				},
				'd' => {
					value = crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::d;
				},
				'H' => {
					value = crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::H;
				},
				'm' => {
					value = crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::m;
				},
				's' => {
					value = crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::s;
				},
				'S' => {
					value = crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils::S;
				},
				_ => {
					if buffer == null {
						buffer = StringBuilder::new();
						list.add(Token::new(buffer, in_optional, optional_index));
					}
					buffer.append(ch);
				}
			}
			if value != null {
				if previous != null && previous.get_value().equals(value) {
					previous.increment();
				} else {
					/* final */ let token: Token = Token::new(value, in_optional, optional_index);
					list.add(token);
					previous = token;
				}
				buffer = null;
			}
		}
		if in_literal {
			// i.e. we have not found the end of the literal
			return Err(IllegalArgumentException::new("Unmatched quote in format: " + format));
		}
		if in_optional {
			// i.e. we have not found the end of the literal
			return Err(IllegalArgumentException::new("Unmatched optional in format: " + format));
		}
		return list.toArray(crate::org::apache::commons::lang3::time::duration_format_utils::EMPTY_ARRAY);
	}

	/// Converts a {@code long} to a {@link String} with optional
	/// zero padding.
	/// @param value the value to convert
	/// @param padWithZeros whether to pad with zeroes
	/// @param count the size to pad to (ignored if {@code padWithZeros} is false)
	/// @return the string result
	fn padded_value(value: i64, pad_with_zeros: bool, count: i32) -> java::lang::String {
		/* final */ let long_string: String = Long::toString(value);
		return if pad_with_zeros { StringUtils::left_pad(long_string, count, '0') } else { long_string };
	}

	pub fn new() -> crate::org::apache::commons::lang3::time::duration_format_utils::DurationFormatUtils {
		let mut self_ = DurationFormatUtils;
	// empty
		self_
	}
}

/// Element that is parsed from the format pattern.
struct Token {
	value: java::lang::CharSequence,
	count: i32,
	optional_index: i32,
}

impl Token {
	/// Helper method to determine if a set of tokens contain a value
	/// @param tokens set to look in
	/// @param value to look for
	/// @return boolean {@code true} if contained
	fn contains_token_with_value(tokens: &[crate::org::apache::commons::lang3::time::duration_format_utils::Token], value: &java::lang::Object) -> bool {
		return Stream::of(tokens).anyMatch(|token| token.get_value() == value);
	}

	fn new(value: &java::lang::CharSequence, optional: bool, optional_index: i32) -> crate::org::apache::commons::lang3::time::duration_format_utils::Token {
		let mut self_ = Token {
			value: null,
			count: 0,
			optional_index: -1,
		};

		self_.value = Objects::requireNonNull(value, "value");
		self_.count = 1;
		if optional {
			self_.optionalIndex = optional_index;
		}
		self_
	}

	/// Supports equality of this Token to another Token.
	/// @param obj2 Object to consider equality of
	/// @return boolean {@code true} if equal
	pub fn equals(&self, obj2: &java::lang::Object) -> bool {
		if java::lang::instance_of::<Token>(obj2) {
			/* final */ let tok2: Token = obj2 as Token;
			if self.value.getClass() != tok2.value.getClass() {
				return false;
			}
			if self.count != tok2.count {
				return false;
			}
			if java::lang::instance_of::<StringBuilder>(self.value) {
				return self.value.toString().equals(&tok2.value.toString());
			}
			if java::lang::instance_of::<Number>(self.value) {
				return self.value.equals(tok2.value);
			}
			return self.value == tok2.value;
		}
		return false;
	}

	/// Gets the current number of values represented
	/// @return int number of values represented
	fn get_count(&self) -> i32 {
		return self.count;
	}

	/// Gets the particular value this token represents.
	/// @return Object value, non-null.
	fn get_value(&self) -> java::lang::Object {
		return self.value;
	}

	/// Returns a hash code for the token equal to the
	/// hash code for the token's value. Thus 'TT' and 'TTTT'
	/// will have the same hash code.
	/// @return The hash code for the token
	pub fn hash_code(&self) -> i32 {
		return self.value.hashCode();
	}

	/// Adds another one of the value
	fn increment(&mut self) {
		self.count += 1;
	}

	/// Represents this token as a String.
	/// @return String representation of the token
	pub fn to_string(&self) -> java::lang::String {
		return StringUtils::repeat(&self.value.toString(), self.count);
	}
}

static EMPTY_ARRAY: &[crate::org::apache::commons::lang3::time::duration_format_utils::Token] = ;