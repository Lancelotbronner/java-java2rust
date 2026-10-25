use java::util::function::Supplier;

/// A functional interface like {@link Supplier} that declares a {@link Throwable}.
/// @param <T> The type of results supplied by this supplier.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableSupplier<T, E: /* Java */ java::lang::Throwable /**/> {
	/// Gets the singleton supplier that always returns null.
	/// <p>
	/// This supplier never throws an exception.
	/// </p>
	/// @param <T> Supplied type.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NUL singleton.
	/// @since 3.14.0
	fn nul<T, E: /* Java */ java::lang::Exception /**/>() -> org::apache::commons::lang3::function::failable_supplier::FailableSupplier {
		return self.NUL;
	}

	/// Supplies an object
	/// @return a result
	/// @throws E if the supplier fails
	fn get(&self) -> T;
}