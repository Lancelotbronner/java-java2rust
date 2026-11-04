use java::util::Objects;
use java::util::function::LongConsumer;

/// A functional interface like {@link LongConsumer} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableLongConsumer<E: java::lang::Throwable> {
	/// Gets the NOP singleton.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<E: java::lang::Throwable>() -> crate::org::apache::commons::lang3::function::failable_long_consumer::FailableLongConsumer {
		return self.NOP;
	}

	/// Accepts the given arguments.
	/// @param object the parameter for the consumable to accept
	/// @throws E Thrown when the consumer fails.
	fn accept(&self, object: i64) /* thrown(E) */;

	/// Returns a composed {@link FailableLongConsumer} like {@link LongConsumer#andThen(LongConsumer)}.
	/// @param after the operation to perform after this one.
	/// @return a composed {@link FailableLongConsumer} like {@link LongConsumer#andThen(LongConsumer)}.
	/// @throws NullPointerException if {@code after} is null
	fn and_then(&self, after: &crate::org::apache::commons::lang3::function::failable_long_consumer::FailableLongConsumer) -> crate::org::apache::commons::lang3::function::failable_long_consumer::FailableLongConsumer {
		Objects::requireNonNull(after);
		return |/* final */ t: i64| {
			self.accept(t)?;
			after.accept(t)?;
		};
	}
}