use java::util::function::DoubleSupplier;

/// A functional interface like {@link DoubleSupplier} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableDoubleSupplier<E: /* Java */ java::lang::Throwable /**/> {
	/// Supplies a double.
	/// @return a result
	/// @throws E if the supplier fails
	fn get_as_double(&self) -> f64;
}