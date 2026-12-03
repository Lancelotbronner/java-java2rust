use java::util::function::Consumer;
use java::util::function::Function;

/// Provides {@link Consumer} instances.
/// @since 3.13.0
pub struct Consumers;

impl Consumers {
	/// Applies the given {@link Consumer} action to the object if the consumer is not {@code null}. Otherwise, does nothing.
	/// @param consumer the consumer to consume.
	/// @param object   the object to be consumed.
	/// @param <T>      the type of the argument the consumer accepts.
	/// @since 3.15.0
	pub fn accept<T>(consumer: &java::util::function::Consumer, object: T) {
		if consumer != null {
			consumer.accept(object);
		}
	}

	/// Gets the NOP Consumer singleton.
	/// @param <T> type type to consume.
	/// @return the NOP Consumer singleton.
	pub fn nop<T>() -> java::util::function::Consumer {
		return crate::org::apache::commons::lang3::function::consumers::NOP;
	}

	fn new() -> crate::org::apache::commons::lang3::function::consumers::Consumers {
		let mut self_ = Consumers;
	// No instances.
		self_
	}
}

static NOP: java::util::function::Consumer = Function::identity()::apply;