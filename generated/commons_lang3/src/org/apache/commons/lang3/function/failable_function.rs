use java::util::Objects;
use java::util::function::Function;

/// A functional interface like {@link Function} that declares a {@link Throwable}.
/// @param <T> Input type 1.
/// @param <R> Return type.
/// @param <E> The type of thrown exception or error.
/// @since 3.11
pub trait FailableFunction<T, R, E: /* Java */ java::lang::Throwable /**/> {
	/// Starts a fluent chain like {@code function(foo::bar).andThen(...).andThen(...).apply(...);}
	/// @param <T> Input type.
	/// @param <R> Return type.
	/// @param <E> The type of thrown exception or error.
	/// @param function   the argument to return.
	/// @return the argument
	/// @since 3.14.0
	fn function<T, R, E: /* Java */ java::lang::Throwable /**/>(function: &org::apache::commons::lang3::function::failable_function::FailableFunction) -> org::apache::commons::lang3::function::failable_function::FailableFunction {
		return function;
	}

	/// Returns a function that always returns its input argument.
	/// @param <T> the type of the input and output objects to the function
	/// @param <E> The type of thrown exception or error.
	/// @return a function that always returns its input argument
	fn identity<T, E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_function::FailableFunction {
		return |t| t;
	}

	/// Gets the NOP singleton.
	/// @param <T> Consumed type.
	/// @param <R> Return type.
	/// @param <E> The type of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<T, R, E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_function::FailableFunction {
		return self.NOP;
	}

	/// Returns a composed {@link FailableFunction} like {@link Function#andThen(Function)}.
	/// @param <V> the output type of the {@code after} function, and of the composed function.
	/// @return a composed {@link FailableFunction} like {@link Function#andThen(Function)}.
	/// @param after the operation to perform after this one.
	/// @throws NullPointerException when {@code after} is null.
	fn and_then<V>(&self, after: &org::apache::commons::lang3::function::failable_function::FailableFunction) -> org::apache::commons::lang3::function::failable_function::FailableFunction {
		Objects::requireNonNull(after);
		return |/* final */ t: &T| after.apply(&self.apply(t));
	}

	/// Applies this function.
	/// @param input the input for the function
	/// @return the result of the function
	/// @throws E Thrown when the function fails.
	fn apply(&self, input: T) -> R;

	/// Returns a composed {@link FailableFunction} like {@link Function#compose(Function)}.
	/// @param <V> the input type to the {@code before} function, and to the composed function.
	/// @param before the operator to apply before this one.
	/// @return a composed {@link FailableFunction} like {@link Function#compose(Function)}.
	/// @throws NullPointerException if before is null.
	/// @see #andThen(FailableFunction)
	fn compose<V>(&self, before: &org::apache::commons::lang3::function::failable_function::FailableFunction) -> org::apache::commons::lang3::function::failable_function::FailableFunction {
		Objects::requireNonNull(before);
		return |/* final */ v: &V| self.apply(&before.apply(v)?)?;
	}
}