use crate::org::apache::commons::lang3::concurrent::*;
use crate::org::apache::commons::lang3::function::failable_function::FailableFunction;

/// Definition of an interface for a wrapper around a calculation that takes a single parameter and returns a result.
/// <p>This interface allows for wrapping a calculation into a class so that it maybe passed around an application.</p>
/// <p>See also {@code FailableFunction<I, O, InterruptedException>}.</p>
/// @param <I> the type of the input to the calculation
/// @param <O> the type of the output of the calculation
/// @see FailableFunction
/// @since 3.6
pub trait Computable<I, O> {
	/// This method carries out the given operation with the provided argument.
	/// @param arg
	/// the argument for the calculation
	/// @return the result of the calculation
	/// @throws InterruptedException
	/// thrown if the calculation is interrupted
	fn compute(&self, arg: I) -> O;
}