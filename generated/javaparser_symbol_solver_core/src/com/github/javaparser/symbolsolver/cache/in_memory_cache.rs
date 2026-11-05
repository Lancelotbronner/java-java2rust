use javaparser_core::com::github::javaparser::resolution::cache::cache::Cache;
use javaparser_core::com::github::javaparser::resolution::cache::cache_stats::CacheStats;
use java::util::Collections;
use java::util::Map;
use java::util::Optional;
use java::util::WeakHashMap;

/// A cache implementation that stores the information in memory.
/// <br>
/// The current implementation stores the values in memory in a {@link WeakHashMap}.
/// @param <K> The type of the key.
/// @param <V> The type of the value.
pub struct InMemoryCache<K, V> {
	mapped_values: java::util::Map,
}

impl<K, V> InMemoryCache {
	/// Create a new instance for a cache in memory.
	/// @param <expectedK> The expected type for the key.
	/// @param <expectedV> The expected type for the value.
	/// @return A newly created instance of {@link InMemoryCache}.
	pub fn create<expectedK, expectedV>() -> crate::com::github::javaparser::symbolsolver::cache::in_memory_cache::InMemoryCache {
		return InMemoryCache::new();
	}

	fn new() -> crate::com::github::javaparser::symbolsolver::cache::in_memory_cache::InMemoryCache {
		let mut self_ = InMemoryCache {
			mapped_values: null,
		};

		self_.mapped_values = Collections::synchronizedMap(WeakHashMap::new());
		self_
	}

	pub fn put(&self, key: K, value: V) {
		self.mapped_values.put(key, value);
	}

	pub fn get(&self, key: K) -> java::util::Optional {
		return Optional::ofNullable(&self.mapped_values.get(key));
	}

	pub fn remove(&self, key: K) {
		self.mapped_values.remove(key);
	}

	pub fn remove_all(&self) {
		self.mapped_values.clear();
	}

	pub fn contains(&self, key: K) -> bool {
		return self.mapped_values.containsKey(key);
	}

	pub fn size(&self) -> i64 {
		return self.mapped_values.size();
	}

	pub fn is_empty(&self) -> bool {
		return self.mapped_values.isEmpty();
	}

	pub fn stats(&self) -> javaparser_core::com::github::javaparser::resolution::cache::cache_stats::CacheStats {
		return DefaultCacheStats::new();
	}
}

impl<K, V> crate::com::github::javaparser::resolution::cache::cache::Cache for InMemoryCache<K, V> {}