use java::util::TimeZone;
use java::util::regex::Matcher;
use java::util::regex::Pattern;

/// Faster methods to produce custom time zones.
/// @since 3.7
pub struct FastTimeZone;

impl FastTimeZone {
	static GMT_PATTERN: /* Java */ java::util::regex::Pattern /**/ = Pattern::compile("^(?:(?i)GMT)?([+-])?(\\d\\d?)?(:?(\\d\\d?))?$");

	static GREENWICH: /* Java */ java::util::TimeZone /**/ = GmtTimeZone::new(false, 0, 0);

	/// Gets the GMT TimeZone.
	/// @return A TimeZone with a raw offset of zero.
	pub fn get_gmt_time_zone() -> /* Java */ java::util::TimeZone /**/ {
		return self.GREENWICH;
	}

	/// Gets a TimeZone with GMT offsets.  A GMT offset must be either 'Z', or 'UTC', or match
	/// <em>(GMT)? hh?(:?mm?)?</em>, where h and m are digits representing hours and minutes.
	/// @param pattern The GMT offset
	/// @return A TimeZone with offset from GMT or null, if pattern does not match.
	pub fn get_gmt_time_zone(pattern: String) -> /* Java */ java::util::TimeZone /**/ {
		if "Z".equals(pattern) || "UTC".equals(pattern) {
			return self.GREENWICH;
		}
		/* final */ let m: Matcher = self.GMT_PATTERN.matcher(pattern);
		if m.matches() {
			/* final */ let hours: i32 = org::apache::commons::lang3::time::fast_time_zone::FastTimeZone::parse_int(&m.group(2));
			/* final */ let minutes: i32 = org::apache::commons::lang3::time::fast_time_zone::FastTimeZone::parse_int(&m.group(4));
			if hours == 0 && minutes == 0 {
				return self.GREENWICH;
			}
			return GmtTimeZone::new(&org::apache::commons::lang3::time::fast_time_zone::FastTimeZone::parse_sign(&m.group(1)), hours, minutes);
		}
		unimplemented!();
	}

	/// Gets a TimeZone, looking first for GMT custom ids, then falling back to Olson ids.
	/// A GMT custom id can be 'Z', or 'UTC', or has an optional prefix of GMT,
	/// followed by sign, hours digit(s), optional colon(':'), and optional minutes digits.
	/// i.e. <em>[GMT] (+|-) Hours [[:] Minutes]</em>
	/// @param id A GMT custom id (or Olson id
	/// @return A time zone
	pub fn get_time_zone(id: String) -> /* Java */ java::util::TimeZone /**/ {
		/* final */ let tz: TimeZone = org::apache::commons::lang3::time::fast_time_zone::FastTimeZone::get_gmt_time_zone(id);
		if tz != null {
			return tz;
		}
		return TimeZones::get_time_zone(id);
	}

	fn parse_int(group: String) -> i32 {
		return if group != null { Integer::parseInt(group) } else { 0 };
	}

	fn parse_sign(group: String) -> bool {
		return group != null && group.charAt(0) == '-';
	}

	fn new() -> org::apache::commons::lang3::time::fast_time_zone::FastTimeZone {}
}