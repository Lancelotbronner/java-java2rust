use java::util::Map;
use java::util::Objects;
use crate::org::apache::commons::lang3::system_properties::SystemProperties;

/// Lookup a String key to a String value.
/// <p>
/// This class represents the simplest form of a string to string map.
/// It has a benefit over a map in that it can create the result on
/// demand based on the key.
/// </p>
/// <p>
/// This class comes complete with various factory methods.
/// If these do not suffice, you can subclass and implement your own matcher.
/// </p>
/// <p>
/// For example, it would be possible to implement a lookup that used the
/// key as a primary key, and looked up the value on demand from the database.
/// </p>
/// @param <V> Unused.
/// @since 2.2
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/lookup/StringLookupFactory.html">
/// StringLookupFactory</a>.
pub struct StrLookup<V>;

impl<V> StrLookup {
	/// Returns a lookup which looks up values using a map.
	/// <p>
	/// If the map is null, then null will be returned from every lookup.
	/// The map result object is converted to a string using toString().
	/// </p>
	/// @param <V> the type of the values supported by the lookup.
	/// @param map  the map of keys to values, may be null.
	/// @return a lookup using the map, not null.
	pub fn map_lookup<V>(map: &java::util::Map) -> crate::org::apache::commons::lang3::text::str_lookup::StrLookup {
		return MapStrLookup::new(map);
	}

	/// Returns a lookup which always returns null.
	/// @return a lookup that always returns null, not null.
	pub fn none_lookup() -> crate::org::apache::commons::lang3::text::str_lookup::StrLookup {
		return crate::org::apache::commons::lang3::text::str_lookup::NONE_LOOKUP;
	}

	/// Returns a new lookup which uses a copy of the current
	/// {@link System#getProperties() System properties}.
	/// <p>
	/// If a security manager blocked access to system properties, then null will
	/// be returned from every lookup.
	/// </p>
	/// <p>
	/// If a null key is used, this lookup will throw a NullPointerException.
	/// </p>
	/// @return a lookup using system properties, not null.
	pub fn system_properties_lookup() -> crate::org::apache::commons::lang3::text::str_lookup::StrLookup {
		return crate::org::apache::commons::lang3::text::str_lookup::SYSTEM_PROPERTIES_LOOKUP;
	}

	fn new() -> crate::org::apache::commons::lang3::text::str_lookup::StrLookup {
		let mut self_ = StrLookup;
		self_
	}

	/// Looks up a String key to a String value.
	/// <p>
	/// The internal implementation may use any mechanism to return the value.
	/// The simplest implementation is to use a Map. However, virtually any
	/// implementation is possible.
	/// </p>
	/// <p>
	/// For example, it would be possible to implement a lookup that used the
	/// key as a primary key, and looked up the value on demand from the database
	/// Or, a numeric based implementation could be created that treats the key
	/// as an integer, increments the value and return the result as a string -
	/// converting 1 to 2, 15 to 16 etc.
	/// </p>
	/// <p>
	/// The {@link #lookup(String)} method always returns a String, regardless of
	/// the underlying data, by converting it as necessary. For example:
	/// </p>
	/// <pre>{@code
	/// Map<String, Object> map = new HashMap<String, Object>();
	/// map.put("number", Integer.valueOf(2));
	/// assertEquals("2", StrLookup.mapLookup(map).lookup("number"));
	/// }</pre>
	/// @param key  the key to be looked up, may be null.
	/// @return the matching value, null if no match.
	pub fn lookup(&self, key: &java::lang::String) -> java::lang::String {}
}

static NONE_LOOKUP: crate::org::apache::commons::lang3::text::str_lookup::StrLookup = MapStrLookup::new(null);

static SYSTEM_PROPERTIES_LOOKUP: crate::org::apache::commons::lang3::text::str_lookup::StrLookup = SystemPropertiesStrLookup::new();

/// Lookup implementation that uses a Map.
/// @param <V> the type of mapped values.
struct MapStrLookup<V> {
	base: crate::org::apache::commons::lang3::text::str_lookup::StrLookup,
	map: java::util::Map,
}

impl<V> MapStrLookup {
	fn new(map: &java::util::Map) -> crate::org::apache::commons::lang3::text::str_lookup::MapStrLookup {
		let mut self_ = MapStrLookup {
			base: crate::org::apache::commons::lang3::text::str_lookup::StrLookup::new(),
			map: null,
		};

		self_.map = map;
		self_
	}

	/// Looks up a String key to a String value using the map.
	/// <p>
	/// If the map is null, then null is returned.
	/// The map result object is converted to a string using toString().
	/// </p>
	/// @param key  the key to be looked up, may be null.
	/// @return the matching value, null if no match.
	pub fn lookup(&self, key: &java::lang::String) -> java::lang::String {
		if self.map == null {
			unimplemented!();
		}
		return Objects::toString(&self.map.get(key), null);
	}
}

/// Lookup implementation based on system properties.
struct SystemPropertiesStrLookup {
	base: crate::org::apache::commons::lang3::text::str_lookup::StrLookup,
}

impl SystemPropertiesStrLookup {
	/// {@inheritDoc} This implementation directly accesses system properties.
	pub fn lookup(&self, key: &java::lang::String) -> java::lang::String {
		return SystemProperties::get_property(key);
	}
}