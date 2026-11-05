// use com::google::common::math::LongMath::saturatedAdd;  // no such package in this run
// use com::google::common::math::LongMath::saturatedSubtract;  // no such package in this run
use javaparser_core::com::github::javaparser::resolution::cache::cache::Cache;
use javaparser_core::com::github::javaparser::resolution::cache::cache_stats::CacheStats;
use java::util::Arrays;

/// Statistics about the performance of a {@link Cache}. Instances of this class are immutable.
/// <p>Cache statistics are incremented according to the following rules:
/// <ul>
/// <li>When a cache lookup encounters an existing cache entry {@code hitCount} is incremented.
/// <li>When a cache lookup first encounters a missing cache entry, a new entry is loaded.
/// <ul>
/// <li>After successfully loading an entry {@code missCount} and {@code loadSuccessCount}
/// are incremented, and the total loading time, in nanoseconds, is added to {@code
/// totalLoadTime}.
/// <li>When an exception is thrown while loading an entry, {@code missCount} and {@code
/// loadExceptionCount} are incremented, and the total loading time, in nanoseconds, is
/// added to {@code totalLoadTime}.
/// <li>Cache lookups that encounter a missing cache entry that is still loading will wait
/// for loading to complete (whether successful or not) and then increment {@code
/// missCount}.
/// </ul>
/// <li>When an entry is evicted from the cache, {@code evictionCount} is incremented.
/// <li>No stats are modified when a cache entry is invalidated or manually removed.
/// <li>No stats are modified by operations invoked on the {@linkplain Cache#asMap asMap} view of
/// the cache.
/// </ul>
pub struct DefaultCacheStats {
	hit_count: i64,
	miss_count: i64,
	load_success_count: i64,
	load_exception_count: i64,
	total_load_time: i64,
	eviction_count: i64,
}

impl DefaultCacheStats {
	pub fn new() -> crate::com::github::javaparser::symbolsolver::cache::default_cache_stats::DefaultCacheStats {
		let mut self_ = DefaultCacheStats {
			hit_count: 0,
			miss_count: 0,
			load_success_count: 0,
			load_exception_count: 0,
			total_load_time: 0,
			eviction_count: 0,
		};

		self_.hitCount = 0;
		self_.missCount = 0;
		self_.loadSuccessCount = 0;
		self_.loadExceptionCount = 0;
		self_.totalLoadTime = 0;
		self_.evictionCount = 0;
		self_
	}

	pub fn new(hit_count: i64, miss_count: i64, load_success_count: i64, load_exception_count: i64, total_load_time: i64, eviction_count: i64) -> crate::com::github::javaparser::symbolsolver::cache::default_cache_stats::DefaultCacheStats {
		let mut self_ = DefaultCacheStats {
			hit_count: 0,
			miss_count: 0,
			load_success_count: 0,
			load_exception_count: 0,
			total_load_time: 0,
			eviction_count: 0,
		};

		self_.hitCount = hit_count;
		self_.missCount = miss_count;
		self_.loadSuccessCount = load_success_count;
		self_.loadExceptionCount = load_exception_count;
		self_.totalLoadTime = total_load_time;
		self_.evictionCount = eviction_count;
		self_
	}

	/// Returns the number of times {@link Cache} lookup methods have returned either a cached or
	/// uncached value. This is defined as {@code hitCount + missCount}.
	/// <p><b>Note:</b> the values of the metrics are undefined in case of overflow (though it is
	/// guaranteed not to throw an exception). If you require specific handling, we recommend
	/// implementing your own stats collector.
	pub fn request_count(&self) -> i64 {
		return self.saturated_add(self.hit_count, self.miss_count);
	}

	/// Returns the number of times {@link Cache} lookup methods have returned a cached value.
	pub fn hit_count(&self) -> i64 {
		return self.hit_count;
	}

	/// Returns the ratio of cache requests which were hits. This is defined as {@code hitCount /
	/// requestCount}, or {@code 1.0} when {@code requestCount == 0}. Note that {@code hitRate +
	/// missRate =~ 1.0}.
	pub fn hit_rate(&self) -> f64 {
		let request_count: i64 = self.request_count();
		return if (request_count == 0) { 1.0 } else { self.hit_count as f64 / request_count };
	}

	/// Returns the number of times {@link Cache} lookup methods have returned an uncached (newly
	/// loaded) value, or null. Multiple concurrent calls to {@link Cache} lookup methods on an absent
	/// value can result in multiple misses, all returning the results of a single cache load
	/// operation.
	pub fn miss_count(&self) -> i64 {
		return self.miss_count;
	}

	/// Returns the ratio of cache requests which were misses. This is defined as {@code missCount /
	/// requestCount}, or {@code 0.0} when {@code requestCount == 0}. Note that {@code hitRate +
	/// missRate =~ 1.0}. Cache misses include all requests which weren't cache hits, including
	/// requests which resulted in either successful or failed loading attempts, and requests which
	/// waited for other threads to finish loading. It is thus the case that {@code missCount &gt;=
	/// loadSuccessCount + loadExceptionCount}. Multiple concurrent misses for the same key will result
	/// in a single load operation.
	pub fn miss_rate(&self) -> f64 {
		let request_count: i64 = self.request_count();
		return if (request_count == 0) { 0.0 } else { self.miss_count as f64 / request_count };
	}

	/// Returns the total number of times that {@link Cache} lookup methods attempted to load new
	/// values. This includes both successful load operations and those that threw exceptions. This is
	/// defined as {@code loadSuccessCount + loadExceptionCount}.
	/// <p><b>Note:</b> the values of the metrics are undefined in case of overflow (though it is
	/// guaranteed not to throw an exception). If you require specific handling, we recommend
	/// implementing your own stats collector.
	pub fn load_count(&self) -> i64 {
		return self.saturated_add(self.load_success_count, self.load_exception_count);
	}

	/// Returns the number of times {@link Cache} lookup methods have successfully loaded a new value.
	/// This is usually incremented in conjunction with {@link #missCount}, though {@code missCount} is
	/// also incremented when an exception is encountered during cache loading (see {@link
	/// #loadExceptionCount}). Multiple concurrent misses for the same key will result in a single load
	/// operation. This may be incremented not in conjunction with {@code missCount} if the load occurs
	/// as a result of a refresh or if the cache loader returned more items than was requested. {@code
	/// missCount} may also be incremented not in conjunction with this (nor {@link
	/// #loadExceptionCount}) on calls to {@code getIfPresent}.
	pub fn load_success_count(&self) -> i64 {
		return self.load_success_count;
	}

	/// Returns the number of times {@link Cache} lookup methods threw an exception while loading a new
	/// value. This is usually incremented in conjunction with {@code missCount}, though {@code
	/// missCount} is also incremented when cache loading completes successfully (see {@link
	/// #loadSuccessCount}). Multiple concurrent misses for the same key will result in a single load
	/// operation. This may be incremented not in conjunction with {@code missCount} if the load occurs
	/// as a result of a refresh or if the cache loader returned more items than was requested. {@code
	/// missCount} may also be incremented not in conjunction with this (nor {@link #loadSuccessCount})
	/// on calls to {@code getIfPresent}.
	pub fn load_exception_count(&self) -> i64 {
		return self.load_exception_count;
	}

	/// Returns the ratio of cache loading attempts which threw exceptions. This is defined as {@code
	/// loadExceptionCount / (loadSuccessCount + loadExceptionCount)}, or {@code 0.0} when {@code
	/// loadSuccessCount + loadExceptionCount == 0}.
	/// <p><b>Note:</b> the values of the metrics are undefined in case of overflow (though it is
	/// guaranteed not to throw an exception). If you require specific handling, we recommend
	/// implementing your own stats collector.
	pub fn load_exception_rate(&self) -> f64 {
		let total_load_count: i64 = self.saturated_add(self.load_success_count, self.load_exception_count);
		return if (total_load_count == 0) { 0.0 } else { self.load_exception_count as f64 / total_load_count };
	}

	/// Returns the total number of nanoseconds the cache has spent loading new values. This can be
	/// used to calculate the miss penalty. This value is increased every time {@code loadSuccessCount}
	/// or {@code loadExceptionCount} is incremented.
	pub fn total_load_time(&self) -> i64 {
		return self.total_load_time;
	}

	/// Returns the average time spent loading new values. This is defined as {@code totalLoadTime /
	/// (loadSuccessCount + loadExceptionCount)}.
	/// <p><b>Note:</b> the values of the metrics are undefined in case of overflow (though it is
	/// guaranteed not to throw an exception). If you require specific handling, we recommend
	/// implementing your own stats collector.
	pub fn average_load_penalty(&self) -> f64 {
		let total_load_count: i64 = self.saturated_add(self.load_success_count, self.load_exception_count);
		return if (total_load_count == 0) { 0.0 } else { self.total_load_time as f64 / total_load_count };
	}

	/// Returns the number of times an entry has been evicted. This count does not include manual
	/// {@linkplain Cache#invalidate invalidations}.
	pub fn eviction_count(&self) -> i64 {
		return self.eviction_count;
	}

	/// Returns a new {@code ICacheStats} representing the difference between this {@code ICacheStats}
	/// and {@code other}. Negative values, which aren't supported by {@code ICacheStats} will be
	/// rounded up to zero.
	pub fn minus(&self, other: &javaparser_core::com::github::javaparser::resolution::cache::cache_stats::CacheStats) -> javaparser_core::com::github::javaparser::resolution::cache::cache_stats::CacheStats {
		return DefaultCacheStats::new(&Math::max(0, &self.saturated_subtract(self.hit_count, &other.hit_count())), &Math::max(0, &self.saturated_subtract(self.miss_count, &other.miss_count())), &Math::max(0, &self.saturated_subtract(self.load_success_count, &other.load_success_count())), &Math::max(0, &self.saturated_subtract(self.load_exception_count, &other.load_exception_count())), &Math::max(0, &self.saturated_subtract(self.total_load_time, &other.total_load_time())), &Math::max(0, &self.saturated_subtract(self.eviction_count, &other.eviction_count())));
	}

	/// Returns a new {@code ICacheStats} representing the sum of this {@code ICacheStats} and {@code
	/// other}.
	/// <p><b>Note:</b> the values of the metrics are undefined in case of overflow (though it is
	/// guaranteed not to throw an exception). If you require specific handling, we recommend
	/// implementing your own stats collector.
	/// @since 11.0
	pub fn plus(&self, other: &javaparser_core::com::github::javaparser::resolution::cache::cache_stats::CacheStats) -> javaparser_core::com::github::javaparser::resolution::cache::cache_stats::CacheStats {
		return DefaultCacheStats::new(&self.saturated_add(self.hit_count, &other.hit_count()), &self.saturated_add(self.miss_count, &other.miss_count()), &self.saturated_add(self.load_success_count, &other.load_success_count()), &self.saturated_add(self.load_exception_count, &other.load_exception_count()), &self.saturated_add(self.total_load_time, &other.total_load_time()), &self.saturated_add(self.eviction_count, &other.eviction_count()));
	}

	pub fn hash_code(&self) -> i32 {
		return Arrays::hashCode(&[self.hit_count, self.miss_count, self.load_success_count, self.load_exception_count, self.total_load_time, self.eviction_count]);
	}

	pub fn equals(&self, object: &java::lang::Object) -> bool {
		if java::lang::instance_of::<CacheStats>(object) {
			let other: CacheStats = object as CacheStats;
			return self.hit_count == other.hit_count() && self.miss_count == other.miss_count() && self.load_success_count == other.load_success_count() && self.load_exception_count == other.load_exception_count() && self.total_load_time == other.total_load_time() && self.eviction_count == other.eviction_count();
		}
		return false;
	}

	pub fn to_string(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new(&self.getClass().getSimpleName()).append(": ");
		return sb.append("hitCount").append(self.hit_count).append(",").append("missCount").append(self.miss_count).append(",").append("loadSuccessCount").append(self.load_success_count).append(",").append("loadExceptionCount").append(self.load_exception_count).append(",").append("totalLoadTime").append(self.total_load_time).append(",").append("evictionCount").append(self.eviction_count).append(",").toString();
	}
}

impl crate::com::github::javaparser::resolution::cache::cache_stats::CacheStats for DefaultCacheStats {}