use java::util::stream::IntStream;

/// Factory for {@link IntStream}.
/// <p>
/// <small> Only a factory for now but could hold other functionality.</small>
/// </p>
/// @since 3.13.0
pub struct IntStreams;

impl IntStreams {
	/// Null-safe version of {@link IntStream#of(int[])}.
	/// @param values the elements of the new stream, may be {@code null}.
	/// @return the new stream on {@code values} or {@link IntStream#empty()}.
	/// @since 3.18.0
	pub fn of(values: &[i32]) -> /* Java */ java::util::stream::IntStream /**/ {
		return if values == null { IntStream::empty() } else { IntStream::of(values) };
	}

	/// Shorthand for {@code IntStream.range(0, i)}.
	/// @param endExclusive the exclusive upper bound.
	/// @return a sequential {@link IntStream} for the range of {@code int} elements.
	pub fn range(end_exclusive: i32) -> /* Java */ java::util::stream::IntStream /**/ {
		return IntStream::range(0, end_exclusive);
	}

	/// Shorthand for {@code IntStream.rangeClosed(0, i)}.
	/// @param endInclusive the inclusive upper bound.
	/// @return a sequential {@link IntStream} for the range of {@code int} elements.
	pub fn range_closed(end_inclusive: i32) -> /* Java */ java::util::stream::IntStream /**/ {
		return IntStream::rangeClosed(0, end_inclusive);
	}

	pub fn new() -> org::apache::commons::lang3::stream::int_streams::IntStreams {// empty
	}
}