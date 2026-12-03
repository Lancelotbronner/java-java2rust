use java::time::Duration;
use java::time::Instant;
use java::util::ArrayList;
use java::util::Collections;
use java::util::List;
use java::util::Objects;
use java::util::concurrent::TimeUnit;
use java::util::function::Supplier;
use crate::org::apache::commons::lang3::string_utils::StringUtils;
use crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer;
use crate::org::apache::commons::lang3::function::failable_runnable::FailableRunnable;
use crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier;
use crate::org::apache::commons::lang3::tuple::immutable_pair::ImmutablePair;

/// {@link StopWatch} provides a convenient API for timings.
/// <p>
/// To start the watch, call {@link #start()} or {@link StopWatch#createStarted()}. At this point you can:
/// </p>
/// <ul>
/// <li>{@link #split()} the watch to get the time whilst the watch continues in the background. {@link #unsplit()} will remove the effect of the split. At this
/// point, these three options are available again.</li>
/// <li>{@link #suspend()} the watch to pause it. {@link #resume()} allows the watch to continue. Any time between the suspend and resume will not be counted in
/// the total. At this point, these three options are available again.</li>
/// <li>{@link #stop()} the watch to complete the timing session.</li>
/// </ul>
/// <p>
/// It is intended that the output methods {@link #toString()} and {@link #getTime()} should only be called after stop, split or suspend, however a suitable
/// result will be returned at other points.
/// </p>
/// <p>
/// NOTE: As from v2.1, the methods protect against inappropriate calls. Thus you cannot now call stop before start, resume before suspend or unsplit before
/// split.
/// </p>
/// <ol>
/// <li>{@link #split()}, {@link #suspend()}, or {@link #stop()} cannot be invoked twice</li>
/// <li>{@link #unsplit()} may only be called if the watch has been {@link #split()}</li>
/// <li>{@link #resume()} may only be called if the watch has been {@link #suspend()}</li>
/// <li>{@link #start()} cannot be called twice without calling {@link #reset()}</li>
/// </ol>
/// <p>
/// This class is not thread-safe.
/// </p>
/// @see DurationUtils#of(FailableRunnable)
/// @see DurationUtils#of(FailableConsumer)
/// @since 2.0
pub struct StopWatch {
	message: java::lang::String,
	running_state: crate::org::apache::commons::lang3::time::stop_watch::State,
	split_state: crate::org::apache::commons::lang3::time::stop_watch::SplitState,
	start_time_nanos: i64,
	start_instant: java::time::Instant,
	stop_instant: java::time::Instant,
	stop_time_nanos: i64,
	splits: java::util::List,
}

impl StopWatch {
	const NANO_2_MILLIS: i64 = 1_000_000;

	/// Creates a StopWatch.
	/// @return StopWatch a StopWatch.
	/// @since 3.10
	pub fn create() -> crate::org::apache::commons::lang3::time::stop_watch::StopWatch {
		return StopWatch::new();
	}

	/// Creates and starts a StopWatch.
	/// @return StopWatch a started StopWatch.
	/// @since 3.5
	pub fn create_started() -> crate::org::apache::commons::lang3::time::stop_watch::StopWatch {
		/* final */ let sw: StopWatch = StopWatch::new();
		sw.start()?;
		return sw;
	}

	pub fn new() -> crate::org::apache::commons::lang3::time::stop_watch::StopWatch {
		let mut self_ = StopWatch::new(null);
		self_
	}

	pub fn new(message: &java::lang::String) -> crate::org::apache::commons::lang3::time::stop_watch::StopWatch {
		let mut self_ = StopWatch {
			message: null,
			running_state: crate::org::apache::commons::lang3::time::stop_watch::State::Unstarted,
			split_state: crate::org::apache::commons::lang3::time::stop_watch::SplitState::Unsplit,
			start_time_nanos: 0,
			start_instant: null,
			stop_instant: null,
			stop_time_nanos: 0,
			splits: null,
		};

		self_.message = message;
		self_
	}

	/// Formats the split time with {@link DurationFormatUtils#formatDurationHMS}.
	/// @return the split time formatted by {@link DurationFormatUtils#formatDurationHMS}.
	/// @since 3.10
	pub fn format_split_time(&self) -> java::lang::String {
		return DurationFormatUtils::format_duration_h_m_s(&self.get_split_duration().toMillis());
	}

	/// Formats the time formatted with {@link DurationFormatUtils#formatDurationHMS}.
	/// @return the time formatted by {@link DurationFormatUtils#formatDurationHMS}.
	/// @since 3.10
	pub fn format_time(&self) -> java::lang::String {
		return DurationFormatUtils::format_duration_h_m_s(&self.get_time());
	}

	/// Delegates to {@link Supplier#get()} while recording the duration of the call.
	/// @param <T>      the type of results supplied by this supplier.
	/// @param supplier The supplier to {@link Supplier#get()}.
	/// @return a result from the given Supplier.
	/// @since 3.18.0
	pub fn get<T>(&mut self, supplier: &java::util::function::Supplier) -> T {
		self.start_resume();
		let r0 = 'try0: {
			return supplier.get();
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) => (),
			Ok(_) => {
				return supplier.get();
			}
		}
		if let Err(e) = self.suspend() {
			return Err(e);
		};

	}

	/// Gets the Duration on this StopWatch.
	/// <p>
	/// This is either the Duration between the start and the moment this method is called, or the Duration between start and stop.
	/// </p>
	/// @return the Duration.
	/// @since 3.16.0
	pub fn get_duration(&self) -> java::time::Duration {
		return Duration::ofNanos(&self.get_nano_time()?);
	}

	/// Gets the message for string presentation.
	/// @return the message for string presentation.
	/// @since 3.10
	pub fn get_message(&self) -> java::lang::String {
		return self.message;
	}

	/// Gets the split list.
	/// @return the list of splits.
	/// @since 3.20.0
	pub fn get_splits(&self) -> java::util::List {
		return Collections::unmodifiableList(self.splits);
	}

	/// Gets the <em>elapsed</em> time in nanoseconds.
	/// <p>
	/// This is either the time between the start and the moment this method is called, or the amount of time between start and stop.
	/// </p>
	/// @return the <em>elapsed</em> time in nanoseconds.
	/// @see System#nanoTime()
	/// @since 3.0
	pub fn get_nano_time(&self) -> i64 {
		match self.running_state {
			State::Stopped => {
			},
			State::Suspended => self.stop_time_nanos - self.start_time_nanos,
			State::Unstarted => 0,
			State::Running => System::nanoTime() - self.start_time_nanos,
			_ => {
			}
		}
		return Err(IllegalStateException::new("Illegal running state has occurred."));
	}

	/// Gets the split Duration on this StopWatch.
	/// <p>
	/// This is the Duration between start and latest split.
	/// </p>
	/// @return the split Duration.
	/// @throws IllegalStateException if this StopWatch has not yet been split.
	/// @since 3.16.0
	pub fn get_split_duration(&self) -> java::time::Duration {
		return Duration::ofNanos(&self.get_split_nano_time()?);
	}

	/// Gets the split time in nanoseconds.
	/// <p>
	/// This is the time between start and latest split.
	/// </p>
	/// @return the split time in nanoseconds.
	/// @throws IllegalStateException if this StopWatch has not yet been split.
	/// @since 3.0
	pub fn get_split_nano_time(&self) -> i64 {
		if self.split_state != crate::org::apache::commons::lang3::time::stop_watch::SplitState::Split {
			return Err(IllegalStateException::new("Stopwatch must be split to get the split time."));
		}
		return self.splits.get(self.splits.size() - 1).get_right().toNanos();
	}

	/// Gets the split time on this StopWatch.
	/// <p>
	/// This is the time between start and latest split.
	/// </p>
	/// @return the split time in milliseconds.
	/// @throws IllegalStateException if this StopWatch has not yet been split.
	/// @since 2.1
	/// @deprecated Use {@link #getSplitDuration()}.
	pub fn get_split_time(&self) -> i64 {
		return self.nanos_to_millis(&self.get_split_nano_time()?);
	}

	/// Gets the Instant this StopWatch was started, between the current time and midnight, January 1, 1970 UTC.
	/// @return the Instant this StopWatch was started, between the current time and midnight, January 1, 1970 UTC.
	/// @throws IllegalStateException if this StopWatch has not been started.
	/// @since 3.16.0
	pub fn get_start_instant(&self) -> java::time::Instant {
		if self.running_state == crate::org::apache::commons::lang3::time::stop_watch::State::Unstarted {
			return Err(IllegalStateException::new("Stopwatch has not been started"));
		}
		return self.start_instant;
	}

	/// Gets the time this StopWatch was started in milliseconds, between the current time and midnight, January 1, 1970 UTC.
	/// @return the time this StopWatch was started in milliseconds, between the current time and midnight, January 1, 1970 UTC.
	/// @throws IllegalStateException if this StopWatch has not been started.
	/// @since 2.4
	/// @deprecated Use {@link #getStartInstant()}.
	pub fn get_start_time(&self) -> i64 {
		return self.get_start_instant()?.toEpochMilli();
	}

	/// Gets the Instant this StopWatch was stopped, between the current time and midnight, January 1, 1970 UTC.
	/// @return the Instant this StopWatch was stopped in milliseconds, between the current time and midnight, January 1, 1970 UTC.
	/// @throws IllegalStateException if this StopWatch has not been started.
	/// @since 3.16.0
	pub fn get_stop_instant(&self) -> java::time::Instant {
		if self.running_state == crate::org::apache::commons::lang3::time::stop_watch::State::Unstarted {
			return Err(IllegalStateException::new("Stopwatch has not been started"));
		}
		return self.stop_instant;
	}

	/// Gets the time this StopWatch was stopped in milliseconds, between the current time and midnight, January 1, 1970 UTC.
	/// @return the time this StopWatch was stopped in milliseconds, between the current time and midnight, January 1, 1970 UTC.
	/// @throws IllegalStateException if this StopWatch has not been started.
	/// @since 3.12.0
	/// @deprecated Use {@link #getStopInstant()}.
	pub fn get_stop_time(&self) -> i64 {
		// stopTimeNanos stores System.nanoTime() for elapsed time
		return self.get_stop_instant()?.toEpochMilli();
	}

	/// Delegates to {@link FailableSupplier#get()} while recording the duration of the call.
	/// @param <T>      the type of results supplied by this supplier.
	/// @param <E>      The kind of thrown exception or error.
	/// @param supplier The supplier to {@link Supplier#get()}.
	/// @return a result from the given Supplier.
	/// @throws Throwable if the supplier fails.
	/// @since 3.18.0
	pub fn get_t<T, E: java::lang::Throwable>(&mut self, supplier: &crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier) -> T {
		self.start_resume();
		let r0 = 'try0: {
			return match supplier.get() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) => (),
			Ok(_) => {
				return match supplier.get() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			}
		}
		if let Err(e) = self.suspend() {
			return Err(e);
		};

	}

	/// Gets the time on this StopWatch.
	/// <p>
	/// This is either the time between the start and the moment this method is called, or the amount of time between start and stop.
	/// </p>
	/// @return the time in milliseconds.
	/// @see #getDuration()
	pub fn get_time(&self) -> i64 {
		return self.nanos_to_millis(&self.get_nano_time()?);
	}

	/// Gets the time in the specified TimeUnit.
	/// <p>
	/// This is either the time between the start and the moment this method is called, or the amount of time between start and stop. The resulting time will be
	/// expressed in the desired TimeUnit with any remainder rounded down. For example, if the specified unit is {@code TimeUnit.HOURS} and this StopWatch time
	/// is 59 minutes, then the result returned will be {@code 0}.
	/// </p>
	/// @param timeUnit the unit of time, not null.
	/// @return the time in the specified TimeUnit, rounded down.
	/// @since 3.5
	pub fn get_time(&self, time_unit: &java::util::concurrent::TimeUnit) -> i64 {
		return time_unit.convert(&self.get_nano_time()?, TimeUnit::NANOSECONDS);
	}

	/// Tests whether this StopWatch is started. A suspended StopWatch is also started watch.
	/// @return boolean If this StopWatch is started.
	/// @since 3.2
	pub fn is_started(&self) -> bool {
		return self.running_state.is_started();
	}

	/// Tests whether StopWatch is stopped. this StopWatch which's not yet started and explicitly stopped StopWatch is considered as stopped.
	/// @return boolean If this StopWatch is stopped.
	/// @since 3.2
	pub fn is_stopped(&self) -> bool {
		return self.running_state.is_stopped();
	}

	/// Tests whether this StopWatch is suspended.
	/// @return boolean If this StopWatch is suspended.
	/// @since 3.2
	pub fn is_suspended(&self) -> bool {
		return self.running_state.is_suspended();
	}

	/// Converts nanoseconds to milliseconds.
	/// @param nanos nanoseconds to convert.
	/// @return milliseconds conversion result.
	fn nanos_to_millis(&self, nanos: i64) -> i64 {
		return nanos / crate::org::apache::commons::lang3::time::stop_watch::StopWatch::NANO_2_MILLIS;
	}

	/// Resets this StopWatch. Stops it if need be.
	/// <p>
	/// This method clears the internal values to allow the object to be reused.
	/// </p>
	pub fn reset(&mut self) {
		self.running_state = crate::org::apache::commons::lang3::time::stop_watch::State::Unstarted;
		self.split_state = crate::org::apache::commons::lang3::time::stop_watch::SplitState::Unsplit;
		self.splits.clear();
	}

	/// Resumes this StopWatch after a suspend.
	/// <p>
	/// This method resumes the watch after it was suspended. The watch will not include time between the suspend and resume calls in the total time.
	/// </p>
	/// @throws IllegalStateException if this StopWatch has not been suspended.
	pub fn resume(&mut self) /* thrown(java.lang.IllegalStateException) */ {
		if self.running_state != crate::org::apache::commons::lang3::time::stop_watch::State::Suspended {
			return Err(IllegalStateException::new("Stopwatch must be suspended to resume."));
		}
		self.start_time_nanos += System::nanoTime() - self.stop_time_nanos;
		self.running_state = crate::org::apache::commons::lang3::time::stop_watch::State::Running;
	}

	/// Delegates to {@link Runnable#run()} while recording the duration of the call.
	/// @param runnable The runnable to {@link Runnable#run()}.
	/// @since 3.18.0
	pub fn run(&mut self, runnable: &java::lang::Runnable) /* thrown(java.lang.IllegalStateException) */ {
		self.start_resume();
		let r0 = 'try0: {
			runnable.run();
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) => (),
			Ok(_) => (),
		}
		if let Err(e) = self.suspend() {
			return Err(e);
		};

	}

	/// Delegates to {@link FailableRunnable#run()} while recording the duration of the call.
	/// @param <E>      The kind of {@link Throwable}.
	/// @param runnable The runnable to {@link FailableRunnable#run()}.
	/// @throws Throwable Thrown by {@link FailableRunnable#run()}.
	/// @since 3.18.0
	pub fn run_t<E: java::lang::Throwable>(&mut self, runnable: &crate::org::apache::commons::lang3::function::failable_runnable::FailableRunnable) /* thrown(E | java.lang.IllegalStateException | java.lang.Throwable) */ {
		self.start_resume();
		let r0 = 'try0: {
			if let Err(e) = runnable.run() {
				return Err(e);
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) => (),
			Ok(_) => (),
		}
		if let Err(e) = self.suspend() {
			return Err(e);
		};

	}

	/// Splits the time.
	/// <p>
	/// This method sets the stop time of the watch to allow a time to be extracted. The start time is unaffected, enabling {@link #unsplit()} to continue the
	/// timing from the original start point.
	/// </p>
	/// @throws IllegalStateException if this StopWatch is not running.
	pub fn split(&mut self) /* thrown(java.lang.IllegalStateException) */ {
		if self.running_state != crate::org::apache::commons::lang3::time::stop_watch::State::Running {
			return Err(IllegalStateException::new("Stopwatch is not running."));
		}
		self.stop_time_nanos = System::nanoTime();
		self.split_state = crate::org::apache::commons::lang3::time::stop_watch::SplitState::Split;
		self.splits.add(Split::new(&String::valueOf(&self.splits.size()), &Duration::ofNanos(self.stop_time_nanos - self.start_time_nanos)));
	}

	/// Splits the time with a label.
	/// <p>
	/// This method sets the stop time of the watch to allow a time to be extracted. The start time is unaffected, enabling {@link #unsplit()} to continue the
	/// timing from the original start point.
	/// </p>
	/// @param label A message for string presentation.
	/// @throws IllegalStateException if the StopWatch is not running.
	/// @since 3.20.0
	pub fn split(&mut self, label: &java::lang::String) /* thrown(java.lang.IllegalStateException) */ {
		if self.running_state != crate::org::apache::commons::lang3::time::stop_watch::State::Running {
			return Err(IllegalStateException::new("Stopwatch is not running."));
		}
		self.stop_time_nanos = System::nanoTime();
		self.split_state = crate::org::apache::commons::lang3::time::stop_watch::SplitState::Split;
		self.splits.add(Split::new(label, &Duration::ofNanos(self.stop_time_nanos - self.start_time_nanos)));
	}

	/// Starts this StopWatch.
	/// <p>
	/// This method starts a new timing session, clearing any previous values.
	/// </p>
	/// @throws IllegalStateException if this StopWatch is already running.
	pub fn start(&mut self) /* thrown(java.lang.IllegalStateException) */ {
		if self.running_state == crate::org::apache::commons::lang3::time::stop_watch::State::Stopped {
			return Err(IllegalStateException::new("Stopwatch must be reset before being restarted."));
		}
		if self.running_state != crate::org::apache::commons::lang3::time::stop_watch::State::Unstarted {
			return Err(IllegalStateException::new("Stopwatch already started."));
		}
		self.start_time_nanos = System::nanoTime();
		self.start_instant = Instant::now();
		self.running_state = crate::org::apache::commons::lang3::time::stop_watch::State::Running;
		self.splits.clear();
	}

	/// Starts or resumes this StopWatch.
	fn start_resume(&mut self) /* thrown(java.lang.IllegalStateException) */ {
		if self.is_stopped() {
			self.start()?;
		} else if self.is_suspended() {
			self.resume()?;
		}
	}

	/// Stops this StopWatch.
	/// <p>
	/// This method ends a new timing session, allowing the time to be retrieved.
	/// </p>
	/// @throws IllegalStateException if this StopWatch is not running.
	pub fn stop(&mut self) /* thrown(java.lang.IllegalStateException) */ {
		if self.running_state != crate::org::apache::commons::lang3::time::stop_watch::State::Running && self.running_state != crate::org::apache::commons::lang3::time::stop_watch::State::Suspended {
			return Err(IllegalStateException::new("Stopwatch is not running."));
		}
		if self.running_state == crate::org::apache::commons::lang3::time::stop_watch::State::Running {
			self.stop_time_nanos = System::nanoTime();
			self.stop_instant = Instant::now();
		}
		self.running_state = crate::org::apache::commons::lang3::time::stop_watch::State::Stopped;
	}

	/// Suspends this StopWatch for later resumption.
	/// <p>
	/// This method suspends the watch until it is resumed. The watch will not include time between the suspend and resume calls in the total time.
	/// </p>
	/// @throws IllegalStateException if this StopWatch is not currently running.
	pub fn suspend(&mut self) /* thrown(java.lang.IllegalStateException) */ {
		if self.running_state != crate::org::apache::commons::lang3::time::stop_watch::State::Running {
			return Err(IllegalStateException::new("Stopwatch must be running to suspend."));
		}
		self.stop_time_nanos = System::nanoTime();
		self.stop_instant = Instant::now();
		self.running_state = crate::org::apache::commons::lang3::time::stop_watch::State::Suspended;
	}

	/// Gets a summary of the last split time that this StopWatch recorded as a string.
	/// <p>
	/// The format used is ISO 8601-like, [<em>message</em> ]<em>hours</em>:<em>minutes</em>:<em>seconds</em>.<em>milliseconds</em>.
	/// </p>
	/// @return the split time as a String.
	/// @since 2.1
	/// @since 3.10 Returns the prefix {@code "message "} if the message is set.
	pub fn to_split_string(&self) -> java::lang::String {
		/* final */ let msg_str: String = Objects::toString(self.message, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
		/* final */ let formatted_time: String = self.format_split_time();
		return if msg_str.isEmpty() { formatted_time } else { msg_str + crate::org::apache::commons::lang3::string_utils::StringUtils::SPACE + formatted_time };
	}

	/// Gets a summary of the time that this StopWatch recorded as a string.
	/// <p>
	/// The format used is ISO 8601-like, [<em>message</em> ]<em>hours</em>:<em>minutes</em>:<em>seconds</em>.<em>milliseconds</em>.
	/// </p>
	/// @return the time as a String.
	/// @since 3.10 Returns the prefix {@code "message "} if the message is set.
	pub fn to_string(&self) -> java::lang::String {
		/* final */ let msg_str: String = Objects::toString(self.message, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
		/* final */ let formatted_time: String = self.format_time();
		return if msg_str.isEmpty() { formatted_time } else { msg_str + crate::org::apache::commons::lang3::string_utils::StringUtils::SPACE + formatted_time };
	}

	/// Removes the split.
	/// <p>
	/// This method clears the stop time. The start time is unaffected, enabling timing from the original start point to continue.
	/// </p>
	/// @throws IllegalStateException if this StopWatch has not been split.
	pub fn unsplit(&mut self) /* thrown(java.lang.IllegalStateException) */ {
		if self.split_state != crate::org::apache::commons::lang3::time::stop_watch::SplitState::Split {
			return Err(IllegalStateException::new("Stopwatch has not been split."));
		}
		self.split_state = crate::org::apache::commons::lang3::time::stop_watch::SplitState::Unsplit;
		self.splits.remove(self.splits.size() - 1);
	}
}

/// Enumeration type which indicates the split status of a StopWatch.
enum SplitState {
	Split,
	Unsplit
}

/// Enumeration type which indicates the status of a StopWatch.
enum State {
	Running,
	Stopped,
	Suspended,
	Unstarted
}

/// Stores a split as a label and duration.
/// @since 3.20.0
pub struct Split {
	base: crate::org::apache::commons::lang3::tuple::immutable_pair::ImmutablePair,
}

impl Split {
	pub fn new(label: &java::lang::String, duration: &java::time::Duration) -> crate::org::apache::commons::lang3::time::stop_watch::Split {
		let mut self_ = Split {
			base: ImmutablePair::new(label, duration),
		};
		self_
	}

	/// Gets the label of this split.
	/// @return The label of this split.
	pub fn get_label(&self) -> java::lang::String {
		return self.get_left();
	}

	/// Gets the duration of this split.
	/// @return The duration of this split..
	pub fn get_duration(&self) -> java::time::Duration {
		return self.get_right();
	}

	/// Converts this instance to a string.
	/// @return this instance to a string.
	pub fn to_string(&self) -> java::lang::String {
		return String::format("Split [%s, %s])", &self.get_label(), &self.get_duration());
	}
}

impl java::util::Map::Entry for Split {}

impl java::lang::Comparable for Split {}

impl java::io::Serializable for Split {}