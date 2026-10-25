use java::util::Optional;

/// A contract that defines a semi-persistent mapping of keys and values.
/// <br>
/// Cache entries are manually added using put({@link K}, {@link V}),
/// and are stored in the cache until either evicted or manually removed.
/// After storing a value, it can be accessed using get({@link K}).
/// @param <K> The type of the key.
/// @param <V> The type of the value.
pub trait Cache<K, V> {
	/// Associates value with key in this cache.
	/// <br>
	/// If the cache previously contained a value associated with key,
	/// the old value is replaced by value.
	/// @param key   The key to be used as index.
	/// @param value The value to be stored.
	fn put(&self, key: K, value: V);

	/// Returns the value associated with {@code key} in this cache,
	/// or empty if there is no cached value for {@code key}.
	/// @param key The key to look for.
	/// @return The value stored in cache if present.
	fn get(&self, key: K) -> /* Java */ java::util::Optional /**/;

	/// Discards any cached value for this key.
	/// @param key The key to be discarded.
	fn remove(&self, key: K);

	/// Discards all entries in the cache.
	fn remove_all(&self);

	/// Returns {@code True} if the cache contains a entry with the key,
	/// or {@code False} if there is none.
	/// @param key The key to be verified.
	/// @return {@code True} if the key is present.
	fn contains(&self, key: K) -> bool;

	/// Returns the number of entries in this cache.
	/// @return The cache size.
	fn size(&self) -> i64;

	/// Returns {@code True} if the cache is empty, or {@code False}
	/// if there's at least a entry stored in cache.
	/// @return {@code True} if is empty.
	fn is_empty(&self) -> bool;

	/// Returns a current snapshot of this cache's cumulative statistics, or a set of default values if
	/// the cache is not recording statistics. All statistics begin at zero and never decrease over the
	/// lifetime of the cache.
	fn stats(&self) -> com::github::javaparser::resolution::cache::cache_stats::CacheStats;
}