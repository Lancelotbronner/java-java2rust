use java::util::Objects;
use java::util::Optional;
use java::util::function::Function;

/// Factory for {@link Function}.
/// @since 3.14.0
pub struct Functions;

impl Functions {
	/// Applies the {@link Function} on the object if the function is not {@code null}. Otherwise, does nothing and returns {@code null}.
	/// @param function the function to apply.
	/// @param object   the object to apply the function.
	/// @param <T>      the type of the argument the function applies.
	/// @param <R>      the type of the result the function returns.
	/// @return the value the function returns if the function is not {@code null}; {@code null} otherwise.
	/// @since 3.15.0
	pub fn apply<T, R>(function: &/* Java */ java::util::function::Function /**/, object: T) -> R {
		return if function != null { function.apply(object) } else { null };
	}

	/// Applies a value to a function if the value isn't {@code null}, otherwise the method returns {@code null}. If the value isn't {@code null} then return the
	/// result of the applying function.
	/// <pre>{@code
	/// Functions.applyNonNull("a", String::toUpperCase)  = "A"
	/// Functions.applyNonNull(null, String::toUpperCase) = null
	/// Functions.applyNonNull("a", s -> null)            = null
	/// }</pre>
	/// <p>
	/// Useful when working with expressions that may return {@code null} as it allows a single-line expression without using temporary local variables or
	/// evaluating expressions twice. Provides an alternative to using {@link Optional} that is shorter and has less allocation.
	/// </p>
	/// @param <T>    The type of the input of this method and the function.
	/// @param <R>    The type of the result of the function and this method.
	/// @param value  The value to apply the function to, may be {@code null}.
	/// @param mapper The function to apply, must not be {@code null}.
	/// @return The result of the function (which may be {@code null}) or {@code null} if the input value is {@code null}.
	/// @see #applyNonNull(Object, Function, Function)
	/// @see #applyNonNull(Object, Function, Function, Function)
	/// @since 3.19.0
	pub fn apply_non_null<T, R>(value: T, mapper: &/* Java */ java::util::function::Function /**/) -> R {
		return if value != null { Objects::requireNonNull(mapper, "mapper").apply(value) } else { null };
	}

	/// Applies values to a chain of functions, where a {@code null} can short-circuit each step. A function is only applied if the previous value is not
	/// {@code null}, otherwise this method returns {@code null}.
	/// <pre>{@code
	/// Functions.applyNonNull(" a ", String::toUpperCase, String::trim) = "A"
	/// Functions.applyNonNull(null, String::toUpperCase, String::trim)  = null
	/// Functions.applyNonNull(" a ", s -> null, String::trim)           = null
	/// Functions.applyNonNull(" a ", String::toUpperCase, s -> null)    = null
	/// }</pre>
	/// <p>
	/// Useful when working with expressions that may return {@code null} as it allows a single-line expression without using temporary local variables or
	/// evaluating expressions twice. Provides an alternative to using {@link Optional} that is shorter and has less allocation.
	/// </p>
	/// @param <T>     The type of the input of this method and the first function.
	/// @param <U>     The type of the result of the first function and the input to the second function.
	/// @param <R>     The type of the result of the second function and this method.
	/// @param value1  The value to apply the functions to, may be {@code null}.
	/// @param mapper1 The first function to apply, must not be {@code null}.
	/// @param mapper2 The second function to apply, must not be {@code null}.
	/// @return The result of the final function (which may be {@code null}) or {@code null} if the input value or any intermediate value is {@code null}.
	/// @see #applyNonNull(Object, Function)
	/// @see #applyNonNull(Object, Function, Function, Function)
	/// @since 3.19.0
	pub fn apply_non_null<T, U, R>(value1: T, mapper1: &/* Java */ java::util::function::Function /**/, mapper2: &/* Java */ java::util::function::Function /**/) -> R {
		return org::apache::commons::lang3::function::functions::Functions::apply_non_null(&org::apache::commons::lang3::function::functions::Functions::apply_non_null(value1, mapper1), mapper2);
	}

	/// Applies values to a chain of functions, where a {@code null} can short-circuit each step. A function is only applied if the previous value is not
	/// {@code null}, otherwise this method returns {@code null}.
	/// <pre>{@code
	/// Functions.applyNonNull(" abc ", String::toUpperCase, String::trim, StringUtils::reverse) = "CBA"
	/// Functions.applyNonNull(null, String::toUpperCase, String::trim, StringUtils::reverse)    = null
	/// Functions.applyNonNull(" abc ", s -> null, String::trim, StringUtils::reverse)           = null
	/// Functions.applyNonNull(" abc ", String::toUpperCase, s -> null, StringUtils::reverse)    = null
	/// Functions.applyNonNull(" abc ", String::toUpperCase, String::trim, s -> null)            = null
	/// }</pre>
	/// <p>
	/// Useful when working with expressions that may return {@code null} as it allows a single-line expression without using temporary local variables or
	/// evaluating expressions twice. Provides an alternative to using {@link Optional} that is shorter and has less allocation.
	/// </p>
	/// @param <T>     The type of the input of this method and the first function.
	/// @param <U>     The type of the result of the first function and the input to the second function.
	/// @param <V>     The type of the result of the second function and the input to the third function.
	/// @param <R>     The type of the result of the third function and this method.
	/// @param value1  The value to apply the first function, may be {@code null}.
	/// @param mapper1 The first function to apply, must not be {@code null}.
	/// @param mapper2 The second function to apply, must not be {@code null}.
	/// @param mapper3 The third function to apply, must not be {@code null}.
	/// @return The result of the final function (which may be {@code null}) or {@code null} if the input value or any intermediate value is {@code null}.
	/// @see #applyNonNull(Object, Function)
	/// @see #applyNonNull(Object, Function, Function)
	/// @since 3.19.0
	pub fn apply_non_null<T, U, V, R>(value1: T, mapper1: &/* Java */ java::util::function::Function /**/, mapper2: &/* Java */ java::util::function::Function /**/, mapper3: &/* Java */ java::util::function::Function /**/) -> R {
		return org::apache::commons::lang3::function::functions::Functions::apply_non_null(&org::apache::commons::lang3::function::functions::Functions::apply_non_null(&org::apache::commons::lang3::function::functions::Functions::apply_non_null(value1, mapper1), mapper2), mapper3);
	}

	/// Starts a fluent chain like {@code function(foo::bar).andThen(...).andThen(...).apply(...);}
	/// @param <T>      Input type.
	/// @param <R>      Return type.
	/// @param function the argument to return.
	/// @return the argument
	pub fn function<T, R>(function: &/* Java */ java::util::function::Function /**/) -> /* Java */ java::util::function::Function /**/ {
		return function;
	}

	fn new() -> org::apache::commons::lang3::function::functions::Functions {// no instances needed.
	}
}