use java::util::Objects;
use java::util::function::IntConsumer;

/// A functional interface like {@link ByteConsumer} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableByteConsumer<E: /* Java */ java::lang::Throwable /**/> {
	/// Gets the NOP singleton.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_byte_consumer::FailableByteConsumer {
		return self.NOP;
	}

	/// Accepts the given arguments.
	/// @param value the parameter for the consumable to accept
	/// @throws E Thrown when the consumer fails.
	fn accept(&self, value: i8) /* thrown(E) */;

	/// Returns a composed {@link FailableByteConsumer} like {@link IntConsumer#andThen(IntConsumer)}.
	/// @param after the operation to perform after this one.
	/// @return a composed {@link FailableByteConsumer} like {@link IntConsumer#andThen(IntConsumer)}.
	/// @throws NullPointerException if {@code after} is null
	fn and_then(&self, after: &org::apache::commons::lang3::function::failable_byte_consumer::FailableByteConsumer) -> org::apache::commons::lang3::function::failable_byte_consumer::FailableByteConsumer {
		Objects::requireNonNull(after);
		return |/* final */ t: i8| {
			self.accept(t)?;
			after.accept(t)?;
		};
	}
}