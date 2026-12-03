use java::time::ZoneId;
use java::util::TimeZone;
use crate::org::apache::commons::lang3::java_version::JavaVersion;
use crate::org::apache::commons::lang3::object_utils::ObjectUtils;
use crate::org::apache::commons::lang3::system_properties::SystemProperties;
use crate::org::apache::commons::lang3::system_utils::SystemUtils;

/// Helps dealing with {@link java.util.TimeZone}s.
/// @since 3.7
pub struct TimeZones;

impl TimeZones {
	pub const GMT_ID: java::lang::String = "GMT";

	/// Delegates to {@link TimeZone#getTimeZone(String)}, on Java 25 and up, maps an ID if it's a key in {@link ZoneId#SHORT_IDS}.
	/// <p>
	/// On Java 25, calling {@link TimeZone#getTimeZone(String)} with an ID in {@link ZoneId#SHORT_IDS} writes a message to {@link System#err} in the form:
	/// </p>
	/// <pre>
	/// WARNING: Use of the three-letter time zone ID "the-short-id" is deprecated and it will be removed in a future release
	/// </pre>
	/// <p>
	/// You can disable mapping from {@link ZoneId#SHORT_IDS} by setting the system property {@code "TimeZones.mapShortIDs=false"}.
	/// </p>
	/// @param id Same as {@link TimeZone#getTimeZone(String)}.
	/// @return Same as {@link TimeZone#getTimeZone(String)}.
	/// @since 3.20.0
	pub fn get_time_zone(id: &java::lang::String) -> java::util::TimeZone {
		return TimeZone::getTimeZone(if crate::org::apache::commons::lang3::time::time_zones::JAVA_25 && crate::org::apache::commons::lang3::time::time_zones::TimeZones::map_short_i_ds() { ZoneId::SHORT_IDS.getOrDefault(id, id) } else { id });
	}

	fn map_short_i_ds() -> bool {
		return SystemProperties::get_boolean(java::lang::class_of::<TimeZones>(), "mapShortIDs", || true);
	}

	/// Returns the given TimeZone if non-{@code null}, otherwise {@link TimeZone#getDefault()}.
	/// @param timeZone a locale or {@code null}.
	/// @return the given locale if non-{@code null}, otherwise {@link TimeZone#getDefault()}.
	/// @since 3.13.0
	pub fn to_time_zone(time_zone: &java::util::TimeZone) -> java::util::TimeZone {
		return ObjectUtils::get_if_null(time_zone, TimeZone::getDefault);
	}

	fn new() -> crate::org::apache::commons::lang3::time::time_zones::TimeZones {
		let mut self_ = TimeZones;
		self_
	}
}

pub static GMT: java::util::TimeZone = TimeZones::get_time_zone(crate::org::apache::commons::lang3::time::time_zones::TimeZones::GMT_ID);

static JAVA_25: bool = SystemUtils::is_java_version_at_least(crate::org::apache::commons::lang3::java_version::JavaVersion::Java25);