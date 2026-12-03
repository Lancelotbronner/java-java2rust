use java::io::IOException;
use java::io::UncheckedIOException;
use java::lang::reflect::UndeclaredThrowableException;
use java::util::Collection;
use java::util::Objects;
use java::util::Optional;
use java::util::concurrent::Callable;
use java::util::function::BiConsumer;
use java::util::function::BiFunction;
use java::util::function::BiPredicate;
use java::util::function::Consumer;
use java::util::function::Function;
use java::util::function::Predicate;
use java::util::function::Supplier;
use java::util::stream::Stream;
use crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils;
use crate::org::apache::commons::lang3::stream::streams::Streams;
use crate::org::apache::commons::lang3::stream::streams::FailableStream;

/// This class provides utility functions, and classes for working with the {@code java.util.function} package, or more
/// generally, with Java 8 lambdas. More specifically, it attempts to address the fact that lambdas are supposed not to
/// throw Exceptions, at least not checked Exceptions, like instances of {@link Exception}. This enforces the use of
/// constructs like:
/// <pre>{@code
/// Consumer<java.lang.reflect.Method> consumer = m -> {
/// try {
/// m.invoke(o, args);
/// } catch (Throwable t) {
/// throw Failable.rethrow(t);
/// }
/// };
/// }
/// </pre>
/// <p>
/// By replacing a {@link java.util.function.Consumer Consumer&lt;O&gt;} with a {@link FailableConsumer
/// FailableConsumer&lt;O,? extends Throwable&gt;}, this can be written like follows:
/// </p>
/// <pre>{@code
/// Functions.accept(m -> m.invoke(o, args));
/// }</pre>
/// <p>
/// Obviously, the second version is much more concise and the spirit of Lambda expressions is met better than the second
/// version.
/// </p>
/// @since 3.11
pub struct Failable;

impl Failable {
	/// Consumes a consumer and rethrows any exception as a {@link RuntimeException}.
	/// @param consumer the consumer to accept, may be null for a noop.
	/// @param object1 the first object to consume by {@code consumer}
	/// @param object2 the second object to consume by {@code consumer}
	/// @param <T> the type of the first argument the consumer accepts
	/// @param <U> the type of the second argument the consumer accepts
	/// @param <E> the type of checked exception the consumer may throw
	pub fn accept<T, U, E: java::lang::Throwable>(consumer: &crate::org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer, object1: T, object2: U) /* thrown(java.lang.RuntimeException) */ {
		crate::org::apache::commons::lang3::function::failable::Failable::run(consumer, || consumer.accept(object1, object2))?;
	}

	/// Consumes a consumer and rethrows any exception as a {@link RuntimeException}.
	/// @param consumer the consumer to accept, may be null for a noop.
	/// @param object the object to consume by {@code consumer}
	/// @param <T> the type the consumer accepts
	/// @param <E> the type of checked exception the consumer may throw
	pub fn accept<T, E: java::lang::Throwable>(consumer: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer, object: T) /* thrown(java.lang.RuntimeException) */ {
		crate::org::apache::commons::lang3::function::failable::Failable::run(consumer, || consumer.accept(object))?;
	}

	/// Consumes a consumer and rethrows any exception as a {@link RuntimeException}.
	/// @param consumer the consumer to accept, may be null for a noop.
	/// @param value the value to consume by {@code consumer}
	/// @param <E> the type of checked exception the consumer may throw
	pub fn accept<E: java::lang::Throwable>(consumer: &crate::org::apache::commons::lang3::function::failable_double_consumer::FailableDoubleConsumer, value: f64) /* thrown(java.lang.RuntimeException) */ {
		crate::org::apache::commons::lang3::function::failable::Failable::run(consumer, || consumer.accept(value))?;
	}

	/// Consumes a consumer and rethrows any exception as a {@link RuntimeException}.
	/// @param consumer the consumer to accept, may be null for a noop.
	/// @param value the value to consume by {@code consumer}
	/// @param <E> the type of checked exception the consumer may throw
	pub fn accept<E: java::lang::Throwable>(consumer: &crate::org::apache::commons::lang3::function::failable_int_consumer::FailableIntConsumer, value: i32) /* thrown(java.lang.RuntimeException) */ {
		crate::org::apache::commons::lang3::function::failable::Failable::run(consumer, || consumer.accept(value))?;
	}

	/// Consumes a consumer and rethrows any exception as a {@link RuntimeException}.
	/// @param consumer the consumer to accept, may be null for a noop.
	/// @param value the value to consume by {@code consumer}
	/// @param <E> the type of checked exception the consumer may throw
	pub fn accept<E: java::lang::Throwable>(consumer: &crate::org::apache::commons::lang3::function::failable_long_consumer::FailableLongConsumer, value: i64) /* thrown(java.lang.RuntimeException) */ {
		crate::org::apache::commons::lang3::function::failable::Failable::run(consumer, || consumer.accept(value))?;
	}

	/// Applies a function and rethrows any exception as a {@link RuntimeException}.
	/// @param function the function to apply
	/// @param input1 the first input to apply {@code function} on
	/// @param input2 the second input to apply {@code function} on
	/// @param <T> the type of the first argument the function accepts
	/// @param <U> the type of the second argument the function accepts
	/// @param <R> the return type of the function
	/// @param <E> the type of checked exception the function may throw
	/// @return the value returned from the function
	pub fn apply<T, U, R, E: java::lang::Throwable>(function: &crate::org::apache::commons::lang3::function::failable_bi_function::FailableBiFunction, input1: T, input2: U) -> R {
		return crate::org::apache::commons::lang3::function::failable::Failable::get(|| function.apply(input1, input2))?;
	}

	/// Applies a function and rethrows any exception as a {@link RuntimeException}.
	/// @param function the function to apply
	/// @param input the input to apply {@code function} on
	/// @param <T> the type of the argument the function accepts
	/// @param <R> the return type of the function
	/// @param <E> the type of checked exception the function may throw
	/// @return the value returned from the function
	pub fn apply<T, R, E: java::lang::Throwable>(function: &crate::org::apache::commons::lang3::function::failable_function::FailableFunction, input: T) -> R {
		return crate::org::apache::commons::lang3::function::failable::Failable::get(|| function.apply(input))?;
	}

	/// Applies a function and rethrows any exception as a {@link RuntimeException}.
	/// @param function the function to apply
	/// @param left the first input to apply {@code function} on
	/// @param right the second input to apply {@code function} on
	/// @param <E> the type of checked exception the function may throw
	/// @return the value returned from the function
	pub fn apply_as_double<E: java::lang::Throwable>(function: &crate::org::apache::commons::lang3::function::failable_double_binary_operator::FailableDoubleBinaryOperator, left: f64, right: f64) -> f64 {
		return crate::org::apache::commons::lang3::function::failable::Failable::get_as_double(|| function.apply_as_double(left, right))?;
	}

	/// Applies a value to a function if the value isn't {@code null}, otherwise the method returns {@code null}. If the value isn't {@code null} then return the
	/// result of the applying function.
	/// <pre>{@code
	/// Failable.applyNonNull("a", String::toUpperCase)  = "A"
	/// Failable.applyNonNull(null, String::toUpperCase) = null
	/// Failable.applyNonNull("a", s -> null)            = null
	/// }</pre>
	/// <p>
	/// Useful when working with expressions that may return {@code null} as it allows a single-line expression without using temporary local variables or
	/// evaluating expressions twice. Provides an alternative to using {@link Optional} that is shorter and has less allocation.
	/// </p>
	/// @param <T>    The type of the input of this method and the function.
	/// @param <R>    The type of the result of the function and this method.
	/// @param <E>    The type of thrown exception or error.
	/// @param value  The value to apply the function to, may be {@code null}.
	/// @param mapper The function to apply, must not be {@code null}.
	/// @return The result of the function (which may be {@code null}) or {@code null} if the input value is {@code null}.
	/// @throws E Thrown by the given function.
	/// @see #applyNonNull(Object, FailableFunction, FailableFunction)
	/// @see #applyNonNull(Object, FailableFunction, FailableFunction, FailableFunction)
	/// @since 3.19.0
	pub fn apply_non_null<T, R, E: java::lang::Throwable>(value: T, mapper: &crate::org::apache::commons::lang3::function::failable_function::FailableFunction) -> R {
		return if value != null { Objects::requireNonNull(mapper, "mapper").apply(value) } else { null };
	}

	/// Applies values to a chain of functions, where a {@code null} can short-circuit each step. A function is only applied if the previous value is not
	/// {@code null}, otherwise this method returns {@code null}.
	/// <pre>{@code
	/// Failable.applyNonNull(" a ", String::toUpperCase, String::trim) = "A"
	/// Failable.applyNonNull(null, String::toUpperCase, String::trim)  = null
	/// Failable.applyNonNull(" a ", s -> null, String::trim)           = null
	/// Failable.applyNonNull(" a ", String::toUpperCase, s -> null)    = null
	/// }</pre>
	/// <p>
	/// Useful when working with expressions that may return {@code null} as it allows a single-line expression without using temporary local variables or
	/// evaluating expressions twice. Provides an alternative to using {@link Optional} that is shorter and has less allocation.
	/// </p>
	/// @param <T>     The type of the input of this method and the first function.
	/// @param <U>     The type of the result of the first function and the input to the second function.
	/// @param <R>     The type of the result of the second function and this method.
	/// @param <E1>    The type of thrown exception or error by the first function.
	/// @param <E2>    The type of thrown exception or error by the second function.
	/// @param value1  The value to apply the functions to, may be {@code null}.
	/// @param mapper1 The first function to apply, must not be {@code null}.
	/// @param mapper2 The second function to apply, must not be {@code null}.
	/// @return The result of the final function (which may be {@code null}) or {@code null} if the input value or any intermediate value is {@code null}.
	/// @throws E1 Thrown by the first function.
	/// @throws E2 Thrown by the second function.
	/// @see #applyNonNull(Object, FailableFunction)
	/// @see #applyNonNull(Object, FailableFunction, FailableFunction, FailableFunction)
	/// @since 3.19.0
	pub fn apply_non_null<T, U, R, E1: java::lang::Throwable, E2: java::lang::Throwable>(value1: T, mapper1: &crate::org::apache::commons::lang3::function::failable_function::FailableFunction, mapper2: &crate::org::apache::commons::lang3::function::failable_function::FailableFunction) -> R {
		return crate::org::apache::commons::lang3::function::failable::Failable::apply_non_null(&crate::org::apache::commons::lang3::function::failable::Failable::apply_non_null(value1, mapper1)?, mapper2)?;
	}

	/// Applies values to a chain of functions, where a {@code null} can short-circuit each step. A function is only applied if the previous value is not
	/// {@code null}, otherwise this method returns {@code null}.
	/// <pre>{@code
	/// Failable.applyNonNull(" abc ", String::toUpperCase, String::trim, StringUtils::reverse) = "CBA"
	/// Failable.applyNonNull(null, String::toUpperCase, String::trim, StringUtils::reverse)    = null
	/// Failable.applyNonNull(" abc ", s -> null, String::trim, StringUtils::reverse)           = null
	/// Failable.applyNonNull(" abc ", String::toUpperCase, s -> null, StringUtils::reverse)    = null
	/// Failable.applyNonNull(" abc ", String::toUpperCase, String::trim, s -> null)            = null
	/// }</pre>
	/// <p>
	/// Useful when working with expressions that may return {@code null} as it allows a single-line expression without using temporary local variables or
	/// evaluating expressions twice. Provides an alternative to using {@link Optional} that is shorter and has less allocation.
	/// </p>
	/// @param <T>     The type of the input of this method and the first function.
	/// @param <U>     The type of the result of the first function and the input to the second function.
	/// @param <V>     The type of the result of the second function and the input to the third function.
	/// @param <R>     The type of the result of the third function and this method.
	/// @param <E1>    The type of thrown exception or error by the first function.
	/// @param <E2>    The type of thrown exception or error by the second function.
	/// @param <E3>    The type of thrown exception or error by the second function.
	/// @param value1  The value to apply the first function, may be {@code null}.
	/// @param mapper1 The first function to apply, must not be {@code null}.
	/// @param mapper2 The second function to apply, must not be {@code null}.
	/// @param mapper3 The third function to apply, must not be {@code null}.
	/// @return The result of the final function (which may be {@code null}) or {@code null} if the input value or any intermediate value is {@code null}.
	/// @throws E1 Thrown by the first function.
	/// @throws E2 Thrown by the second function.
	/// @throws E3 Thrown by the third function.
	/// @see #applyNonNull(Object, FailableFunction)
	/// @see #applyNonNull(Object, FailableFunction, FailableFunction)
	/// @since 3.19.0
	pub fn apply_non_null<T, U, V, R, E1: java::lang::Throwable, E2: java::lang::Throwable, E3: java::lang::Throwable>(value1: T, mapper1: &crate::org::apache::commons::lang3::function::failable_function::FailableFunction, mapper2: &crate::org::apache::commons::lang3::function::failable_function::FailableFunction, mapper3: &crate::org::apache::commons::lang3::function::failable_function::FailableFunction) -> R {
		return crate::org::apache::commons::lang3::function::failable::Failable::apply_non_null(&crate::org::apache::commons::lang3::function::failable::Failable::apply_non_null(&crate::org::apache::commons::lang3::function::failable::Failable::apply_non_null(value1, mapper1)?, mapper2)?, mapper3)?;
	}

	/// Converts the given {@link FailableBiConsumer} into a standard {@link BiConsumer}.
	/// @param <T> the type of the first argument of the consumers
	/// @param <U> the type of the second argument of the consumers
	/// @param consumer a failable {@link BiConsumer}
	/// @return a standard {@link BiConsumer}
	pub fn as_bi_consumer<T, U>(consumer: &crate::org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer) -> java::util::function::BiConsumer {
		return |input1, input2| crate::org::apache::commons::lang3::function::failable::Failable::accept(consumer, input1, input2)?;
	}

	/// Converts the given {@link FailableBiFunction} into a standard {@link BiFunction}.
	/// @param <T> the type of the first argument of the input of the functions
	/// @param <U> the type of the second argument of the input of the functions
	/// @param <R> the type of the output of the functions
	/// @param function a {@link FailableBiFunction}
	/// @return a standard {@link BiFunction}
	pub fn as_bi_function<T, U, R>(function: &crate::org::apache::commons::lang3::function::failable_bi_function::FailableBiFunction) -> java::util::function::BiFunction {
		return |input1, input2| crate::org::apache::commons::lang3::function::failable::Failable::apply(function, input1, input2)?;
	}

	/// Converts the given {@link FailableBiPredicate} into a standard {@link BiPredicate}.
	/// @param <T> the type of the first argument used by the predicates
	/// @param <U> the type of the second argument used by the predicates
	/// @param predicate a {@link FailableBiPredicate}
	/// @return a standard {@link BiPredicate}
	pub fn as_bi_predicate<T, U>(predicate: &crate::org::apache::commons::lang3::function::failable_bi_predicate::FailableBiPredicate) -> java::util::function::BiPredicate {
		return |input1, input2| crate::org::apache::commons::lang3::function::failable::Failable::test(predicate, input1, input2);
	}

	/// Converts the given {@link FailableCallable} into a standard {@link Callable}.
	/// @param <V> the type used by the callables
	/// @param callable a {@link FailableCallable}
	/// @return a standard {@link Callable}
	pub fn as_callable<V>(callable: &crate::org::apache::commons::lang3::function::failable_callable::FailableCallable) -> java::util::concurrent::Callable {
		return || crate::org::apache::commons::lang3::function::failable::Failable::call(callable);
	}

	/// Converts the given {@link FailableConsumer} into a standard {@link Consumer}.
	/// @param <T> the type used by the consumers
	/// @param consumer a {@link FailableConsumer}
	/// @return a standard {@link Consumer}
	pub fn as_consumer<T>(consumer: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer) -> java::util::function::Consumer {
		return |input| crate::org::apache::commons::lang3::function::failable::Failable::accept(consumer, input)?;
	}

	/// Converts the given {@link FailableFunction} into a standard {@link Function}.
	/// @param <T> the type of the input of the functions
	/// @param <R> the type of the output of the functions
	/// @param function a {code FailableFunction}
	/// @return a standard {@link Function}
	pub fn as_function<T, R>(function: &crate::org::apache::commons::lang3::function::failable_function::FailableFunction) -> java::util::function::Function {
		return |input| crate::org::apache::commons::lang3::function::failable::Failable::apply(function, input)?;
	}

	/// Converts the given {@link FailablePredicate} into a standard {@link Predicate}.
	/// @param <T> the type used by the predicates
	/// @param predicate a {@link FailablePredicate}
	/// @return a standard {@link Predicate}
	pub fn as_predicate<T>(predicate: &crate::org::apache::commons::lang3::function::failable_predicate::FailablePredicate) -> java::util::function::Predicate {
		return |input| crate::org::apache::commons::lang3::function::failable::Failable::test(predicate, input);
	}

	/// Converts the given {@link FailableRunnable} into a standard {@link Runnable}.
	/// @param runnable a {@link FailableRunnable}
	/// @return a standard {@link Runnable}
	pub fn as_runnable(runnable: &crate::org::apache::commons::lang3::function::failable_runnable::FailableRunnable) -> java::lang::Runnable {
		return || crate::org::apache::commons::lang3::function::failable::Failable::run(runnable)?;
	}

	/// Converts the given {@link FailableSupplier} into a standard {@link Supplier}.
	/// @param <T> the type supplied by the suppliers
	/// @param supplier a {@link FailableSupplier}
	/// @return a standard {@link Supplier}
	pub fn as_supplier<T>(supplier: &crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier) -> java::util::function::Supplier {
		return || crate::org::apache::commons::lang3::function::failable::Failable::get(supplier)?;
	}

	/// Calls a callable and rethrows any exception as a {@link RuntimeException}.
	/// @param callable the callable to call
	/// @param <V> the return type of the callable
	/// @param <E> the type of checked exception the callable may throw
	/// @return the value returned from the callable
	pub fn call<V, E: java::lang::Throwable>(callable: &crate::org::apache::commons::lang3::function::failable_callable::FailableCallable) -> V {
		return crate::org::apache::commons::lang3::function::failable::Failable::get(callable::call)?;
	}

	/// Invokes a supplier, and returns the result.
	/// @param supplier The supplier to invoke.
	/// @param <T> The suppliers output type.
	/// @param <E> The type of checked exception, which the supplier can throw.
	/// @return The object, which has been created by the supplier
	pub fn get<T, E: java::lang::Throwable>(supplier: &crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier) -> T {
		let r0 = 'try0: {
			return supplier.get();
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<Throwable>(t) => {
				break 'try0 Err(crate::org::apache::commons::lang3::function::failable::Failable::rethrow(t)?);
			},
			Err(_) => (),
			Ok(_) => {
				return supplier.get();
			}
		}
	}

	/// Invokes a boolean supplier, and returns the result.
	/// @param supplier The boolean supplier to invoke.
	/// @param <E> The type of checked exception, which the supplier can throw.
	/// @return The boolean, which has been created by the supplier
	pub fn get_as_boolean<E: java::lang::Throwable>(supplier: &crate::org::apache::commons::lang3::function::failable_boolean_supplier::FailableBooleanSupplier) -> bool {
		let r0 = 'try0: {
			return supplier.get_as_boolean();
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<Throwable>(t) => {
				break 'try0 Err(crate::org::apache::commons::lang3::function::failable::Failable::rethrow(t)?);
			},
			Err(_) => (),
			Ok(_) => {
				return supplier.get_as_boolean();
			}
		}
	}

	/// Invokes a double supplier, and returns the result.
	/// @param supplier The double supplier to invoke.
	/// @param <E> The type of checked exception, which the supplier can throw.
	/// @return The double, which has been created by the supplier
	pub fn get_as_double<E: java::lang::Throwable>(supplier: &crate::org::apache::commons::lang3::function::failable_double_supplier::FailableDoubleSupplier) -> f64 {
		let r0 = 'try0: {
			return supplier.get_as_double();
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<Throwable>(t) => {
				break 'try0 Err(crate::org::apache::commons::lang3::function::failable::Failable::rethrow(t)?);
			},
			Err(_) => (),
			Ok(_) => {
				return supplier.get_as_double();
			}
		}
	}

	/// Invokes an int supplier, and returns the result.
	/// @param supplier The int supplier to invoke.
	/// @param <E> The type of checked exception, which the supplier can throw.
	/// @return The int, which has been created by the supplier
	pub fn get_as_int<E: java::lang::Throwable>(supplier: &crate::org::apache::commons::lang3::function::failable_int_supplier::FailableIntSupplier) -> i32 {
		let r0 = 'try0: {
			return supplier.get_as_int();
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<Throwable>(t) => {
				break 'try0 Err(crate::org::apache::commons::lang3::function::failable::Failable::rethrow(t)?);
			},
			Err(_) => (),
			Ok(_) => {
				return supplier.get_as_int();
			}
		}
	}

	/// Invokes a long supplier, and returns the result.
	/// @param supplier The long supplier to invoke.
	/// @param <E> The type of checked exception, which the supplier can throw.
	/// @return The long, which has been created by the supplier
	pub fn get_as_long<E: java::lang::Throwable>(supplier: &crate::org::apache::commons::lang3::function::failable_long_supplier::FailableLongSupplier) -> i64 {
		let r0 = 'try0: {
			return supplier.get_as_long();
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<Throwable>(t) => {
				break 'try0 Err(crate::org::apache::commons::lang3::function::failable::Failable::rethrow(t)?);
			},
			Err(_) => (),
			Ok(_) => {
				return supplier.get_as_long();
			}
		}
	}

	/// Invokes a short supplier, and returns the result.
	/// @param supplier The short supplier to invoke.
	/// @param <E> The type of checked exception, which the supplier can throw.
	/// @return The short, which has been created by the supplier
	pub fn get_as_short<E: java::lang::Throwable>(supplier: &crate::org::apache::commons::lang3::function::failable_short_supplier::FailableShortSupplier) -> i16 {
		let r0 = 'try0: {
			return supplier.get_as_short();
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<Throwable>(t) => {
				break 'try0 Err(crate::org::apache::commons::lang3::function::failable::Failable::rethrow(t)?);
			},
			Err(_) => (),
			Ok(_) => {
				return supplier.get_as_short();
			}
		}
	}

	/// Rethrows a {@link Throwable} as an unchecked exception. If the argument is already unchecked, namely a
	/// {@link RuntimeException} or {@link Error} then the argument will be rethrown without modification. If the
	/// exception is {@link IOException} then it will be wrapped into a {@link UncheckedIOException}. In every other
	/// cases the exception will be wrapped into a {@code
	/// UndeclaredThrowableException}
	/// <p>
	/// Note that there is a declared return type for this method, even though it never returns. The reason for that is
	/// to support the usual pattern:
	/// </p>
	/// <pre>
	/// throw rethrow(myUncheckedException);
	/// </pre>
	/// <p>
	/// instead of just calling the method. This pattern may help the Java compiler to recognize that at that point an
	/// exception will be thrown and the code flow analysis will not demand otherwise mandatory commands that could
	/// follow the method call, like a {@code return} statement from a value returning method.
	/// </p>
	/// @param throwable The throwable to rethrow possibly wrapped into an unchecked exception
	/// @return Never returns anything, this method never terminates normally.
	pub fn rethrow(throwable: &java::lang::Throwable) -> java::lang::RuntimeException {
		Objects::requireNonNull(throwable, "throwable");
		ExceptionUtils::throw_unchecked(throwable)?;
		if java::lang::instance_of::<IOException>(throwable) {
			return Err(UncheckedIOException::new(throwable as IOException));
		}
		return Err(UndeclaredThrowableException::new(throwable));
	}

	/// Runs a runnable and rethrows any exception as a {@link RuntimeException}.
	/// @param runnable The runnable to run, may be null for a noop.
	/// @param <E> the type of checked exception the runnable may throw.
	pub fn run<E: java::lang::Throwable>(runnable: &crate::org::apache::commons::lang3::function::failable_runnable::FailableRunnable) /* thrown(T | java.io.UncheckedIOException | java.lang.RuntimeException | java.lang.Throwable | java.lang.reflect.UndeclaredThrowableException) */ {
		if runnable != null {
			let r0 = 'try0: {
				runnable.run();
				break 'try0 Ok(());
			};
			match r0 {
				Err(t) if java::lang::instance_of::<Throwable>(t) => {
					break 'try0 Err(crate::org::apache::commons::lang3::function::failable::Failable::rethrow(t)?);
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
	}

	fn run<E: java::lang::Throwable>(test: &java::lang::Object, runnable: &crate::org::apache::commons::lang3::function::failable_runnable::FailableRunnable) /* thrown(T | java.io.UncheckedIOException | java.lang.RuntimeException | java.lang.Throwable | java.lang.reflect.UndeclaredThrowableException) */ {
		if runnable != null && test != null {
			let r0 = 'try0: {
				runnable.run();
				break 'try0 Ok(());
			};
			match r0 {
				Err(t) if java::lang::instance_of::<Throwable>(t) => {
					break 'try0 Err(crate::org::apache::commons::lang3::function::failable::Failable::rethrow(t)?);
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
	}

	/// Converts the given collection into a {@link FailableStream}. The {@link FailableStream} consists of the
	/// collections elements. Shortcut for
	/// <pre>
	/// Functions.stream(collection.stream());
	/// </pre>
	/// @param collection The collection, which is being converted into a {@link FailableStream}.
	/// @param <E> The collections element type. (In turn, the result streams element type.)
	/// @return The created {@link FailableStream}.
	pub fn stream<E>(collection: &java::util::Collection) -> crate::org::apache::commons::lang3::stream::streams::FailableStream {
		return FailableStream::new(&collection.stream());
	}

	/// Converts the given stream into a {@link FailableStream}. The {@link FailableStream} consists of the same
	/// elements, than the input stream. However, failable lambdas, like {@link FailablePredicate},
	/// {@link FailableFunction}, and {@link FailableConsumer} may be applied, rather than {@link Predicate},
	/// {@link Function}, {@link Consumer}, etc.
	/// @param stream The stream, which is being converted into a {@link FailableStream}.
	/// @param <T> The streams element type.
	/// @return The created {@link FailableStream}.
	pub fn stream<T>(stream: &java::util::stream::Stream) -> crate::org::apache::commons::lang3::stream::streams::FailableStream {
		return FailableStream::new(stream);
	}

	/// Tests a predicate and rethrows any exception as a {@link RuntimeException}.
	/// @param predicate the predicate to test
	/// @param object1 the first input to test by {@code predicate}
	/// @param object2 the second input to test by {@code predicate}
	/// @param <T> the type of the first argument the predicate tests
	/// @param <U> the type of the second argument the predicate tests
	/// @param <E> the type of checked exception the predicate may throw
	/// @return the boolean value returned by the predicate
	pub fn test<T, U, E: java::lang::Throwable>(predicate: &crate::org::apache::commons::lang3::function::failable_bi_predicate::FailableBiPredicate, object1: T, object2: U) -> bool {
		return crate::org::apache::commons::lang3::function::failable::Failable::get_as_boolean(|| predicate.test(object1, object2))?;
	}

	/// Tests a predicate and rethrows any exception as a {@link RuntimeException}.
	/// @param predicate the predicate to test
	/// @param object the input to test by {@code predicate}
	/// @param <T> the type of argument the predicate tests
	/// @param <E> the type of checked exception the predicate may throw
	/// @return the boolean value returned by the predicate
	pub fn test<T, E: java::lang::Throwable>(predicate: &crate::org::apache::commons::lang3::function::failable_predicate::FailablePredicate, object: T) -> bool {
		return crate::org::apache::commons::lang3::function::failable::Failable::get_as_boolean(|| predicate.test(object))?;
	}

	/// A simple try-with-resources implementation, that can be used, if your objects do not implement the
	/// {@link AutoCloseable} interface. The method executes the {@code action}. The method guarantees, that <em>all</em>
	/// the {@code resources} are being executed, in the given order, afterwards, and regardless of success, or failure.
	/// If either the original action, or any of the resource action fails, then the <em>first</em> failure (AKA
	/// {@link Throwable}) is rethrown. Example use:
	/// <pre>{@code
	/// final FileInputStream fis = new FileInputStream("my.file");
	/// Functions.tryWithResources(useInputStream(fis), null, () -> fis.close());
	/// }</pre>
	/// @param action The action to execute. This object <em>will</em> always be invoked.
	/// @param errorHandler An optional error handler, which will be invoked finally, if any error occurred. The error
	/// handler will receive the first error, AKA {@link Throwable}.
	/// @param resources The resource actions to execute. <em>All</em> resource actions will be invoked, in the given
	/// order. A resource action is an instance of {@link FailableRunnable}, which will be executed.
	/// @see #tryWithResources(FailableRunnable, FailableRunnable...)
	pub fn try_with_resources(action: &crate::org::apache::commons::lang3::function::failable_runnable::FailableRunnable, error_handler: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer, resources: &[crate::org::apache::commons::lang3::function::failable_runnable::FailableRunnable]) /* thrown(T | java.io.UncheckedIOException | java.lang.RuntimeException | java.lang.Throwable | java.lang.reflect.UndeclaredThrowableException) */ {
		/* final */ let mut actual_error_handler: FailableConsumer<Throwable, ? extends Throwable>;
		if error_handler == null {
			actual_error_handler = Failable::rethrow;
		} else {
			actual_error_handler = error_handler;
		}
		Streams::of(resources).forEach(|r| Objects::requireNonNull(r, "runnable"));
		let mut th: Throwable = null;
		let r0 = 'try0: {
			action.run();
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<Throwable>(t) => {
				th = t;
			},
			Err(_) => (),
			Ok(_) => (),
		}
		if resources != null {
			for /* final */ runnable in resources {
				let r1 = 'try1: {
					runnable.run();
					break 'try1 Ok(());
				};
				match r1 {
					Err(t) if java::lang::instance_of::<Throwable>(t) => {
						if th == null {
							th = t;
						}
					},
					Err(_) => (),
					Ok(_) => (),
				}
			}
		}
		if th != null {
			let r2 = 'try2: {
				actual_error_handler.accept(th);
				break 'try2 Ok(());
			};
			match r2 {
				Err(t) if java::lang::instance_of::<Throwable>(t) => {
					break 'try2 Err(match crate::org::apache::commons::lang3::function::failable::Failable::rethrow(t) {
						Err(e) => break 'try1 Err(e),
						Ok(s) => s,
					});
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
	}

	/// A simple try-with-resources implementation, that can be used, if your objects do not implement the
	/// {@link AutoCloseable} interface. The method executes the {@code action}. The method guarantees, that <em>all</em>
	/// the {@code resources} are being executed, in the given order, afterwards, and regardless of success, or failure.
	/// If either the original action, or any of the resource action fails, then the <em>first</em> failure (AKA
	/// {@link Throwable}) is rethrown. Example use:
	/// <pre>{@code
	/// final FileInputStream fis = new FileInputStream("my.file");
	/// Functions.tryWithResources(useInputStream(fis), () -> fis.close());
	/// }</pre>
	/// @param action The action to execute. This object <em>will</em> always be invoked.
	/// @param resources The resource actions to execute. <em>All</em> resource actions will be invoked, in the given
	/// order. A resource action is an instance of {@link FailableRunnable}, which will be executed.
	/// @see #tryWithResources(FailableRunnable, FailableConsumer, FailableRunnable...)
	pub fn try_with_resources(action: &crate::org::apache::commons::lang3::function::failable_runnable::FailableRunnable, resources: &[crate::org::apache::commons::lang3::function::failable_runnable::FailableRunnable]) /* thrown(T | java.io.UncheckedIOException | java.lang.RuntimeException | java.lang.Throwable | java.lang.reflect.UndeclaredThrowableException) */ {
		crate::org::apache::commons::lang3::function::failable::Failable::try_with_resources(action, null, resources)?;
	}

	fn new() -> crate::org::apache::commons::lang3::function::failable::Failable {
		let mut self_ = Failable;
	// empty
		self_
	}
}