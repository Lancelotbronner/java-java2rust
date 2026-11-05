use java::util::Date;
use java::util::Objects;
use java::util::TimeZone;

/// Custom time zone that contains offset from GMT.
/// @since 3.7
struct GmtTimeZone {
	base: java::util::TimeZone,
	offset: i32,
	zone_id: java::lang::String,
}

impl GmtTimeZone {
	const MILLISECONDS_PER_MINUTE: i32 = 60 * 1000;

	const MINUTES_PER_HOUR: i32 = 60;

	const HOURS_PER_DAY: i32 = 24;

	const serialVersionUID: i64 = 1;

	fn two_digits(sb: &java::lang::StringBuilder, n: i32) -> java::lang::StringBuilder {
		return sb.append(('0' + n / 10) as char).append(('0' + n % 10) as char);
	}

	fn new(negate: bool, hours: i32, minutes: i32) /* thrown(java.lang.IllegalArgumentException) */ -> crate::org::apache::commons::lang3::time::gmt_time_zone::GmtTimeZone {
		let mut self_ = GmtTimeZone {
			base: java::util::TimeZone::new(),
			offset: 0,
			zone_id: null,
		};

		if hours >= crate::org::apache::commons::lang3::time::gmt_time_zone::GmtTimeZone::HOURS_PER_DAY {
			return Err(IllegalArgumentException::new(hours + " hours out of range"));
		}
		if minutes >= crate::org::apache::commons::lang3::time::gmt_time_zone::GmtTimeZone::MINUTES_PER_HOUR {
			return Err(IllegalArgumentException::new(minutes + " minutes out of range"));
		}
		/* final */ let milliseconds: i32 = (minutes + hours * crate::org::apache::commons::lang3::time::gmt_time_zone::GmtTimeZone::MINUTES_PER_HOUR) * crate::org::apache::commons::lang3::time::gmt_time_zone::GmtTimeZone::MILLISECONDS_PER_MINUTE;
		self_.offset = if negate { -milliseconds } else { milliseconds };
		// @formatter:off
		self_.zone_id = crate::org::apache::commons::lang3::time::gmt_time_zone::GmtTimeZone::two_digits(&crate::org::apache::commons::lang3::time::gmt_time_zone::GmtTimeZone::two_digits(&StringBuilder::new(9).append(crate::org::apache::commons::lang3::time::time_zones::TimeZones::GMT_ID).append(if negate { '-' } else { '+' }), hours).append(':'), minutes).toString();
	// @formatter:on
		self_
	}

	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if self == obj {
			return true;
		}
		if !(java::lang::instance_of::<GmtTimeZone>(obj)) {
			return false;
		}
		/* final */ let other: GmtTimeZone = obj as GmtTimeZone;
		return self.offset == other.offset && Objects::equals(self.zone_id, other.zoneId);
	}

	pub fn get_i_d(&self) -> java::lang::String {
		return self.zone_id;
	}

	pub fn get_offset(&self, era: i32, year: i32, month: i32, day: i32, day_of_week: i32, milliseconds: i32) -> i32 {
		return self.offset;
	}

	pub fn get_raw_offset(&self) -> i32 {
		return self.offset;
	}

	pub fn hash_code(&self) -> i32 {
		return Objects::hash(self.offset, self.zone_id);
	}

	pub fn in_daylight_time(&self, date: &java::util::Date) -> bool {
		return false;
	}

	pub fn set_raw_offset(&self, offset_millis: i32) /* thrown(java.lang.UnsupportedOperationException) */ {
		return Err(UnsupportedOperationException::new());
	}

	pub fn to_string(&self) -> java::lang::String {
		return "[GmtTimeZone id=\"" + self.zone_id + "\",offset=" + self.offset + ']';
	}

	pub fn use_daylight_time(&self) -> bool {
		return false;
	}
}

impl java::io::Serializable for GmtTimeZone {}

impl java::lang::Cloneable for GmtTimeZone {}