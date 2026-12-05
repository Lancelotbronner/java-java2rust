use crate::org::apache::commons::lang3::function::*;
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
	pub fn accept<T>(consumer: &Consumer, object: T) {
		if consumer != null {
			consumer.accept(object);
		}
	}

	/// Gets the NOP Consumer singleton.
	/// @param <T> type type to consume.
	/// @return the NOP Consumer singleton.
	pub fn nop<T>() -> Consumer {
		return crate::org::apache::commons::lang3::function::consumers::NOP;
	}

	fn new() -> Consumers {
	// No instances.
		Consumers
	}
}

static NOP: Consumer = Function::identity()::apply;