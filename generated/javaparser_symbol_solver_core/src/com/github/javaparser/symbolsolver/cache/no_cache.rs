use javaparser_core::com::github::javaparser::resolution::cache::cache::Cache;
use javaparser_core::com::github::javaparser::resolution::cache::cache_stats::CacheStats;
use java::util::Optional;

/// A cache implementation that does not store any information.
/// @param <K> The key type.
/// @param <V> The value type.
pub struct NoCache<K, V>;

impl<K, V> NoCache {
	/// Create a new instance.
	/// @param <expectedK> The expected type for the key.
	/// @param <expectedV> The expected type for the value.
	/// @return A newly created instance of {@link NoCache}.
	pub fn create<expectedK, expectedV>() -> crate::com::github::javaparser::symbolsolver::cache::no_cache::NoCache {
		return NoCache::new();
	}

	pub fn put(&self, key: K, value: V) {// Nothing to do here.
	}

	pub fn get(&self, key: K) -> java::util::Optional {
		return Optional::empty();
	}

	pub fn remove(&self, key: K) {// Nothing to do here.
	}

	pub fn remove_all(&self) {// Nothing to do here.
	}

	pub fn contains(&self, key: K) -> bool {
		return false;
	}

	pub fn size(&self) -> i64 {
		return 0;
	}

	pub fn is_empty(&self) -> bool {
		return true;
	}

	pub fn stats(&self) -> javaparser_core::com::github::javaparser::resolution::cache::cache_stats::CacheStats {
		return DefaultCacheStats::new();
	}
}

impl<K, V> crate::com::github::javaparser::resolution::cache::cache::Cache for NoCache<K, V> {}