use java::util::concurrent::CancellationException;
use java::util::concurrent::ConcurrentHashMap;
use java::util::concurrent::ConcurrentMap;
use java::util::concurrent::ExecutionException;
use java::util::concurrent::Future;
use java::util::function::Function;
use crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils;

/// Definition of an interface for a wrapper around a calculation that takes a single parameter and returns a result. The
/// results for the calculation will be cached for future requests.
/// <p>
/// This is not a fully functional cache, there is no way of limiting or removing results once they have been generated.
/// However, it is possible to get the implementation to regenerate the result for a given parameter, if an error was
/// thrown during the previous calculation, by setting the option during the construction of the class. If this is not
/// set the class will return the cached exception.
/// </p>
/// <p>
/// Thanks go to Brian Goetz, Tim Peierls and the members of JCP JSR-166 Expert Group for coming up with the
/// original implementation of the class. It was also published within Java Concurrency in Practice as a sample.
/// </p>
/// @param <I> the type of the input to the calculation
/// @param <O> the type of the output of the calculation
/// @since 3.6
pub struct Memoizer<I, O> {
	cache: java::util::concurrent::ConcurrentMap = ConcurrentHashMap::new(),
	mapping_function: java::util::function::Function,
	recalculate: bool,
}

impl<I, O> Memoizer {
	pub fn new(computable: &crate::org::apache::commons::lang3::concurrent::computable::Computable) -> crate::org::apache::commons::lang3::concurrent::memoizer::Memoizer {
		let mut self_ = Memoizer::new(computable, false);
		self_
	}

	pub fn new(computable: &crate::org::apache::commons::lang3::concurrent::computable::Computable, recalculate: bool) /* thrown(java.lang.InterruptedException) */ -> crate::org::apache::commons::lang3::concurrent::memoizer::Memoizer {
		let mut self_ = Memoizer {
			mapping_function: null,
			recalculate: false,
			..
		};

		self_.recalculate = recalculate;
		self_.mappingFunction = |k| FutureTasks::run(|| computable.compute(k)?);
		self_
	}

	pub fn new(function: &java::util::function::Function) -> crate::org::apache::commons::lang3::concurrent::memoizer::Memoizer {
		let mut self_ = Memoizer::new(function, false);
		self_
	}

	pub fn new(function: &java::util::function::Function, recalculate: bool) -> crate::org::apache::commons::lang3::concurrent::memoizer::Memoizer {
		let mut self_ = Memoizer {
			mapping_function: null,
			recalculate: false,
			..
		};

		self_.recalculate = recalculate;
		self_.mappingFunction = |k| FutureTasks::run(|| function.apply(k));
		self_
	}

	/// This method will return the result of the calculation and cache it, if it has not previously been calculated.
	/// <p>
	/// This cache will also cache exceptions that occur during the computation if the {@code recalculate} parameter in the
	/// constructor was set to {@code false}, or not set. Otherwise, if an exception happened on the previous calculation,
	/// the method will attempt again to generate a value.
	/// </p>
	/// @param arg the argument for the calculation
	/// @return the result of the calculation
	/// @throws InterruptedException thrown if the calculation is interrupted
	pub fn compute(&self, arg: I) -> O {
		while true {
			/* final */ let future: Future = self.cache.computeIfAbsent(arg, self.mapping_function);
			let r0 = 'try0: {
				return future.get();
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<CancellationException>(e) => {
					self.cache.remove(arg, future);
				},
				Err(e) if java::lang::instance_of::<ExecutionException>(e) => {
					if self.recalculate {
						self.cache.remove(arg, future);
					}
					break 'try0 Err(self.launder_exception(&e.getCause())?);
				},
				Err(_) => (),
				Ok(_) => {
					return future.get();
				}
			}
		}
	}

	/// This method launders a Throwable to either a RuntimeException, Error or any other Exception wrapped in an
	/// IllegalStateException.
	/// @param throwable the throwable to laundered
	/// @return a RuntimeException, Error or an IllegalStateException
	fn launder_exception(&self, throwable: &java::lang::Throwable) -> java::lang::RuntimeException {
		return Err(IllegalStateException::new("Unchecked exception", &ExceptionUtils::throw_unchecked(throwable)?));
	}
}

impl<I, O> crate::org::apache::commons::lang3::concurrent::computable::Computable for Memoizer<I, O> {}