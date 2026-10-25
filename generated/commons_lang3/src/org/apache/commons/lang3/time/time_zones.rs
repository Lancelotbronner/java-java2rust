use java::time::ZoneId;
use java::util::TimeZone;
use crate::org::apache::commons::lang3::JavaVersion;
use crate::org::apache::commons::lang3::ObjectUtils;
use crate::org::apache::commons::lang3::SystemProperties;
use crate::org::apache::commons::lang3::SystemUtils;

/// Helps dealing with {@link java.util.TimeZone}s.
/// @since 3.7
pub struct TimeZones;

impl TimeZones {
	pub static GMT_ID: String = "GMT";

	pub static GMT: /* Java */ java::util::TimeZone /**/ = TimeZones::get_time_zone(GMT_ID);

	static JAVA_25: bool = SystemUtils::is_java_version_at_least(JavaVersion::JAVA_25);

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
	pub fn get_time_zone(id: String) -> /* Java */ java::util::TimeZone /**/ {
		return TimeZone::getTimeZone(if self.JAVA_25 && org::apache::commons::lang3::time::time_zones::TimeZones::map_short_i_ds() { ZoneId::SHORT_IDS.getOrDefault(id, id) } else { id });
	}

	fn map_short_i_ds() -> bool {
		return SystemProperties::get_boolean(TimeZones.class, "mapShortIDs", || true);
	}

	/// Returns the given TimeZone if non-{@code null}, otherwise {@link TimeZone#getDefault()}.
	/// @param timeZone a locale or {@code null}.
	/// @return the given locale if non-{@code null}, otherwise {@link TimeZone#getDefault()}.
	/// @since 3.13.0
	pub fn to_time_zone(time_zone: &/* Java */ java::util::TimeZone /**/) -> /* Java */ java::util::TimeZone /**/ {
		return ObjectUtils::get_if_null(time_zone, TimeZone::getDefault);
	}

	fn new() -> org::apache::commons::lang3::time::time_zones::TimeZones {}
}