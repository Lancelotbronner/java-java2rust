use java::util::concurrent::atomic::AtomicLong;

/// A simple implementation of the <a
/// href="https://martinfowler.com/bliki/CircuitBreaker.html">Circuit Breaker</a> pattern
/// that opens if the requested increment amount is greater than a given threshold.
/// <p>
/// It contains an internal counter that starts in zero, and each call increments the counter by a given amount.
/// If the threshold is zero, the circuit breaker will be in a permanent <em>open</em> state.
/// </p>
/// <p>
/// An example of use case could be a memory circuit breaker.
/// </p>
/// <pre>
/// long threshold = 10L;
/// ThresholdCircuitBreaker breaker = new ThresholdCircuitBreaker(10L);
/// ...
/// public void handleRequest(Request request) {
/// long memoryUsed = estimateMemoryUsage(request);
/// if (breaker.incrementAndCheckState(memoryUsed)) {
/// // actually handle this request
/// } else {
/// // do something else, e.g. send an error code
/// }
/// }
/// </pre>
/// <p>#Thread safe#</p>
/// @since 3.5
pub trait ThresholdCircuitBreaker: crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker {
	/// Gets the threshold.
	/// @return the threshold
	fn get_threshold(&self) -> i64;
}

pub struct ThresholdCircuitBreaker {
	base: crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker,
	threshold: i64,
	used: java::util::concurrent::atomic::AtomicLong,
}

impl crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker for ThresholdCircuitBreaker {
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
	fn check_state(&self) -> bool { !self.is_open() }
	/// {@inheritDoc}
	/// <p>Resets the internal counter back to its initial value (zero).</p>
	fn close(&self) {
		self.base.close();
		self.used.set(crate::org::apache::commons::lang3::concurrent::threshold_circuit_breaker::ThresholdCircuitBreaker::INITIAL_COUNT);
	}
	/// {@inheritDoc}
	/// <p>If the threshold is zero, the circuit breaker will be in a permanent <em>open</em> state.</p>
	fn increment_and_check_state(&self, increment: &java::lang::Long) -> bool {
		if self.threshold == 0 {
			self.open();
		}
		/* final */ let used: i64 = self.used.addAndGet(increment);
		if used > self.threshold {
			self.open();
		}
		return self.check_state();
	}
	/// {@inheritDoc}
	fn is_closed(&self) -> bool { !self.is_open() }
	/// {@inheritDoc}
	fn is_open(&self) -> bool { crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker::is_open(&self.base.state.get()) }
	/// {@inheritDoc}
	fn open(&self) { self.change_state(crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State::Open) }
	/// Removes the specified change listener from this circuit breaker.
	/// @param listener the listener to be removed
	fn remove_change_listener(&self, listener: &java::beans::PropertyChangeListener) { self.base.change_support.removePropertyChangeListener(listener) }
}

impl crate::org::apache::commons::lang3::concurrent::threshold_circuit_breaker::ThresholdCircuitBreaker for ThresholdCircuitBreaker {
	/// Gets the threshold.
	/// @return the threshold
	fn get_threshold(&self) -> i64 { self.threshold }
}

impl ThresholdCircuitBreaker {
	const INITIAL_COUNT: i64 = 0;

	pub fn new(threshold: i64) -> crate::org::apache::commons::lang3::concurrent::threshold_circuit_breaker::ThresholdCircuitBreaker {
		let mut self_ = ThresholdCircuitBreaker {
			base: crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker::new(),
			threshold: 0,
			used: null,
		};

		self_.used = AtomicLong::new(crate::org::apache::commons::lang3::concurrent::threshold_circuit_breaker::ThresholdCircuitBreaker::INITIAL_COUNT);
		self_.threshold = threshold;
		self_
	}
}

impl crate::org::apache::commons::lang3::concurrent::circuit_breaker::CircuitBreaker for ThresholdCircuitBreaker {}