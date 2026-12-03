use java::util::concurrent::ScheduledExecutorService;
use java::util::concurrent::ScheduledFuture;
use java::util::concurrent::ScheduledThreadPoolExecutor;
use java::util::concurrent::TimeUnit;
use java::util::function::Supplier;
use crate::org::apache::commons::lang3::validate::Validate;

/// A specialized <em>semaphore</em> implementation that provides a number of permits in a given time frame.
/// <p>
/// This class is similar to the {@link java.util.concurrent.Semaphore} class provided by the JDK in that it manages a configurable number of permits. Using the
/// {@link #acquire()} method a permit can be requested by a thread. However, there is an additional timing dimension: there is no {@code
/// release()} method for freeing a permit, but all permits are automatically released at the end of a configurable time frame. If a thread calls
/// {@link #acquire()} and the available permits are already exhausted for this time frame, the thread is blocked. When the time frame ends all permits requested
/// so far are restored, and blocking threads are waked up again, so that they can try to acquire a new permit. This basically means that in the specified time
/// frame only the given number of operations is possible.
/// </p>
/// <p>
/// A use case for this class is to artificially limit the load produced by a process. As an example consider an application that issues database queries on a
/// production system in a background process to gather statistical information. This background processing should not produce so much database load that the
/// functionality and the performance of the production system are impacted. Here a {@link TimedSemaphore} could be installed to guarantee that only a given
/// number of database queries are issued per second.
/// </p>
/// <p>
/// A thread class for performing database queries could look as follows:
/// </p>
/// <pre>
/// public class StatisticsThread extends Thread {
/// // The semaphore for limiting database load.
/// private final TimedSemaphore semaphore;
/// // Create an instance and set the semaphore
/// public StatisticsThread(TimedSemaphore timedSemaphore) {
/// semaphore = timedSemaphore;
/// }
/// // Gather statistics
/// public void run() {
/// try {
/// while (true) {
/// semaphore.acquire();   // limit database load
/// performQuery();        // issue a query
/// }
/// } catch (InterruptedException) {
/// // fall through
/// }
/// }
/// ...
/// }
/// </pre>
/// <p>
/// The following code fragment shows how a {@link TimedSemaphore} is created that allows only 10 operations per second and passed to the statistics thread:
/// </p>
/// <pre>
/// TimedSemaphore sem = new TimedSemaphore(1, TimeUnit.SECOND, 10);
/// StatisticsThread thread = new StatisticsThread(sem);
/// thread.start();
/// </pre>
/// <p>
/// When creating an instance the time period for the semaphore must be specified. {@link TimedSemaphore} uses an executor service with a corresponding period to
/// monitor this interval. The {@code
/// ScheduledExecutorService} to be used for this purpose can be provided at construction time. Alternatively the class creates an internal executor service.
/// </p>
/// <p>
/// Client code that uses {@link TimedSemaphore} has to call the {@link #acquire()} method in each processing step. {@link TimedSemaphore} keeps track of the
/// number of invocations of the {@link #acquire()} method and blocks the calling thread if the counter exceeds the limit specified. When the timer signals the
/// end of the time period the counter is reset and all waiting threads are released. Then another cycle can start.
/// </p>
/// <p>
/// An alternative to {@code acquire()} is the {@link #tryAcquire()} method. This method checks whether the semaphore is under the specified limit and increases
/// the internal counter if this is the case. The return value is then <strong>true</strong>, and the calling thread can continue with its action. If the
/// semaphore is already at its limit, {@code tryAcquire()} immediately returns <strong>false</strong> without blocking; the calling thread must then abort its
/// action. This usage scenario prevents blocking of threads.
/// </p>
/// <p>
/// It is possible to modify the limit at any time using the {@link #setLimit(int)} method. This is useful if the load produced by an operation has to be adapted
/// dynamically. In the example scenario with the thread collecting statistics it may make sense to specify a low limit during day time while allowing a higher
/// load in the night time. Reducing the limit takes effect immediately by blocking incoming callers. If the limit is increased, waiting threads are not released
/// immediately, but wake up when the timer runs out. Then, in the next period more processing steps can be performed without blocking. By setting the limit to 0
/// the semaphore can be switched off: in this mode the {@link #acquire()} method never blocks, but lets all callers pass directly.
/// </p>
/// <p>
/// When the {@link TimedSemaphore} is no more needed its {@link #shutdown()} method should be called. This causes the periodic task that monitors the time
/// interval to be canceled. If the {@link ScheduledExecutorService} has been created by the semaphore at construction time, it is also shut down. resources.
/// After that {@link #acquire()} must not be called any more.
/// </p>
/// @since 3.0
pub struct TimedSemaphore {
	executor_service: java::util::concurrent::ScheduledExecutorService,
	period: i64,
	unit: java::util::concurrent::TimeUnit,
	own_executor: bool,
	task: java::util::concurrent::ScheduledFuture,
	total_acquire_count: i64,
	period_count: i64,
	limit: i32,
	acquire_count: i32,
	last_calls_per_period: i32,
	shutdown: bool,
}

impl TimedSemaphore {
	pub const NO_LIMIT: i32 = 0;

	const THREAD_POOL_SIZE: i32 = 1;

	/// Constructs a new Builder.
	/// @return a new Builder.
	/// @since 3.20.0
	pub fn builder() -> crate::org::apache::commons::lang3::concurrent::timed_semaphore::Builder {
		return Builder::new();
	}

	fn new(builder: &crate::org::apache::commons::lang3::concurrent::timed_semaphore::Builder) /* thrown(java.lang.IllegalArgumentException) */ -> crate::org::apache::commons::lang3::concurrent::timed_semaphore::TimedSemaphore {
		let mut self_ = TimedSemaphore {
			executor_service: null,
			period: 0,
			unit: null,
			own_executor: false,
			task: null,
			total_acquire_count: 0,
			period_count: 0,
			limit: 0,
			acquire_count: 0,
			last_calls_per_period: 0,
			shutdown: false,
		};

		Validate::inclusive_between(1, Long::MAX_VALUE, builder.period, "Time period must be greater than 0.")?;
		self_.period = builder.period;
		self_.unit = builder.timeUnit;
		if builder.service != null {
			self_.executor_service = builder.service;
			self_.own_executor = false;
		} else {
			/* final */ let stpe: ScheduledThreadPoolExecutor = ScheduledThreadPoolExecutor::new(crate::org::apache::commons::lang3::concurrent::timed_semaphore::TimedSemaphore::THREAD_POOL_SIZE);
			stpe.setContinueExistingPeriodicTasksAfterShutdownPolicy(false);
			stpe.setExecuteExistingDelayedTasksAfterShutdownPolicy(false);
			self_.executor_service = stpe;
			self_.own_executor = true;
		}
		self_.set_limit(builder.limit);
		self_
	}

	pub fn new(time_period: i64, time_unit: &java::util::concurrent::TimeUnit, limit: i32) -> crate::org::apache::commons::lang3::concurrent::timed_semaphore::TimedSemaphore {
		let mut self_ = TimedSemaphore::new(null, time_period, time_unit, limit);
		self_
	}

	pub fn new(service: &java::util::concurrent::ScheduledExecutorService, time_period: i64, time_unit: &java::util::concurrent::TimeUnit, limit: i32) -> crate::org::apache::commons::lang3::concurrent::timed_semaphore::TimedSemaphore {
		let mut self_ = TimedSemaphore::new(&crate::org::apache::commons::lang3::concurrent::timed_semaphore::TimedSemaphore::builder().set_service(service).set_period(time_period).set_time_unit(time_unit).set_limit(limit));
		self_
	}

	/// A future object representing the timer task.
	/// Stores the total number of invocations of the acquire() method.
	/// The counter for the periods. This counter is increased every time a period ends.
	/// The limit.
	/// The current counter.
	/// The number of invocations of acquire() in the last period.
	/// A flag whether shutdown() was called.
	/// Acquires a permit from this semaphore. This method will block if the limit for the current period has already been reached. If {@link #shutdown()} has
	/// already been invoked, calling this method will cause an exception. The very first call of this method starts the timer task which monitors the time
	/// period set for this {@link TimedSemaphore}. From now on the semaphore is active.
	/// @throws InterruptedException  if the thread gets interrupted.
	/// @throws IllegalStateException if this semaphore is already shut down.
	pub fn acquire(&mut self) /* thrown(java.lang.IllegalStateException | java.lang.InterruptedException) */ {
		self.prepare_acquire()?;
		let mut can_pass: bool;
		loop {
			can_pass = self.acquire_permit();
			if !can_pass {
				self.wait();
			}
			if !(!can_pass) {
				break;
			}
		}
	}

	/// Internal helper method for acquiring a permit. This method checks whether currently a permit can be acquired and - if so - increases the internal
	/// counter. The return value indicates whether a permit could be acquired. This method must be called with the lock of this object held.
	/// @return a flag whether a permit could be acquired.
	fn acquire_permit(&mut self) -> bool {
		if self.get_limit() <= crate::org::apache::commons::lang3::concurrent::timed_semaphore::TimedSemaphore::NO_LIMIT || self.acquire_count < self.get_limit() {
			self.acquire_count += 1;
			return true;
		}
		return false;
	}

	/// The current time period is finished. This method is called by the timer used internally to monitor the time period. It resets the counter and releases
	/// the threads waiting for this barrier.
	fn end_of_period(&mut self) {
		self.last_calls_per_period = self.acquire_count;
		self.total_acquire_count += self.acquire_count;
		self.period_count += 1;
		self.acquire_count = 0;
		self.notifyAll();
	}

	/// Gets the number of invocations of the {@link #acquire()} method for the current period. This may be useful for testing or debugging purposes.
	/// @return the current number of {@link #acquire()} invocations.
	pub fn get_acquire_count(&self) -> i32 {
		return self.acquire_count;
	}

	/// Gets the number of calls to the {@link #acquire()} method that can still be performed in the current period without blocking. This method can give an
	/// indication whether it is safe to call the {@link #acquire()} method without risking to be suspended. However, there is no guarantee that a subsequent
	/// call to {@link #acquire()} actually is not-blocking because in the meantime other threads may have invoked the semaphore.
	/// @return the current number of available {@link #acquire()} calls in the current period.
	pub fn get_available_permits(&self) -> i32 {
		return self.get_limit() - self.get_acquire_count();
	}

	/// Gets the average number of successful (i.e. non-blocking) {@link #acquire()} invocations for the entire life-time of this {@code
	/// TimedSemaphore}. This method can be used for instance for statistical calculations.
	/// @return the average number of {@link #acquire()} invocations per time unit.
	pub fn get_average_calls_per_period(&self) -> f64 {
		return if self.period_count == 0 { 0 } else { self.total_acquire_count as f64 / self.period_count as f64 };
	}

	/// Gets the executor service used by this instance.
	/// @return the executor service.
	fn get_executor_service(&self) -> java::util::concurrent::ScheduledExecutorService {
		return self.executor_service;
	}

	/// Gets the number of (successful) acquire invocations during the last period. This is the number of times the {@link #acquire()} method was called without
	/// blocking. This can be useful for testing or debugging purposes or to determine a meaningful threshold value. If a limit is set, the value returned by
	/// this method won't be greater than this limit.
	/// @return the number of non-blocking invocations of the {@link #acquire()} method.
	pub fn get_last_acquires_per_period(&self) -> i32 {
		return self.last_calls_per_period;
	}

	/// Gets the limit enforced by this semaphore. The limit determines how many invocations of {@link #acquire()} are allowed within the monitored period.
	/// @return the limit.
	pub fn get_limit(&self) -> i32 {
		return self.limit;
	}

	/// Gets the time period. This is the time monitored by this semaphore. Only a given number of invocations of the {@link #acquire()} method is possible in
	/// this period.
	/// @return the time period.
	pub fn get_period(&self) -> i64 {
		return self.period;
	}

	/// Gets the time unit. This is the unit used by {@link #getPeriod()}.
	/// @return the time unit.
	pub fn get_unit(&self) -> java::util::concurrent::TimeUnit {
		return self.unit;
	}

	/// Tests whether the {@link #shutdown()} method has been called on this object. If this method returns <strong>true</strong>, this instance cannot be used
	/// any longer.
	/// @return a flag whether a shutdown has been performed.
	pub fn is_shutdown(&self) -> bool {
		return self.shutdown;
	}

	/// Prepares an acquire operation. Checks for the current state and starts the internal timer if necessary. This method must be called with the lock of this
	/// object held.
	fn prepare_acquire(&mut self) /* thrown(java.lang.IllegalStateException) */ {
		if self.is_shutdown() {
			return Err(IllegalStateException::new("TimedSemaphore is shut down!"));
		}
		if self.task == null {
			self.task = self.start_timer();
		}
	}

	/// Sets the limit. This is the number of times the {@link #acquire()} method can be called within the time period specified. If this limit is reached,
	/// further invocations of {@link #acquire()} will block. Setting the limit to a value &lt;= {@link #NO_LIMIT} will cause the limit to be disabled, i.e. an
	/// arbitrary number of{@link #acquire()} invocations is allowed in the time period.
	/// @param limit the limit.
	pub fn set_limit(&mut self, limit: i32) {
		self.limit = limit;
	}

	/// Initializes a shutdown. After that the object cannot be used anymore. This method can be invoked an arbitrary number of times. All invocations after the
	/// first one do not have any effect.
	pub fn shutdown(&mut self) {
		if !self.shutdown {
			if self.own_executor {
				// if the executor was created by this instance, it has
				// to be shutdown
				self.get_executor_service().shutdownNow();
			}
			if self.task != null {
				self.task.cancel(false);
			}
			self.shutdown = true;
		}
	}

	/// Starts the timer. This method is called when {@link #acquire()} is called for the first time. It schedules a task to be executed at fixed rate to monitor
	/// the time period specified.
	/// @return a future object representing the task scheduled.
	fn start_timer(&self) -> java::util::concurrent::ScheduledFuture {
		return self.get_executor_service().scheduleAtFixedRate(self::endOfPeriod, &self.get_period(), &self.get_period(), &self.get_unit());
	}

	/// Tries to acquire a permit from this semaphore. If the limit of this semaphore has not yet been reached, a permit is acquired, and this method returns
	/// <strong>true</strong>. Otherwise, this method returns immediately with the result <strong>false</strong>.
	/// @return <strong>true</strong> if a permit could be acquired; <strong>false</strong> otherwise.
	/// @throws IllegalStateException if this semaphore is already shut down.
	/// @since 3.5
	pub fn try_acquire(&mut self) -> bool {
		self.prepare_acquire()?;
		return self.acquire_permit();
	}
}

/// Builds new {@link TimedSemaphore}.
/// @since 3.20.0
pub struct Builder {
	service: java::util::concurrent::ScheduledExecutorService,
	period: i64,
	time_unit: java::util::concurrent::TimeUnit,
	limit: i32,
}

impl Builder {
	pub fn new() -> crate::org::apache::commons::lang3::concurrent::timed_semaphore::Builder {
		let mut self_ = Builder {
			service: null,
			period: 0,
			time_unit: null,
			limit: 0,
		};
	// empty
		self_
	}

	pub fn get(&self) -> crate::org::apache::commons::lang3::concurrent::timed_semaphore::TimedSemaphore {
		return TimedSemaphore::new(self);
	}

	/// Sets the limit.
	/// @param limit The limit.
	/// @return {@code this} instance.
	pub fn set_limit(&mut self, limit: i32) -> crate::org::apache::commons::lang3::concurrent::timed_semaphore::Builder {
		self.limit = limit;
		return self;
	}

	/// Sets the time period.
	/// @param period The time period.
	/// @return {@code this} instance.
	pub fn set_period(&mut self, period: i64) -> crate::org::apache::commons::lang3::concurrent::timed_semaphore::Builder {
		self.period = period;
		return self;
	}

	/// Sets the executor service.
	/// @param service The executor service.
	/// @return {@code this} instance.
	pub fn set_service(&mut self, service: &java::util::concurrent::ScheduledExecutorService) -> crate::org::apache::commons::lang3::concurrent::timed_semaphore::Builder {
		self.service = service;
		return self;
	}

	/// Sets the time unit for the period.
	/// @param timeUnit The time unit for the period.
	/// @return {@code this} instance.
	pub fn set_time_unit(&mut self, time_unit: &java::util::concurrent::TimeUnit) -> crate::org::apache::commons::lang3::concurrent::timed_semaphore::Builder {
		self.timeUnit = time_unit;
		return self;
	}
}

impl java::util::function::Supplier for Builder {}