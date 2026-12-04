use java::beans::PropertyChangeListener;
use java::beans::PropertyChangeSupport;
use java::util::concurrent::atomic::AtomicReference;

/// Base class for circuit breakers.
/// @param <T> the type of the value monitored by this circuit breaker
/// @since 3.5
pub struct AbstractCircuitBreaker<T> {
	state: java::util::concurrent::atomic::AtomicReference = AtomicReference::new(crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State::Closed),
	change_support: java::beans::PropertyChangeSupport,
}

impl<T> AbstractCircuitBreaker {
	pub const PROPERTY_NAME: java::lang::String = "open";

	/// Converts the given state value to a boolean <em>open</em> property.
	/// @param state the state to be converted
	/// @return the boolean open flag
	fn is_open(state: &crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State) -> bool {
		return state == crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State::Open;
	}

	pub fn new() -> crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker {
		let mut self_ = AbstractCircuitBreaker {
			change_support: null,
			..
		};

		self_.change_support = PropertyChangeSupport::new(self_);
		self_
	}

	/// Adds a change listener to this circuit breaker. This listener is notified whenever
	/// the state of this circuit breaker changes. If the listener is
	/// <strong>null</strong>, it is silently ignored.
	/// @param listener the listener to be added
	pub fn add_change_listener(&self, listener: &java::beans::PropertyChangeListener) {
		self.change_support.addPropertyChangeListener(listener);
	}

	/// Changes the internal state of this circuit breaker. If there is actually a change
	/// of the state value, all registered change listeners are notified.
	/// @param newState the new state to be set
	fn change_state(&self, new_state: &crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State) {
		if self.state.compareAndSet(&new_state.opposite_state(), new_state) {
			self.change_support.firePropertyChange(crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker::PROPERTY_NAME, !crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker::is_open(new_state), &crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker::is_open(new_state));
		}
	}

	/// {@inheritDoc}
	pub fn check_state(&self) -> bool {}

	/// {@inheritDoc}
	pub fn close(&self) {
		self.change_state(crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State::Closed);
	}

	/// {@inheritDoc}
	pub fn increment_and_check_state(&self, increment: T) -> bool {}

	/// {@inheritDoc}
	pub fn is_closed(&self) -> bool {
		return !self.is_open();
	}

	/// {@inheritDoc}
	pub fn is_open(&self) -> bool {
		return crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::AbstractCircuitBreaker::is_open(&self.state.get());
	}

	/// {@inheritDoc}
	pub fn open(&self) {
		self.change_state(crate::org::apache::commons::lang3::concurrent::abstract_circuit_breaker::State::Open);
	}

	/// Removes the specified change listener from this circuit breaker.
	/// @param listener the listener to be removed
	pub fn remove_change_listener(&self, listener: &java::beans::PropertyChangeListener) {
		self.change_support.removePropertyChangeListener(listener);
	}
}

impl<T> crate::org::apache::commons::lang3::concurrent::circuit_breaker::CircuitBreaker for AbstractCircuitBreaker<T> {}

/// An internal enumeration representing the different states of a circuit
/// breaker. This class also contains some logic for performing state
/// transitions. This is done to avoid complex if-conditions in the code of
/// {@link CircuitBreaker}.
enum State {
	Closed,
	Open
}