use java::util::function::LongSupplier;

/// A functional interface like {@link LongSupplier} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableLongSupplier<E: /* Java */ java::lang::Throwable /**/> {
	/// Supplies a long.
	/// @return a result
	/// @throws E if the supplier fails
	fn get_as_long(&self) -> i64;
}