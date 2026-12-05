use crate::org::apache::commons::lang3::function::*;
use java::lang::*;

/// A functional interface like {@link Runnable} that declares a kind of {@link Throwable}.
/// @param <E> The kind of {@link Throwable}.
/// @since 3.11
pub trait FailableRunnable<E: Throwable> {
	/// Runs the function.
	/// @throws E Thrown when the function fails.
	fn run(&self) /* thrown(E) */;
}