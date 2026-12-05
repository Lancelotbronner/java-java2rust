use crate::org::apache::commons::lang3::function::*;
use java::lang::*;
use java::util::Objects;
use java::util::function::DoubleConsumer;

/// A functional interface like {@link DoubleConsumer} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableDoubleConsumer<E: Throwable> {
	/// Gets the NOP singleton.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<E: Throwable>() -> FailableDoubleConsumer {
		return self.NOP;
	}

	/// Accepts the given arguments.
	/// @param value the parameter for the consumable to accept
	/// @throws E Thrown when the consumer fails.
	fn accept(&self, value: f64) /* thrown(E) */;

	/// Returns a composed {@link FailableDoubleConsumer} like {@link DoubleConsumer#andThen(DoubleConsumer)}.
	/// @param after the operation to perform after this one.
	/// @return a composed {@link FailableDoubleConsumer} like {@link DoubleConsumer#andThen(DoubleConsumer)}.
	/// @throws NullPointerException when {@code after} is null.
	fn and_then(&self, after: &FailableDoubleConsumer) -> FailableDoubleConsumer {
		Objects::requireNonNull(after);
		return |/* final */ t: f64| {
			self.accept(t)?;
			after.accept(t)?;
		};
	}
}