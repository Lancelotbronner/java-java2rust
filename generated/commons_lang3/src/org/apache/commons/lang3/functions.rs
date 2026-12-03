use java::io::IOException;
use java::io::UncheckedIOException;
use java::lang::reflect::UndeclaredThrowableException;
use java::util::Arrays;
use java::util::Collection;
use java::util::Objects;
use java::util::concurrent::Callable;
use java::util::function::BiConsumer;
use java::util::function::BiFunction;
use java::util::function::BiPredicate;
use java::util::function::Consumer;
use java::util::function::Function;
use java::util::function::Predicate;
use java::util::function::Supplier;
use java::util::stream::Stream;
use crate::org::apache::commons::lang3::streams::FailableStream;
use crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils;
use crate::org::apache::commons::lang3::function::failable::Failable;
use crate::org::apache::commons::lang3::function::failable_boolean_supplier::FailableBooleanSupplier;

/// This class provides utility functions, and classes for working with the {@code java.util.function} package, or more
/// generally, with Java 8 lambdas. More specifically, it attempts to address the fact that lambdas are supposed not to
/// throw Exceptions, at least not checked Exceptions, AKA instances of {@link Exception}. This enforces the use of
/// constructs like:
/// <pre>
/// {@code
/// Consumer<java.lang.reflect.Method> consumer = m -> {
/// try {
/// m.invoke(o, args);
/// } catch (Throwable t) {
/// throw Functions.rethrow(t);
/// }
/// };
/// }</pre>
/// <p>
/// By replacing a {@link java.util.function.Consumer Consumer&lt;O&gt;} with a {@link FailableConsumer
/// FailableConsumer&lt;O,? extends Throwable&gt;}, this can be written like follows:
/// </p>
/// <pre>
/// {@code
/// Functions.accept((m) -> m.invoke(o,args));
/// }</pre>
/// <p>
/// Obviously, the second version is much more concise and the spirit of Lambda expressions is met better than the second
/// version.
/// </p>
/// @since 3.9
/// @deprecated Use {@link org.apache.commons.lang3.function.Failable}.
pub struct Functions;

impl Functions {
	/// Consumes a consumer and rethrows any exception as a {@link RuntimeException}.
	/// @param consumer the consumer to consume
	/// @param object1 the first object to consume by {@code consumer}
	/// @param object2 the second object to consume by {@code consumer}
	/// @param <O1> the type of the first argument the consumer accepts
	/// @param <O2> the type of the second argument the consumer accepts
	/// @param <T> the type of checked exception the consumer may throw
	pub fn accept<O1, O2, T: java::lang::Throwable>(consumer: &crate::org::apache::commons::lang3::functions::FailableBiConsumer, object1: O1, object2: O2) /* thrown(java.lang.RuntimeException) */ {
		crate::org::apache::commons::lang3::functions::Functions::run(|| consumer.accept(object1, object2))?;
	}

	/// Consumes a consumer and rethrows any exception as a {@link RuntimeException}.
	/// @param consumer the consumer to consume
	/// @param object the object to consume by {@code consumer}
	/// @param <O> the type the consumer accepts
	/// @param <T> the type of checked exception the consumer may throw
	pub fn accept<O, T: java::lang::Throwable>(consumer: &crate::org::apache::commons::lang3::functions::FailableConsumer, object: O) /* thrown(java.lang.RuntimeException) */ {
		crate::org::apache::commons::lang3::functions::Functions::run(|| consumer.accept(object))?;
	}

	/// Applies a function and rethrows any exception as a {@link RuntimeException}.
	/// @param function the function to apply
	/// @param input1 the first input to apply {@code function} on
	/// @param input2 the second input to apply {@code function} on
	/// @param <O1> the type of the first argument the function accepts
	/// @param <O2> the type of the second argument the function accepts
	/// @param <O> the return type of the function
	/// @param <T> the type of checked exception the function may throw
	/// @return the value returned from the function
	pub fn apply<O1, O2, O, T: java::lang::Throwable>(function: &crate::org::apache::commons::lang3::functions::FailableBiFunction, input1: O1, input2: O2) -> O {
		return crate::org::apache::commons::lang3::functions::Functions::get(|| function.apply(input1, input2))?;
	}

	/// Applies a function and rethrows any exception as a {@link RuntimeException}.
	/// @param function the function to apply
	/// @param input the input to apply {@code function} on
	/// @param <I> the type of the argument the function accepts
	/// @param <O> the return type of the function
	/// @param <T> the type of checked exception the function may throw
	/// @return the value returned from the function
	pub fn apply<I, O, T: java::lang::Throwable>(function: &crate::org::apache::commons::lang3::functions::FailableFunction, input: I) -> O {
		return crate::org::apache::commons::lang3::functions::Functions::get(|| function.apply(input))?;
	}

	/// Converts the given {@link FailableBiConsumer} into a standard {@link BiConsumer}.
	/// @param <O1> the type of the first argument of the consumers
	/// @param <O2> the type of the second argument of the consumers
	/// @param consumer a failable {@link BiConsumer}
	/// @return a standard {@link BiConsumer}
	/// @since 3.10
	pub fn as_bi_consumer<O1, O2>(consumer: &crate::org::apache::commons::lang3::functions::FailableBiConsumer) -> java::util::function::BiConsumer {
		return |input1, input2| crate::org::apache::commons::lang3::functions::Functions::accept(consumer, input1, input2)?;
	}

	/// Converts the given {@link FailableBiFunction} into a standard {@link BiFunction}.
	/// @param <O1> the type of the first argument of the input of the functions
	/// @param <O2> the type of the second argument of the input of the functions
	/// @param <O> the type of the output of the functions
	/// @param function a {@link FailableBiFunction}
	/// @return a standard {@link BiFunction}
	/// @since 3.10
	pub fn as_bi_function<O1, O2, O>(function: &crate::org::apache::commons::lang3::functions::FailableBiFunction) -> java::util::function::BiFunction {
		return |input1, input2| crate::org::apache::commons::lang3::functions::Functions::apply(function, input1, input2)?;
	}

	/// Converts the given {@link FailableBiPredicate} into a standard {@link BiPredicate}.
	/// @param <O1> the type of the first argument used by the predicates
	/// @param <O2> the type of the second argument used by the predicates
	/// @param predicate a {@link FailableBiPredicate}
	/// @return a standard {@link BiPredicate}
	/// @since 3.10
	pub fn as_bi_predicate<O1, O2>(predicate: &crate::org::apache::commons::lang3::functions::FailableBiPredicate) -> java::util::function::BiPredicate {
		return |input1, input2| crate::org::apache::commons::lang3::functions::Functions::test(predicate, input1, input2);
	}

	/// Converts the given {@link FailableCallable} into a standard {@link Callable}.
	/// @param <O> the type used by the callables
	/// @param callable a {@link FailableCallable}
	/// @return a standard {@link Callable}
	/// @since 3.10
	pub fn as_callable<O>(callable: &crate::org::apache::commons::lang3::functions::FailableCallable) -> java::util::concurrent::Callable {
		return || crate::org::apache::commons::lang3::functions::Functions::call(callable);
	}

	/// Converts the given {@link FailableConsumer} into a standard {@link Consumer}.
	/// @param <I> the type used by the consumers
	/// @param consumer a {@link FailableConsumer}
	/// @return a standard {@link Consumer}
	/// @since 3.10
	pub fn as_consumer<I>(consumer: &crate::org::apache::commons::lang3::functions::FailableConsumer) -> java::util::function::Consumer {
		return |input| crate::org::apache::commons::lang3::functions::Functions::accept(consumer, input)?;
	}

	/// Converts the given {@link FailableFunction} into a standard {@link Function}.
	/// @param <I> the type of the input of the functions
	/// @param <O> the type of the output of the functions
	/// @param function a {code FailableFunction}
	/// @return a standard {@link Function}
	/// @since 3.10
	pub fn as_function<I, O>(function: &crate::org::apache::commons::lang3::functions::FailableFunction) -> java::util::function::Function {
		return |input| crate::org::apache::commons::lang3::functions::Functions::apply(function, input)?;
	}

	/// Converts the given {@link FailablePredicate} into a standard {@link Predicate}.
	/// @param <I> the type used by the predicates
	/// @param predicate a {@link FailablePredicate}
	/// @return a standard {@link Predicate}
	/// @since 3.10
	pub fn as_predicate<I>(predicate: &crate::org::apache::commons::lang3::functions::FailablePredicate) -> java::util::function::Predicate {
		return |input| crate::org::apache::commons::lang3::functions::Functions::test(predicate, input);
	}

	/// Converts the given {@link FailableRunnable} into a standard {@link Runnable}.
	/// @param runnable a {@link FailableRunnable}
	/// @return a standard {@link Runnable}
	/// @since 3.10
	pub fn as_runnable(runnable: &crate::org::apache::commons::lang3::functions::FailableRunnable) -> java::lang::Runnable {
		return || crate::org::apache::commons::lang3::functions::Functions::run(runnable)?;
	}

	/// Converts the given {@link FailableSupplier} into a standard {@link Supplier}.
	/// @param <O> the type supplied by the suppliers
	/// @param supplier a {@link FailableSupplier}
	/// @return a standard {@link Supplier}
	/// @since 3.10
	pub fn as_supplier<O>(supplier: &crate::org::apache::commons::lang3::functions::FailableSupplier) -> java::util::function::Supplier {
		return || crate::org::apache::commons::lang3::functions::Functions::get(supplier)?;
	}

	/// Calls a callable and rethrows any exception as a {@link RuntimeException}.
	/// @param callable the callable to call
	/// @param <O> the return type of the callable
	/// @param <T> the type of checked exception the callable may throw
	/// @return the value returned from the callable
	pub fn call<O, T: java::lang::Throwable>(callable: &crate::org::apache::commons::lang3::functions::FailableCallable) -> O {
		return crate::org::apache::commons::lang3::functions::Functions::get(callable::call)?;
	}

	/// Invokes a supplier, and returns the result.
	/// @param supplier The supplier to invoke.
	/// @param <O> The suppliers output type.
	/// @param <T> The type of checked exception, which the supplier can throw.
	/// @return The object, which has been created by the supplier
	/// @since 3.10
	pub fn get<O, T: java::lang::Throwable>(supplier: &crate::org::apache::commons::lang3::functions::FailableSupplier) -> O {
		let r0 = 'try0: {
			return supplier.get();
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<Throwable>(t) => {
				break 'try0 Err(crate::org::apache::commons::lang3::functions::Functions::rethrow(t)?);
			},
			Err(_) => (),
			Ok(_) => {
				return supplier.get();
			}
		}
	}

	/// Invokes a boolean supplier, and returns the result.
	/// @param supplier The boolean supplier to invoke.
	/// @param <T> The type of checked exception, which the supplier can throw.
	/// @return The boolean, which has been created by the supplier
	fn get_as_boolean<T: java::lang::Throwable>(supplier: &crate::org::apache::commons::lang3::function::failable_boolean_supplier::FailableBooleanSupplier) -> bool {
		let r0 = 'try0: {
			return supplier.get_as_boolean();
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<Throwable>(t) => {
				break 'try0 Err(crate::org::apache::commons::lang3::functions::Functions::rethrow(t)?);
			},
			Err(_) => (),
			Ok(_) => {
				return supplier.get_as_boolean();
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
	/// throw rethrow(myUncheckedException);</pre>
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
	/// @param runnable The runnable to run
	/// @param <T> the type of checked exception the runnable may throw
	pub fn run<T: java::lang::Throwable>(runnable: &crate::org::apache::commons::lang3::functions::FailableRunnable) /* thrown(java.io.UncheckedIOException | java.lang.RuntimeException | java.lang.Throwable | java.lang.reflect.UndeclaredThrowableException) */ {
		let r0 = 'try0: {
			runnable.run();
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<Throwable>(t) => {
				break 'try0 Err(crate::org::apache::commons::lang3::functions::Functions::rethrow(t)?);
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}

	/// Converts the given collection into a {@link FailableStream}. The {@link FailableStream} consists of the
	/// collections elements. Shortcut for
	/// <pre>
	/// Functions.stream(collection.stream());</pre>
	/// @param collection The collection, which is being converted into a {@link FailableStream}.
	/// @param <O> The collections element type. (In turn, the result streams element type.)
	/// @return The created {@link FailableStream}.
	/// @since 3.10
	pub fn stream<O>(collection: &java::util::Collection) -> crate::org::apache::commons::lang3::streams::FailableStream {
		return FailableStream::new(&collection.stream());
	}

	/// Converts the given stream into a {@link FailableStream}. The {@link FailableStream} consists of the same
	/// elements, than the input stream. However, failable lambdas, like {@link FailablePredicate},
	/// {@link FailableFunction}, and {@link FailableConsumer} may be applied, rather than {@link Predicate},
	/// {@link Function}, {@link Consumer}, etc.
	/// @param stream The stream, which is being converted into a {@link FailableStream}.
	/// @param <O> The streams element type.
	/// @return The created {@link FailableStream}.
	/// @since 3.10
	pub fn stream<O>(stream: &java::util::stream::Stream) -> crate::org::apache::commons::lang3::streams::FailableStream {
		return FailableStream::new(stream);
	}

	/// Tests a predicate and rethrows any exception as a {@link RuntimeException}.
	/// @param predicate the predicate to test
	/// @param object1 the first input to test by {@code predicate}
	/// @param object2 the second input to test by {@code predicate}
	/// @param <O1> the type of the first argument the predicate tests
	/// @param <O2> the type of the second argument the predicate tests
	/// @param <T> the type of checked exception the predicate may throw
	/// @return the boolean value returned by the predicate
	pub fn test<O1, O2, T: java::lang::Throwable>(predicate: &crate::org::apache::commons::lang3::functions::FailableBiPredicate, object1: O1, object2: O2) -> bool {
		return crate::org::apache::commons::lang3::functions::Functions::get_as_boolean(|| predicate.test(object1, object2))?;
	}

	/// Tests a predicate and rethrows any exception as a {@link RuntimeException}.
	/// @param predicate the predicate to test
	/// @param object the input to test by {@code predicate}
	/// @param <O> the type of argument the predicate tests
	/// @param <T> the type of checked exception the predicate may throw
	/// @return the boolean value returned by the predicate
	pub fn test<O, T: java::lang::Throwable>(predicate: &crate::org::apache::commons::lang3::functions::FailablePredicate, object: O) -> bool {
		return crate::org::apache::commons::lang3::functions::Functions::get_as_boolean(|| predicate.test(object))?;
	}

	/// A simple try-with-resources implementation, that can be used, if your objects do not implement the
	/// {@link AutoCloseable} interface. The method executes the {@code action}. The method guarantees, that <em>all</em>
	/// the {@code resources} are being executed, in the given order, afterwards, and regardless of success, or failure.
	/// If either the original action, or any of the resource action fails, then the <em>first</em> failure (AKA
	/// {@link Throwable}) is rethrown. Example use:
	/// <pre>
	/// {@code
	/// final FileInputStream fis = new FileInputStream("my.file");
	/// Functions.tryWithResources(useInputStream(fis), null, () -> fis.close());
	/// }</pre>
	/// @param action The action to execute. This object <em>will</em> always be invoked.
	/// @param errorHandler An optional error handler, which will be invoked finally, if any error occurred. The error
	/// handler will receive the first error, AKA {@link Throwable}.
	/// @param resources The resource actions to execute. <em>All</em> resource actions will be invoked, in the given
	/// order. A resource action is an instance of {@link FailableRunnable}, which will be executed.
	/// @see #tryWithResources(FailableRunnable, FailableRunnable...)
	pub fn try_with_resources(action: &crate::org::apache::commons::lang3::functions::FailableRunnable, error_handler: &crate::org::apache::commons::lang3::functions::FailableConsumer, resources: &[crate::org::apache::commons::lang3::functions::FailableRunnable]) {
		/* final */ let fr: [Option<FailableRunnable>; resources.length] = [None; resources.length];
		Arrays::setAll(fr, |i| || resources[i].run());
		Failable::try_with_resources(action::run, if error_handler != null { errorHandler::accept } else { null }, fr)?;
	}

	/// A simple try-with-resources implementation, that can be used, if your objects do not implement the
	/// {@link AutoCloseable} interface. The method executes the {@code action}. The method guarantees, that <em>all</em>
	/// the {@code resources} are being executed, in the given order, afterwards, and regardless of success, or failure.
	/// If either the original action, or any of the resource action fails, then the <em>first</em> failure (AKA
	/// {@link Throwable}) is rethrown. Example use:
	/// <pre>
	/// {@code
	/// final FileInputStream fis = new FileInputStream("my.file");
	/// Functions.tryWithResources(useInputStream(fis), () -> fis.close());
	/// }</pre>
	/// @param action The action to execute. This object <em>will</em> always be invoked.
	/// @param resources The resource actions to execute. <em>All</em> resource actions will be invoked, in the given
	/// order. A resource action is an instance of {@link FailableRunnable}, which will be executed.
	/// @see #tryWithResources(FailableRunnable, FailableConsumer, FailableRunnable...)
	pub fn try_with_resources(action: &crate::org::apache::commons::lang3::functions::FailableRunnable, resources: &[crate::org::apache::commons::lang3::functions::FailableRunnable]) {
		crate::org::apache::commons::lang3::functions::Functions::try_with_resources(action, null, resources);
	}

	pub fn new() -> crate::org::apache::commons::lang3::functions::Functions {
		let mut self_ = Functions;
	// empty
		self_
	}
}

/// A functional interface like {@link BiConsumer} that declares a {@link Throwable}.
/// <p>TODO for 4.0: Move to org.apache.commons.lang3.function.</p>
/// @param <O1> Consumed type 1.
/// @param <O2> Consumed type 2.
/// @param <T> Thrown exception.
/// @deprecated Use {@link org.apache.commons.lang3.function.FailableBiConsumer}.
pub trait FailableBiConsumer<O1, O2, T: java::lang::Throwable> {
	/// Accepts the consumer.
	/// @param object1 the first parameter for the consumable to accept
	/// @param object2 the second parameter for the consumable to accept
	/// @throws T Thrown when the consumer fails.
	fn accept(&self, object1: O1, object2: O2) /* thrown(T) */;
}

/// A functional interface like {@link BiFunction} that declares a {@link Throwable}.
/// <p>TODO for 4.0: Move to org.apache.commons.lang3.function.</p>
/// @param <O1> Input type 1.
/// @param <O2> Input type 2.
/// @param <R> Return type.
/// @param <T> Thrown exception.
/// @deprecated Use {@link org.apache.commons.lang3.function.FailableBiFunction}.
pub trait FailableBiFunction<O1, O2, R, T: java::lang::Throwable> {
	/// Applies this function.
	/// @param input1 the first input for the function
	/// @param input2 the second input for the function
	/// @return the result of the function
	/// @throws T Thrown when the function fails.
	fn apply(&self, input1: O1, input2: O2) -> R;
}

/// A functional interface like {@link BiPredicate} that declares a {@link Throwable}.
/// <p>TODO for 4.0: Move to org.apache.commons.lang3.function.</p>
/// @param <O1> Predicate type 1.
/// @param <O2> Predicate type 2.
/// @param <T> Thrown exception.
/// @deprecated Use {@link org.apache.commons.lang3.function.FailableBiPredicate}.
pub trait FailableBiPredicate<O1, O2, T: java::lang::Throwable> {
	/// Tests the predicate.
	/// @param object1 the first object to test the predicate on
	/// @param object2 the second object to test the predicate on
	/// @return the predicate's evaluation
	/// @throws T if the predicate fails
	fn test(&self, object1: O1, object2: O2) -> bool;
}

/// A functional interface like {@link java.util.concurrent.Callable} that declares a {@link Throwable}.
/// <p>TODO for 4.0: Move to org.apache.commons.lang3.function.</p>
/// @param <R> Return type.
/// @param <T> Thrown exception.
/// @deprecated Use {@link org.apache.commons.lang3.function.FailableCallable}.
pub trait FailableCallable<R, T: java::lang::Throwable> {
	/// Calls the callable.
	/// @return The value returned from the callable
	/// @throws T if the callable fails
	fn call(&self) -> R;
}

/// A functional interface like {@link Consumer} that declares a {@link Throwable}.
/// <p>TODO for 4.0: Move to org.apache.commons.lang3.function.</p>
/// @param <O> Consumed type 1.
/// @param <T> Thrown exception.
/// @deprecated Use {@link org.apache.commons.lang3.function.FailableConsumer}.
pub trait FailableConsumer<O, T: java::lang::Throwable> {
	/// Accepts the consumer.
	/// @param object the parameter for the consumable to accept
	/// @throws T Thrown when the consumer fails.
	fn accept(&self, object: O) /* thrown(T) */;
}

/// A functional interface like {@link Function} that declares a {@link Throwable}.
/// <p>TODO for 4.0: Move to org.apache.commons.lang3.function.</p>
/// @param <I> Input type 1.
/// @param <R> Return type.
/// @param <T> Thrown exception.
/// @deprecated Use {@link org.apache.commons.lang3.function.FailableFunction}.
pub trait FailableFunction<I, R, T: java::lang::Throwable> {
	/// Applies this function.
	/// @param input the input for the function
	/// @return the result of the function
	/// @throws T Thrown when the function fails.
	fn apply(&self, input: I) -> R;
}

/// A functional interface like {@link Predicate} that declares a {@link Throwable}.
/// <p>TODO for 4.0: Move to org.apache.commons.lang3.function.</p>
/// @param <I> Predicate type 1.
/// @param <T> Thrown exception.
/// @deprecated Use {@link org.apache.commons.lang3.function.FailablePredicate}.
pub trait FailablePredicate<I, T: java::lang::Throwable> {
	/// Tests the predicate.
	/// @param object the object to test the predicate on
	/// @return the predicate's evaluation
	/// @throws T if the predicate fails
	fn test(&self, object: I) -> bool;
}

/// A functional interface like {@link Runnable} that declares a {@link Throwable}.
/// <p>TODO for 4.0: Move to org.apache.commons.lang3.function.</p>
/// @param <T> Thrown exception.
/// @deprecated Use {@link org.apache.commons.lang3.function.FailableRunnable}.
pub trait FailableRunnable<T: java::lang::Throwable> {
	/// Runs the function.
	/// @throws T Thrown when the function fails.
	fn run(&self) /* thrown(T) */;
}

/// A functional interface like {@link Supplier} that declares a {@link Throwable}.
/// <p>TODO for 4.0: Move to org.apache.commons.lang3.function.</p>
/// @param <R> Return type.
/// @param <T> Thrown exception.
/// @deprecated Use {@link org.apache.commons.lang3.function.FailableSupplier}.
pub trait FailableSupplier<R, T: java::lang::Throwable> {
	/// Supplies an object
	/// @return a result
	/// @throws T if the supplier fails
	fn get(&self) -> R;
}