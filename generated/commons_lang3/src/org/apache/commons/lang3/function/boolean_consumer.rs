use java::util::Objects;
use java::util::function::IntConsumer;

/// A functional interface like {@link IntConsumer} but for {@code boolean}.
/// @see IntConsumer
/// @since 3.13.0
pub trait BooleanConsumer {
	/// Gets the NOP singleton.
	/// @return The NOP singleton.
	fn nop() -> crate::org::apache::commons::lang3::function::boolean_consumer::BooleanConsumer {
		return self.NOP;
	}

	/// Accepts the given arguments.
	/// @param value the input argument
	fn accept(&self, value: bool);

	/// Returns a composed {@link BooleanConsumer} that performs, in sequence, this operation followed by the {@code after}
	/// operation. If performing either operation throws an exception, it is relayed to the caller of the composed operation.
	/// If performing this operation throws an exception, the {@code after} operation will not be performed.
	/// @param after the operation to perform after this operation
	/// @return a composed {@link BooleanConsumer} that performs in sequence this operation followed by the {@code after}
	/// operation
	/// @throws NullPointerException if {@code after} is null
	fn and_then(&self, after: &crate::org::apache::commons::lang3::function::boolean_consumer::BooleanConsumer) -> crate::org::apache::commons::lang3::function::boolean_consumer::BooleanConsumer {
		Objects::requireNonNull(after);
		return |/* final */ t: bool| {
			self.accept(t);
			after.accept(t);
		};
	}
}