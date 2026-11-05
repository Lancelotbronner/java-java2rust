use javaparser_core::com::github::javaparser::resolution::cache::cache::Cache;
use javaparser_core::com::github::javaparser::resolution::cache::cache_stats::CacheStats;
use java::util::Objects;
use java::util::Optional;

/// This class is used to wrap a Guava {@link com.google.common.cache.Cache}.
/// @param <K> The type of the key.
/// @param <V> The type of the value.
pub struct GuavaCache<K, V> {
	guava_cache: /* Unsolved symbol : com.google.common.cache.Cache */ com.google.common.cache.Cache<K, V>,
}

impl<K, V> GuavaCache {
	pub fn put(&self, key: K, value: V) {
		self.guava_cache.put(key, value);
	}

	pub fn get(&self, key: K) -> java::util::Optional {
		return Optional::of_nullable(&self.guava_cache.get_if_present(key));
	}

	pub fn remove(&self, key: K) {
		self.guava_cache.invalidate(key);
	}

	pub fn remove_all(&self) {
		self.guava_cache.invalidate_all();
	}

	pub fn contains(&self, key: K) -> bool {
		return self.get(key).isPresent();
	}

	pub fn size(&self) -> i64 {
		return self.guava_cache.size();
	}

	pub fn is_empty(&self) -> bool {
		return self.size() == 0;
	}

	pub fn stats(&self) -> javaparser_core::com::github::javaparser::resolution::cache::cache_stats::CacheStats {
		let stats: com.google.common.cache.CacheStats = self.guava_cache.stats();
		return DefaultCacheStats::new(&stats.hit_count(), &stats.miss_count(), &stats.load_success_count(), &stats.load_exception_count(), &stats.total_load_time(), &stats.eviction_count());
	}
}

impl<K, V> crate::com::github::javaparser::resolution::cache::cache::Cache for GuavaCache<K, V> {}