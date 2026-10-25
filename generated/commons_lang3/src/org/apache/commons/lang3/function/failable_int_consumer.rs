use java::util::Objects;
use java::util::function::IntConsumer;

/// A functional interface like {@link IntConsumer} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableIntConsumer<E: /* Java */ java::lang::Throwable /**/> {
	/// Gets the NOP singleton.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_int_consumer::FailableIntConsumer {
		return self.NOP;
	}

	/// Accepts the given arguments.
	/// @param value the parameter for the consumable to accept
	/// @throws E Thrown when the consumer fails.
	fn accept(&self, value: i32) /* thrown(E) */;

	/// Returns a composed {@link FailableIntConsumer} like {@link IntConsumer#andThen(IntConsumer)}.
	/// @param after the operation to perform after this one.
	/// @return a composed {@link FailableIntConsumer} like {@link IntConsumer#andThen(IntConsumer)}.
	/// @throws NullPointerException if {@code after} is null
	fn and_then(&self, after: &org::apache::commons::lang3::function::failable_int_consumer::FailableIntConsumer) -> org::apache::commons::lang3::function::failable_int_consumer::FailableIntConsumer {
		Objects::requireNonNull(after);
		return |/* final */ t: i32| {
			self.accept(t)?;
			after.accept(t)?;
		};
	}
}