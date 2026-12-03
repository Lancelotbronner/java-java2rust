use java::util::Objects;
use java::util::function::IntConsumer;

/// A functional interface like {@link IntConsumer} but for {@code byte}.
/// @see IntConsumer
/// @since 3.19.0
pub trait ByteConsumer {
	/// Gets the NOP singleton.
	/// @return The NOP singleton.
	fn nop() -> crate::org::apache::commons::lang3::function::byte_consumer::ByteConsumer {
		return self.NOP;
	}

	/// Accepts the given arguments.
	/// @param value the input argument
	fn accept(&self, value: i8);

	/// Returns a composed {@link ByteConsumer} that performs, in sequence, this operation followed by the {@code after} operation. If performing either
	/// operation throws an exception, it is relayed to the caller of the composed operation. If performing this operation throws an exception, the {@code after}
	/// operation will not be performed.
	/// @param after the operation to perform after this operation
	/// @return a composed {@link ByteConsumer} that performs in sequence this operation followed by the {@code after} operation
	/// @throws NullPointerException if {@code after} is null
	fn and_then(&self, after: &crate::org::apache::commons::lang3::function::byte_consumer::ByteConsumer) -> crate::org::apache::commons::lang3::function::byte_consumer::ByteConsumer {
		Objects::requireNonNull(after);
		return |/* final */ t: i8| {
			self.accept(t);
			after.accept(t);
		};
	}
}