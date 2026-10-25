use java::util::Objects;
use java::util::function::BiConsumer;

/// A functional interface like {@link BiConsumer} that declares a {@link Throwable}.
/// @param <T> Consumed type 1.
/// @param <U> Consumed type 2.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableBiConsumer<T, U, E: /* Java */ java::lang::Throwable /**/> {
	/// Gets the NOP singleton.
	/// @param <T> Consumed type 1.
	/// @param <U> Consumed type 2.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<T, U, E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer {
		return self.NOP;
	}

	/// Accepts the given arguments.
	/// @param t the first parameter for the consumable to accept
	/// @param u the second parameter for the consumable to accept
	/// @throws E Thrown when the consumer fails.
	fn accept(&self, t: T, u: U) /* thrown(E) */;

	/// Returns a composed {@link FailableBiConsumer} like {@link BiConsumer#andThen(BiConsumer)}.
	/// @param after the operation to perform after this one.
	/// @return a composed {@link FailableBiConsumer} like {@link BiConsumer#andThen(BiConsumer)}.
	/// @throws NullPointerException when {@code after} is null.
	fn and_then(&self, after: &org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer) -> org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer {
		Objects::requireNonNull(after);
		return |t, u| {
			self.accept(t, u)?;
			after.accept(t, u)?;
		};
	}
}