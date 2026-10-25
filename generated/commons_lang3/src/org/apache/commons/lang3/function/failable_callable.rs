/// A functional interface like {@link java.util.concurrent.Callable} that declares a {@link Throwable}.
/// @param <R> Return type.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableCallable<R, E: /* Java */ java::lang::Throwable /**/> {
	/// Calls the callable.
	/// @return The value returned from the callable
	/// @throws E if the callable fails
	fn call(&self) -> R;
}