use java::util::Collection;
use java::util::concurrent::ExecutionException;
use java::util::concurrent::Future;
use java::util::concurrent::TimeUnit;
use java::util::concurrent::TimeoutException;
use java::util::stream::Collectors;
use java::util::stream::Stream;
use crate::org::apache::commons::lang3::exception::UncheckedInterruptedException;

/// An {@link Future} that throws unchecked instead checked exceptions.
/// @param <V> The result type returned by this Future's {@link #get()} and {@link #get(long, TimeUnit)} methods.
/// @see Future
/// @see Exception
/// @since 3.13.0
pub trait UncheckedFuture: Future<V> {
	/// Maps the given instances as unchecked.
	/// @param <T> The result type returned by the Futures' {@link #get()} and {@link #get(long, TimeUnit)} methods.
	/// @param futures The Futures to uncheck.
	/// @return a new stream.
	fn map<T>(futures: &/* Java */ java::util::Collection /**/) -> /* Java */ java::util::stream::Stream /**/ {
		return futures.stream().map(UncheckedFuture::on);
	}

	/// Maps the given instances as unchecked.
	/// @param <T> The result type returned by the Futures' {@link #get()} and {@link #get(long, TimeUnit)} methods.
	/// @param futures The Futures to uncheck.
	/// @return a new collection.
	fn on<T>(futures: &/* Java */ java::util::Collection /**/) -> /* Java */ java::util::Collection /**/ {
		return org::apache::commons::lang3::concurrent::unchecked_future::UncheckedFuture::map(futures).collect(&Collectors::toList());
	}

	/// Creates a new instance on the given Future.
	/// @param <T> The result type returned by this Future's {@link #get()} and {@link #get(long, TimeUnit)} methods.
	/// @param future The Future to uncheck.
	/// @return a new instance.
	fn on<T>(future: &/* Java */ java::util::concurrent::Future /**/) -> org::apache::commons::lang3::concurrent::unchecked_future::UncheckedFuture {
		return UncheckedFutureImpl::new(future);
	}

	/// Gets per {@link Future#get()} but rethrows checked exceptions as unchecked.
	/// <p>
	/// The default mapping from checked to unchecked is:
	/// </p>
	/// <ul>
	/// <li>{@link InterruptedException} \u2192 {@link UncheckedInterruptedException}</li>
	/// <li>{@link ExecutionException} \u2192 {@link UncheckedExecutionException}</li>
	/// </ul>
	fn get(&self) -> V;

	/// Gets per {@link Future#get(long, TimeUnit)} but rethrows checked exceptions as unchecked.
	/// <p>
	/// The default mapping from checked to unchecked is:
	/// </p>
	/// <ul>
	/// <li>{@link InterruptedException} \u2192 {@link UncheckedInterruptedException}</li>
	/// <li>{@link ExecutionException} \u2192 {@link UncheckedExecutionException}</li>
	/// <li>{@link TimeoutException} \u2192 {@link UncheckedTimeoutException}</li>
	/// </ul>
	fn get(&self, timeout: i64, unit: &/* Java */ java::util::concurrent::TimeUnit /**/) -> V;
}