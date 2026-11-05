use java::util::TimeZone;
use java::util::regex::Matcher;
use java::util::regex::Pattern;

/// Faster methods to produce custom time zones.
/// @since 3.7
pub struct FastTimeZone;

impl FastTimeZone {
	/// Gets the GMT TimeZone.
	/// @return A TimeZone with a raw offset of zero.
	pub fn get_gmt_time_zone() -> java::util::TimeZone {
		return crate::org::apache::commons::lang3::time::fast_time_zone::GREENWICH;
	}

	/// Gets a TimeZone with GMT offsets.  A GMT offset must be either 'Z', or 'UTC', or match
	/// <em>(GMT)? hh?(:?mm?)?</em>, where h and m are digits representing hours and minutes.
	/// @param pattern The GMT offset
	/// @return A TimeZone with offset from GMT or null, if pattern does not match.
	pub fn get_gmt_time_zone(pattern: &java::lang::String) -> java::util::TimeZone {
		if "Z".equals(pattern) || "UTC".equals(pattern) {
			return crate::org::apache::commons::lang3::time::fast_time_zone::GREENWICH;
		}
		/* final */ let m: Matcher = crate::org::apache::commons::lang3::time::fast_time_zone::GMT_PATTERN.matcher(pattern);
		if m.matches() {
			/* final */ let hours: i32 = crate::org::apache::commons::lang3::time::fast_time_zone::FastTimeZone::parse_int(&m.group(2));
			/* final */ let minutes: i32 = crate::org::apache::commons::lang3::time::fast_time_zone::FastTimeZone::parse_int(&m.group(4));
			if hours == 0 && minutes == 0 {
				return crate::org::apache::commons::lang3::time::fast_time_zone::GREENWICH;
			}
			return GmtTimeZone::new(&crate::org::apache::commons::lang3::time::fast_time_zone::FastTimeZone::parse_sign(&m.group(1)), hours, minutes);
		}
		unimplemented!();
	}

	/// Gets a TimeZone, looking first for GMT custom ids, then falling back to Olson ids.
	/// A GMT custom id can be 'Z', or 'UTC', or has an optional prefix of GMT,
	/// followed by sign, hours digit(s), optional colon(':'), and optional minutes digits.
	/// i.e. <em>[GMT] (+|-) Hours [[:] Minutes]</em>
	/// @param id A GMT custom id (or Olson id
	/// @return A time zone
	pub fn get_time_zone(id: &java::lang::String) -> java::util::TimeZone {
		/* final */ let tz: TimeZone = crate::org::apache::commons::lang3::time::fast_time_zone::FastTimeZone::get_gmt_time_zone(id);
		if tz != null {
			return tz;
		}
		return TimeZones::get_time_zone(id);
	}

	fn parse_int(group: &java::lang::String) -> i32 {
		return if group != null { Integer::parseInt(group) } else { 0 };
	}

	fn parse_sign(group: &java::lang::String) -> bool {
		return group != null && group.charAt(0) == '-';
	}

	fn new() -> crate::org::apache::commons::lang3::time::fast_time_zone::FastTimeZone {
		let mut self_ = FastTimeZone;
		self_
	}
}

static GMT_PATTERN: java::util::regex::Pattern = Pattern::compile("^(?:(?i)GMT)?([+-])?(\\d\\d?)?(:?(\\d\\d?))?$");

static GREENWICH: java::util::TimeZone = GmtTimeZone::new(false, 0, 0);