use java::time::Duration;
use java::time::Instant;
use java::time::temporal::ChronoUnit;
use java::time::temporal::Temporal;
use java::time::temporal::TemporalUnit;
use java::util::Objects;
use java::util::concurrent::TimeUnit;
use crate::org::apache::commons::lang3::long_range::LongRange;
use crate::org::apache::commons::lang3::object_utils::ObjectUtils;
use crate::org::apache::commons::lang3::string_utils::StringUtils;
use crate::org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer;
use crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer;
use crate::org::apache::commons::lang3::function::failable_runnable::FailableRunnable;
use crate::org::apache::commons::lang3::math::number_utils::NumberUtils;

/// Utilities for {@link Duration}.
/// @since 3.12.0
pub struct DurationUtils;

impl DurationUtils {
	/// Accepts the function with the duration as a long milliseconds and int nanoseconds.
	/// @param <T> The function exception.
	/// @param consumer Accepting function.
	/// @param duration The duration to pick apart.
	/// @throws T See the function signature.
	/// @see StopWatch
	pub fn accept<T: java::lang::Throwable>(consumer: &crate::org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer, duration: &java::time::Duration) /* thrown(E | T) */ {
		if consumer != null && duration != null {
			consumer.accept(&duration.toMillis(), &crate::org::apache::commons::lang3::time::duration_utils::DurationUtils::get_nanos_of_milli(duration))?;
		}
	}

	/// Gets a Duration of unit stored in the system property at the given key.
	/// @param key  The property name.
	/// @param unit The unit that the duration is measured in, not null.
	/// @param def  The default value in the given unit.
	/// @return a Duration of seconds.
	/// @since 3.19.0
	pub fn get(key: &java::lang::String, unit: &java::time::temporal::TemporalUnit, def: i64) -> java::time::Duration {
		return Duration::of(&crate::org::apache::commons::lang3::time::duration_utils::DurationUtils::get_long(key, def), unit);
	}

	fn get_long(key: &java::lang::String, def: i64) -> i64 {
		return if StringUtils::is_empty(key) { def } else { Long::getLong(key, def) };
	}

	/// Gets a Duration of milliseconds stored in the system property at the given key.
	/// @param key The property name.
	/// @param def The default value in milliseconds.
	/// @return a Duration of milliseconds.
	/// @since 3.19.0
	pub fn get_millis(key: &java::lang::String, def: i64) -> java::time::Duration {
		return Duration::ofMillis(&crate::org::apache::commons::lang3::time::duration_utils::DurationUtils::get_long(key, def));
	}

	/// Gets the nanosecond part of a Duration converted to milliseconds.
	/// <p>
	/// Handy when calling an API that takes a long of milliseconds and an int of nanoseconds. For example,
	/// {@link Object#wait(long, int)} and {@link Thread#sleep(long, int)}.
	/// </p>
	/// <p>
	/// Note that is this different from {@link Duration#getNano()} because a duration are seconds and nanoseconds.
	/// </p>
	/// @param duration The duration to query.
	/// @return nanoseconds between 0 and 999,999.
	/// @deprecated Use {@link #getNanosOfMilli(Duration)}.
	pub fn get_nanos_of_miili(duration: &java::time::Duration) -> i32 {
		return crate::org::apache::commons::lang3::time::duration_utils::DurationUtils::get_nanos_of_milli(duration);
	}

	/// Gets the nanosecond part of a Duration converted to milliseconds.
	/// <p>
	/// Handy when calling an API that takes a long of milliseconds and an int of nanoseconds. For example,
	/// {@link Object#wait(long, int)} and {@link Thread#sleep(long, int)}.
	/// </p>
	/// <p>
	/// Note that is this different from {@link Duration#getNano()} because a duration are seconds and nanoseconds.
	/// </p>
	/// @param duration The duration to query.
	/// @return nanoseconds between 0 and 999,999.
	/// @since 3.13.0
	pub fn get_nanos_of_milli(duration: &java::time::Duration) -> i32 {
		return crate::org::apache::commons::lang3::time::duration_utils::DurationUtils::zero_if_null(duration).getNano() % 1_000_000;
	}

	/// Gets a Duration of seconds stored in the system property at the given key.
	/// @param key The property name.
	/// @param def The default value in seconds.
	/// @return a Duration of seconds.
	/// @since 3.19.0
	pub fn get_seconds(key: &java::lang::String, def: i64) -> java::time::Duration {
		return Duration::ofSeconds(&crate::org::apache::commons::lang3::time::duration_utils::DurationUtils::get_long(key, def));
	}

	/// Tests whether the given Duration is positive (duration &gt; 0).
	/// @param duration the value to test
	/// @return whether the given Duration is positive (duration &gt; 0).
	pub fn is_positive(duration: &java::time::Duration) -> bool {
		return !duration.isNegative() && !duration.isZero();
	}

	fn now<E: java::lang::Throwable>(now_consumer: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer) -> java::time::Instant {
		/* final */ let start: Instant = Instant::now();
		now_consumer.accept(start)?;
		return start;
	}

	/// Runs the lambda and returns the duration of its execution.
	/// @param <E> The type of exception throw by the lambda.
	/// @param consumer What to execute.
	/// @return The Duration of execution.
	/// @throws E thrown by the lambda.
	/// @see StopWatch
	/// @since 3.13.0
	pub fn of<E: java::lang::Throwable>(consumer: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer) -> java::time::Duration {
		return crate::org::apache::commons::lang3::time::duration_utils::DurationUtils::since(&crate::org::apache::commons::lang3::time::duration_utils::DurationUtils::now(consumer::accept)?);
	}

	/// Runs the lambda and returns the duration of its execution.
	/// @param <E> The type of exception throw by the lambda.
	/// @param runnable What to execute.
	/// @return The Duration of execution.
	/// @throws E thrown by the lambda.
	/// @see StopWatch
	/// @since 3.13.0
	pub fn of<E: java::lang::Throwable>(runnable: &crate::org::apache::commons::lang3::function::failable_runnable::FailableRunnable) -> java::time::Duration {
		return crate::org::apache::commons::lang3::time::duration_utils::DurationUtils::of(|start| runnable.run()?)?;
	}

	/// Computes the Duration between a start instant and now.
	/// @param startInclusive the start instant, inclusive, not null.
	/// @return a {@link Duration}, not null.
	/// @since 3.13.0
	pub fn since(start_inclusive: &java::time::temporal::Temporal) -> java::time::Duration {
		return Duration::between(start_inclusive, &Instant::now());
	}

	/// Converts a {@link TimeUnit} to a {@link ChronoUnit}.
	/// @param timeUnit A non-null TimeUnit.
	/// @return The corresponding ChronoUnit.
	fn to_chrono_unit(time_unit: &java::util::concurrent::TimeUnit) -> java::time::temporal::ChronoUnit {
		// TODO when using Java >= 9: Use TimeUnit.toChronoUnit().
		match Objects::requireNonNull(time_unit) {
			Nanoseconds => ChronoUnit::NANOS,
			Microseconds => ChronoUnit::MICROS,
			Milliseconds => ChronoUnit::MILLIS,
			Seconds => ChronoUnit::SECONDS,
			Minutes => ChronoUnit::MINUTES,
			Hours => ChronoUnit::HOURS,
			Days => ChronoUnit::DAYS,
			_ => {
				return Err(IllegalArgumentException::new(&time_unit.toString()));
			}
		}
	}

	/// Converts an amount and TimeUnit into a Duration.
	/// @param amount   the amount of the duration, measured in terms of the unit, positive or negative
	/// @param timeUnit the unit that the duration is measured in, must have an exact duration, not null
	/// @return a Duration.
	pub fn to_duration(amount: i64, time_unit: &java::util::concurrent::TimeUnit) -> java::time::Duration {
		return Duration::of(amount, &crate::org::apache::commons::lang3::time::duration_utils::DurationUtils::to_chrono_unit(time_unit)?);
	}

	/// Converts a Duration to milliseconds bound to an int (instead of a long).
	/// <p>
	/// Handy for low-level APIs that take millisecond timeouts in ints rather than longs.
	/// </p>
	/// <ul>
	/// <li>If the duration milliseconds are greater than {@link Integer#MAX_VALUE}, then return
	/// {@link Integer#MAX_VALUE}.</li>
	/// <li>If the duration milliseconds are lesser than {@link Integer#MIN_VALUE}, then return
	/// {@link Integer#MIN_VALUE}.</li>
	/// </ul>
	/// @param duration The duration to convert, not null.
	/// @return int milliseconds.
	pub fn to_millis_int(duration: &java::time::Duration) -> i32 {
		Objects::requireNonNull(duration, "duration");
		// intValue() does not do a narrowing conversion here
		return crate::org::apache::commons::lang3::time::duration_utils::LONG_TO_INT_RANGE.fit(&Long::valueOf(&duration.toMillis())).intValue();
	}

	/// Returns the given non-null value or {@link Duration#ZERO} if null.
	/// @param duration The duration to test.
	/// @return The given duration or {@link Duration#ZERO}.
	pub fn zero_if_null(duration: &java::time::Duration) -> java::time::Duration {
		return ObjectUtils::get_if_null(duration, Duration::ZERO);
	}

	pub fn new() -> crate::org::apache::commons::lang3::time::duration_utils::DurationUtils {
		let mut self_ = DurationUtils;
	// empty
		self_
	}
}

static LONG_TO_INT_RANGE: crate::org::apache::commons::lang3::long_range::LongRange = LongRange::of(crate::org::apache::commons::lang3::math::number_utils::LONG_INT_MIN_VALUE, crate::org::apache::commons::lang3::math::number_utils::LONG_INT_MAX_VALUE);