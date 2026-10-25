use java::util::Objects;
use java::util::function::Consumer;
use java::util::function::Function;

/// A functional interface like {@link Consumer} that declares a {@link Throwable}.
/// <p>
/// This is a functional interface whose functional method is {@link #accept(Object)}.
/// </p>
/// @param <T> the type of the input to the operation
/// @param <E> Thrown exception type.
/// @since 3.11
pub trait FailableConsumer<T, E: /* Java */ java::lang::Throwable /**/> {
	/// Gets the NOP singleton.
	/// @param <T> Consumed type 1.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<T, E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_consumer::FailableConsumer {
		return self.NOP;
	}

	/// Accepts the given arguments.
	/// @param object the parameter for the consumable to accept
	/// @throws E Thrown when the consumer fails.
	fn accept(&self, object: T) /* thrown(E) */;

	/// Returns a composed {@link Consumer} like {@link Consumer#andThen(Consumer)}.
	/// @param after the operation to perform after this operation
	/// @return a composed {@link Consumer} like {@link Consumer#andThen(Consumer)}.
	/// @throws NullPointerException when {@code after} is null
	fn and_then(&self, after: &org::apache::commons::lang3::function::failable_consumer::FailableConsumer) -> org::apache::commons::lang3::function::failable_consumer::FailableConsumer {
		Objects::requireNonNull(after);
		return |/* final */ t: &T| {
			self.accept(t)?;
			after.accept(t)?;
		};
	}
}