use java::beans::PropertyChangeListener;
use java::util::EnumMap;
use java::util::Map;
use java::util::concurrent::TimeUnit;
use java::util::concurrent::atomic::AtomicReference;

/// A simple implementation of the <a
/// href="https://martinfowler.com/bliki/CircuitBreaker.html">Circuit Breaker</a> pattern
/// that counts specific events.
/// <p>
/// A <em>circuit breaker</em> can be used to protect an application against unreliable
/// services or unexpected load. A newly created {@link EventCountCircuitBreaker} object is
/// initially in state <em>closed</em> meaning that no problem has been detected. When the
/// application encounters specific events (like errors or service timeouts), it tells the
/// circuit breaker to increment an internal counter. If the number of events reported in a
/// specific time interval exceeds a configurable threshold, the circuit breaker changes
/// into state <em>open</em>. This means that there is a problem with the associated sub
/// system; the application should no longer call it, but give it some time to settle down.
/// The circuit breaker can be configured to switch back to <em>closed</em> state after a
/// certain time frame if the number of events received goes below a threshold.
/// </p>
/// <p>
/// When a {@link EventCountCircuitBreaker} object is constructed the following parameters
/// can be provided:
/// </p>
/// <ul>
/// <li>A threshold for the number of events that causes a state transition to
/// <em>open</em> state. If more events are received in the configured check interval, the
/// circuit breaker switches to <em>open</em> state.</li>
/// <li>The interval for checks whether the circuit breaker should open. So it is possible
/// to specify something like "The circuit breaker should open if more than 10 errors are
/// encountered in a minute."</li>
/// <li>The same parameters can be specified for automatically closing the circuit breaker
/// again, as in "If the number of requests goes down to 100 per minute, the circuit
/// breaker should close itself again". Depending on the use case, it may make sense to use
/// a slightly lower threshold for closing the circuit breaker than for opening it to avoid
/// continuously flipping when the number of events received is close to the threshold.</li>
/// </ul>
/// <p>
/// This class supports the following typical use cases:
/// </p>
/// <p>
/// <strong>Protecting against load peaks</strong>
/// </p>
/// <p>
/// Imagine you have a server which can handle a certain number of requests per minute.
/// Suddenly, the number of requests increases significantly - maybe because a connected
/// partner system is going mad or due to a denial of service attack. A
/// {@link EventCountCircuitBreaker} can be configured to stop the application from
/// processing requests when a sudden peak load is detected and to start request processing
/// again when things calm down. The following code fragment shows a typical example of
/// such a scenario. Here the {@link EventCountCircuitBreaker} allows up to 1000 requests
/// per minute before it interferes. When the load goes down again to 800 requests per
/// second it switches back to state <em>closed</em>:
/// </p>
/// <pre>
/// EventCountCircuitBreaker breaker = new EventCountCircuitBreaker(1000, 1, TimeUnit.MINUTE, 800);
/// ...
/// public void handleRequest(Request request) {
/// if (breaker.incrementAndCheckState()) {
/// // actually handle this request
/// } else {
/// // do something else, e.g. send an error code
/// }
/// }
/// </pre>
/// <p>
/// <strong>Deal with an unreliable service</strong>
/// </p>
/// <p>
/// In this scenario, an application uses an external service which may fail from time to
/// time. If there are too many errors, the service is considered down and should not be
/// called for a while. This can be achieved using the following pattern - in this concrete
/// example we accept up to 5 errors in 2 minutes; if this limit is reached, the service is
/// given a rest time of 10 minutes:
/// </p>
/// <pre>
/// EventCountCircuitBreaker breaker = new EventCountCircuitBreaker(5, 2, TimeUnit.MINUTE, 5, 10, TimeUnit.MINUTE);
/// ...
/// public void handleRequest(Request request) {
/// if (breaker.checkState()) {
/// try {
/// service.doSomething();
/// } catch (ServiceException ex) {
/// breaker.incrementAndCheckState();
/// }
/// } else {
/// // return an error code, use an alternative service, etc.
/// }
/// }
/// </pre>
/// <p>
/// In addition to automatic state transitions, the state of a circuit breaker can be
/// changed manually using the methods {@link #open()} and {@link #close()}. It is also
/// possible to register {@link PropertyChangeListener} objects that get notified whenever
/// a state transition occurs. This is useful, for instance to directly react on a freshly
/// detected error condition.
/// </p>
/// <p>
/// <em>Implementation notes:</em>
/// </p>
/// <ul>
/// <li>This implementation uses non-blocking algorithms to update the internal counter and
/// state. This should be pretty efficient if there is not too much contention.</li>
/// <li>This implementation is not intended to operate as a high-precision timer in very
/// short check intervals. It is deliberately kept simple to avoid complex and
/// time-consuming state checks. It should work well in time intervals from a few seconds
/// up to minutes and longer. If the intervals become too short, there might be race
/// conditions causing spurious state transitions.</li>
/// <li>The handling of check intervals is a bit simplistic. Therefore, there is no
/// guarantee that the circuit breaker is triggered at a specific point in time; there may
/// be some delay (less than a check interval).</li>
/// </ul>
/// @since 3.5
pub trait EventCountCircuitBreaker: crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker {
	/// Changes the state of this circuit breaker and also initializes a new
	/// {@link CheckIntervalData} object.
	/// @param newState the new state to be set
	fn change_state_and_start_new_check_interval(&self, new_state: &crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State);
	/// Gets the interval (in nanoseconds) for checking for the closing threshold.
	/// @return the opening check interval
	fn get_closing_interval(&self) -> i64;
	/// Gets the threshold value for closing the circuit breaker. If the number of
	/// events received in the time span determined by the closing interval goes below this
	/// threshold, the circuit breaker is closed again.
	/// @return the closing threshold
	fn get_closing_threshold(&self) -> i32;
	/// Gets the interval (in nanoseconds) for checking for the opening threshold.
	/// @return the opening check interval
	fn get_opening_interval(&self) -> i64;
	/// Gets the threshold value for opening the circuit breaker. If this number of
	/// events is received in the time span determined by the opening interval, the circuit
	/// breaker is opened.
	/// @return the opening threshold
	fn get_opening_threshold(&self) -> i32;
	/// Returns the current time in nanoseconds. This method is used to obtain the current
	/// time. This is needed to calculate the check intervals correctly.
	/// @return the current time in nanoseconds
	fn nano_time(&self) -> i64;
	/// Calculates the next {@link CheckIntervalData} object based on the current data and
	/// the current state. The next data object takes the counter increment and the current
	/// time into account.
	/// @param increment the increment for the internal counter
	/// @param currentData the current check data object
	/// @param currentState the current state of the circuit breaker
	/// @param time the current time
	/// @return the updated {@link CheckIntervalData} object
	fn next_check_interval_data(&self, increment: i32, current_data: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData, current_state: &crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State, time: i64) -> crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData;
	/// Actually checks the state of this circuit breaker and executes a state transition
	/// if necessary.
	/// @param increment the increment for the internal counter
	/// @return a flag whether the circuit breaker is now closed
	fn perform_state_check(&self, increment: i32) -> bool;
	/// Updates the {@link CheckIntervalData} object. The current data object is replaced
	/// by the one modified by the last check. The return value indicates whether this was
	/// successful. If it is <strong>false</strong>, another thread interfered, and the
	/// whole operation has to be redone.
	/// @param currentData the current check data object
	/// @param nextData the replacing check data object
	/// @return a flag whether the update was successful
	fn update_check_interval_data(&self, current_data: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData, next_data: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData) -> bool;
}

pub struct EventCountCircuitBreaker {
	base: crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker,
	check_interval_data: java::util::concurrent::atomic::AtomicReference,
	opening_threshold: i32,
	opening_interval: i64,
	closing_threshold: i32,
	closing_interval: i64,
}

impl crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker for EventCountCircuitBreaker {
	/// Adds a change listener to this circuit breaker. This listener is notified whenever
	/// the state of this circuit breaker changes. If the listener is
	/// <strong>null</strong>, it is silently ignored.
	/// @param listener the listener to be added
	fn add_change_listener(&self, listener: &java::beans::PropertyChangeListener) { self.base.change_support.addPropertyChangeListener(listener) }
	/// Changes the internal state of this circuit breaker. If there is actually a change
	/// of the state value, all registered change listeners are notified.
	/// @param newState the new state to be set
	fn change_state(&self, new_state: &crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State) {
		if self.base.state.compareAndSet(&new_state.opposite_state(), new_state) {
			self.base.change_support.firePropertyChange(crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker::PROPERTY_NAME, !crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker::is_open(new_state), &crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker::is_open(new_state));
		}
	}
	/// {@inheritDoc}
	/// <p>
	/// This implementation checks the internal event counter against the
	/// threshold values and the check intervals. This may cause a state change of this
	/// circuit breaker.
	/// </p>
	fn check_state(&self) -> bool { self.perform_state_check(0) }
	/// {@inheritDoc}
	/// <p>
	/// A new check interval is started. If too many events are received in
	/// this interval, the circuit breaker changes again to state open. If this circuit
	/// breaker is already closed, this method has no effect, except that a new check
	/// interval is started.
	/// </p>
	fn close(&self) {
		self.base.close();
		self.check_interval_data.set(CheckIntervalData::new(0, &self.nano_time()));
	}
	/// Increments the monitored value by <strong>1</strong> and performs a check of the current state of this
	/// circuit breaker. This method works like {@link #checkState()}, but the monitored
	/// value is incremented before the state check is performed.
	/// @return <strong>true</strong> if the circuit breaker is now closed;
	/// <strong>false</strong> otherwise
	fn increment_and_check_state(&self) -> bool { self.increment_and_check_state(1) }
	/// {@inheritDoc}
	fn is_closed(&self) -> bool { !self.is_open() }
	/// {@inheritDoc}
	fn is_open(&self) -> bool { crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker::is_open(&self.base.state.get()) }
	/// {@inheritDoc}
	/// <p>
	/// This circuit breaker may close itself again if the number of events
	/// received during a check interval goes below the closing threshold. If this circuit
	/// breaker is already open, this method has no effect, except that a new check
	/// interval is started.
	/// </p>
	fn open(&self) {
		self.base.open();
		self.check_interval_data.set(CheckIntervalData::new(0, &self.nano_time()));
	}
	/// Removes the specified change listener from this circuit breaker.
	/// @param listener the listener to be removed
	fn remove_change_listener(&self, listener: &java::beans::PropertyChangeListener) { self.base.change_support.removePropertyChangeListener(listener) }
}

impl crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::EventCountCircuitBreaker for EventCountCircuitBreaker {
	/// Changes the state of this circuit breaker and also initializes a new
	/// {@link CheckIntervalData} object.
	/// @param newState the new state to be set
	fn change_state_and_start_new_check_interval(&self, new_state: &crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State) {
		self.change_state(new_state);
		self.check_interval_data.set(CheckIntervalData::new(0, &self.nano_time()));
	}
	/// Gets the interval (in nanoseconds) for checking for the closing threshold.
	/// @return the opening check interval
	fn get_closing_interval(&self) -> i64 { self.closing_interval }
	/// Gets the threshold value for closing the circuit breaker. If the number of
	/// events received in the time span determined by the closing interval goes below this
	/// threshold, the circuit breaker is closed again.
	/// @return the closing threshold
	fn get_closing_threshold(&self) -> i32 { self.closing_threshold }
	/// Gets the interval (in nanoseconds) for checking for the opening threshold.
	/// @return the opening check interval
	fn get_opening_interval(&self) -> i64 { self.opening_interval }
	/// Gets the threshold value for opening the circuit breaker. If this number of
	/// events is received in the time span determined by the opening interval, the circuit
	/// breaker is opened.
	/// @return the opening threshold
	fn get_opening_threshold(&self) -> i32 { self.opening_threshold }
	/// Returns the current time in nanoseconds. This method is used to obtain the current
	/// time. This is needed to calculate the check intervals correctly.
	/// @return the current time in nanoseconds
	fn nano_time(&self) -> i64 { System::nanoTime() }
	/// Calculates the next {@link CheckIntervalData} object based on the current data and
	/// the current state. The next data object takes the counter increment and the current
	/// time into account.
	/// @param increment the increment for the internal counter
	/// @param currentData the current check data object
	/// @param currentState the current state of the circuit breaker
	/// @param time the current time
	/// @return the updated {@link CheckIntervalData} object
	fn next_check_interval_data(&self, increment: i32, current_data: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData, current_state: &crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State, time: i64) -> crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData {
		/* final */ let mut next_data: CheckIntervalData;
		if crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::EventCountCircuitBreaker::state_strategy(current_state).is_check_interval_finished(self, current_data, time) {
			next_data = CheckIntervalData::new(increment, time);
		} else {
			next_data = current_data.increment(increment);
		}
		return next_data;
	}
	/// Actually checks the state of this circuit breaker and executes a state transition
	/// if necessary.
	/// @param increment the increment for the internal counter
	/// @return a flag whether the circuit breaker is now closed
	fn perform_state_check(&self, increment: i32) -> bool {
		let mut current_data: CheckIntervalData;
		let mut next_data: CheckIntervalData;
		let mut current_state: State;
		loop {
			/* final */ let time: i64 = self.nano_time();
			current_state = self.base.state.get();
			current_data = self.check_interval_data.get();
			next_data = self.next_check_interval_data(increment, current_data, current_state, time);
			if !(!self.update_check_interval_data(current_data, next_data)) {
				break;
			}
		}
		// Refer to the header comment!
		if crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::EventCountCircuitBreaker::state_strategy(current_state).is_state_transition(self, current_data, next_data) {
			current_state = current_state.opposite_state();
			self.change_state_and_start_new_check_interval(current_state);
		}
		return !crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker::is_open(current_state);
	}
	/// Updates the {@link CheckIntervalData} object. The current data object is replaced
	/// by the one modified by the last check. The return value indicates whether this was
	/// successful. If it is <strong>false</strong>, another thread interfered, and the
	/// whole operation has to be redone.
	/// @param currentData the current check data object
	/// @param nextData the replacing check data object
	/// @return a flag whether the update was successful
	fn update_check_interval_data(&self, current_data: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData, next_data: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData) -> bool { current_data == next_data || self.check_interval_data.compareAndSet(current_data, next_data) }
}

impl EventCountCircuitBreaker {
	/// Creates the map with strategy objects. It allows access for a strategy for a given
	/// state.
	/// @return the strategy map
	fn create_strategy_map() -> java::util::Map {
		/* final */ let map: Map = EnumMap::new(java::lang::class_of::<State>());
		map.put(crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State::Closed, StateStrategyClosed::new());
		map.put(crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State::Open, StateStrategyOpen::new());
		return map;
	}

	/// Returns the {@link AbstractStateStrategy} object responsible for the given state.
	/// @param state the state
	/// @return the corresponding {@link AbstractStateStrategy}
	/// @throws CircuitBreakingException if the strategy cannot be resolved
	fn state_strategy(state: &crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State) -> crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::AbstractStateStrategy {
		return crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::STRATEGY_MAP.get(state);
	}

	pub fn new(threshold: i32, check_interval: i64, check_unit: &java::util::concurrent::TimeUnit) -> crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::EventCountCircuitBreaker {
		let mut self_ = EventCountCircuitBreaker::new(threshold, check_interval, check_unit, threshold);
		self_
	}

	pub fn new(opening_threshold: i32, check_interval: i64, check_unit: &java::util::concurrent::TimeUnit, closing_threshold: i32) -> crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::EventCountCircuitBreaker {
		let mut self_ = EventCountCircuitBreaker::new(opening_threshold, check_interval, check_unit, closing_threshold, check_interval, check_unit);
		self_
	}

	pub fn new(opening_threshold: i32, opening_interval: i64, opening_unit: &java::util::concurrent::TimeUnit, closing_threshold: i32, closing_interval: i64, closing_unit: &java::util::concurrent::TimeUnit) -> crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::EventCountCircuitBreaker {
		let mut self_ = EventCountCircuitBreaker {
			base: crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker::new(),
			check_interval_data: null,
			opening_threshold: 0,
			opening_interval: 0,
			closing_threshold: 0,
			closing_interval: 0,
		};

		self_.check_interval_data = AtomicReference::new(CheckIntervalData::new(0, 0));
		self_.openingThreshold = opening_threshold;
		self_.openingInterval = opening_unit.toNanos(opening_interval);
		self_.closingThreshold = closing_threshold;
		self_.closingInterval = closing_unit.toNanos(closing_interval);
		self_
	}
}

impl crate::org::apache::commons::lang3::concurrent::circuit_breaker::CircuitBreaker for EventCountCircuitBreaker {}

static STRATEGY_MAP: java::util::Map = crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::EventCountCircuitBreaker::create_strategy_map();

/// Internally used class for executing check logic based on the current state of the
/// circuit breaker. Having this logic extracted into special classes avoids complex
/// if-then-else cascades.
struct AbstractStateStrategy;

impl AbstractStateStrategy {
	/// Obtains the check interval to applied for the represented state from the given
	/// {@link CircuitBreaker}.
	/// @param breaker the {@link CircuitBreaker}
	/// @return the check interval to be applied
	fn fetch_check_interval(&self, breaker: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::EventCountCircuitBreaker) -> i64 {}

	/// Tests whether the end of the current check interval is reached.
	/// @param breaker the {@link CircuitBreaker}
	/// @param currentData the current state object
	/// @param now the current time
	/// @return a flag whether the end of the current check interval is reached
	pub fn is_check_interval_finished(&self, breaker: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::EventCountCircuitBreaker, current_data: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData, now: i64) -> bool {
		return now - current_data.get_check_interval_start() > self.fetch_check_interval(breaker);
	}

	/// Tests whether the specified {@link CheckIntervalData} objects indicate that a
	/// state transition should occur. Here the logic which checks for thresholds
	/// depending on the current state is implemented.
	/// @param breaker the {@link CircuitBreaker}
	/// @param currentData the current {@link CheckIntervalData} object
	/// @param nextData the updated {@link CheckIntervalData} object
	/// @return a flag whether a state transition should be performed
	pub fn is_state_transition(&self, breaker: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::EventCountCircuitBreaker, current_data: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData, next_data: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData) -> bool {}
}

/// An internally used data class holding information about the checks performed by
/// this class. Basically, the number of received events and the start time of the
/// current check interval are stored.
struct CheckIntervalData {
	event_count: i32,
	check_interval_start: i64,
}

impl CheckIntervalData {
	fn new(count: i32, interval_start: i64) -> crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData {
		let mut self_ = CheckIntervalData {
			event_count: 0,
			check_interval_start: 0,
		};

		self_.event_count = count;
		self_.check_interval_start = interval_start;
		self_
	}

	/// Gets the start time of the current check interval.
	/// @return the check interval start time
	pub fn get_check_interval_start(&self) -> i64 {
		return self.check_interval_start;
	}

	/// Gets the event counter.
	/// @return the number of received events
	pub fn get_event_count(&self) -> i32 {
		return self.event_count;
	}

	/// Returns a new instance of {@link CheckIntervalData} with the event counter
	/// incremented by the given delta. If the delta is 0, this object is returned.
	/// @param delta the delta
	/// @return the updated instance
	pub fn increment(&self, delta: i32) -> crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData {
		return if delta == 0 { self } else { CheckIntervalData::new(self.get_event_count() + delta, &self.get_check_interval_start()) };
	}
}

/// A specialized {@link AbstractStateStrategy} implementation for the state closed.
struct StateStrategyClosed {
	base: AbstractStateStrategy,
}

impl StateStrategyClosed {
	/// {@inheritDoc}
	fn fetch_check_interval(&self, breaker: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::EventCountCircuitBreaker) -> i64 {
		return breaker.get_opening_interval();
	}

	/// {@inheritDoc}
	pub fn is_state_transition(&self, breaker: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::EventCountCircuitBreaker, current_data: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData, next_data: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData) -> bool {
		return next_data.get_event_count() > breaker.get_opening_threshold();
	}
}

/// A specialized {@link AbstractStateStrategy} implementation for the state open.
struct StateStrategyOpen {
	base: AbstractStateStrategy,
}

impl StateStrategyOpen {
	/// {@inheritDoc}
	fn fetch_check_interval(&self, breaker: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::EventCountCircuitBreaker) -> i64 {
		return breaker.get_closing_interval();
	}

	/// {@inheritDoc}
	pub fn is_state_transition(&self, breaker: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::EventCountCircuitBreaker, current_data: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData, next_data: &crate::org::apache::commons::lang3::concurrent::event_count_circuit_breaker::CheckIntervalData) -> bool {
		return next_data.get_check_interval_start() != current_data.get_check_interval_start() && current_data.get_event_count() < breaker.get_closing_threshold();
	}
}