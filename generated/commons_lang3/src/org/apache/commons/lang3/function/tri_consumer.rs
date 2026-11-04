use java::util::Objects;
use java::util::function::Consumer;

/// Represents an operation that accepts three input arguments and returns no result. This is the three-arity
/// specialization of {@link Consumer}. Unlike most other functional interfaces, {@link TriConsumer} is expected to
/// operate via side effects.
/// <p>
/// This is a {@link FunctionalInterface} whose functional method is {@link #accept(Object, Object, Object)}.
/// </p>
/// <p>
/// Provenance: Apache Log4j 2.7
/// </p>
/// @param <T> type of the first argument
/// @param <U> type of the second argument
/// @param <V> type of the third argument
/// @since 3.13.0
pub trait TriConsumer<T, U, V> {
	/// Performs the operation given the specified arguments.
	/// @param k the first input argument
	/// @param v the second input argument
	/// @param s the third input argument
	fn accept(&self, k: T, v: U, s: V);

	/// Returns a composed {@link TriConsumer} that performs, in sequence, this operation followed by the {@code after}
	/// operation. If performing either operation throws an exception, it is relayed to the caller of the composed
	/// operation. If performing this operation throws an exception, the {@code after} operation will not be performed.
	/// @param after the operation to perform after this operation.
	/// @return a composed {@link TriConsumer} that performs in sequence this operation followed by the {@code after}
	/// operation.
	/// @throws NullPointerException if {@code after} is null.
	fn and_then(&self, after: &crate::org::apache::commons::lang3::function::tri_consumer::TriConsumer) -> crate::org::apache::commons::lang3::function::tri_consumer::TriConsumer {
		Objects::requireNonNull(after);
		return |t, u, v| {
			self.accept(t, u, v);
			after.accept(t, u, v);
		};
	}
}