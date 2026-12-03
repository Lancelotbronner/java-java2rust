use java::util::Objects;
use java::util::concurrent::Callable;
use java::util::concurrent::ExecutorService;

/// A specialized {@link BackgroundInitializer} implementation that wraps a
/// {@link Callable} object.
/// <p>
/// An instance of this class is initialized with a {@link Callable} object when
/// it is constructed. The implementation of the {@link #initialize()} method
/// defined in the super class delegates to this {@link Callable} so that the
/// {@link Callable} is executed in the background thread.
/// </p>
/// <p>
/// The {@link java.util.concurrent.Callable} interface is a standard mechanism
/// of the JDK to define tasks to be executed by another thread. The {@code
/// CallableBackgroundInitializer} class allows combining this standard interface
/// with the background initializer API.
/// </p>
/// <p>
/// Usage of this class is very similar to the default usage pattern of the
/// {@link BackgroundInitializer} class: Just create an instance and provide the
/// {@link Callable} object to be executed, then call the initializer's
/// {@link #start()} method. This causes the {@link Callable} to be executed in
/// another thread. When the results of the {@link Callable} are needed the
/// initializer's {@link #get()} method can be called (which may block until
/// background execution is complete). The following code fragment shows a
/// typical usage example:
/// </p>
/// <pre>{@code
/// // a Callable that performs a complex computation
/// Callable<Integer> computationCallable = new MyComputationCallable();
/// // setup the background initializer
/// CallableBackgroundInitializer<Integer> initializer =
/// new CallableBackgroundInitializer(computationCallable);
/// initializer.start();
/// // Now do some other things. Initialization runs in a parallel thread
/// ...
/// // Wait for the end of initialization and access the result
/// Integer result = initializer.get();
/// }
/// </pre>
/// @param <T> the type of the object managed by this initializer class
/// @since 3.0
pub trait CallableBackgroundInitializer: crate::org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer {
	/// Tests the passed in {@link Callable} and throws an exception if it is undefined.
	/// @param callable the object to check.
	/// @throws IllegalArgumentException if the {@link Callable} is <strong>null</strong>.
	fn check_callable(&self, callable: &java::util::concurrent::Callable);
}

pub struct CallableBackgroundInitializer<T> {
	base: crate::org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer,
	callable: java::util::concurrent::Callable,
}

impl crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer for CallableBackgroundInitializer {
	/// Calls the closer with the manager object.
	/// @throws ConcurrentException Thrown by the closer.
	/// @since 3.14.0
	fn close(&self) /* thrown(java.lang.Throwable | org.apache.commons.lang3.concurrent.ConcurrentException) */ {
		if self.is_initialized() {
			let r0 = 'try0: {
				if let Err(e) = self.base.base.closer.accept(&match self.get() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}) {
					return Err(e);
				};
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<Exception>(e) => {
					// ConcurrentException
					break 'try0 Err(ConcurrentException::new(&ExceptionUtils::throw_unchecked(e)?));
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
	}
	/// {@inheritDoc}
	fn get_typed_exception(&self, e: &java::lang::Exception) -> java::lang::Exception { Exception::new(e) }
	/// Performs initialization in a background thread. This implementation delegates to the {@link Callable} passed at construction time of this object.
	/// @return the result of the initialization.
	/// @throws Exception if an error occurs.
	fn initialize(&self) -> T { self.callable.call() }
	/// Tests whether this instance is initialized. Once initialized, always returns true.
	/// If initialization failed then the failure will be cached and this will never return
	/// true.
	/// @return true if initialization completed successfully, otherwise false.
	/// @since 3.14.0
	fn is_initialized(&self) -> bool {
		if self.base.future == null || !self.base.future.isDone() {
			return false;
		}
		let r0 = 'try0: {
			self.base.future.get();
			return true;
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<CancellationException>(e) || java::lang::instance_of::<ExecutionException>(e) || java::lang::instance_of::<InterruptedException>(e) => {
				return false;
			},
			Err(_) => {
				return false;
			},
			Ok(_) => {
				return true;
			}
		}
	}
}

impl crate::org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer for CallableBackgroundInitializer {
	/// The external executor service for executing tasks.
	/// A reference to the executor service that is actually used.
	/// Stores the handle to the background task.
	/// Creates the {@link ExecutorService} to be used. This method is called if
	/// no {@link ExecutorService} was provided at construction time.
	/// @return the {@link ExecutorService} to be used.
	fn create_executor(&self) -> java::util::concurrent::ExecutorService { Executors::newFixedThreadPool(&self.get_task_count()) }
	/// Creates a task for the background initialization. The {@link Callable}
	/// object returned by this method is passed to the {@link ExecutorService}.
	/// This implementation returns a task that invokes the {@link #initialize()}
	/// method. If a temporary {@link ExecutorService} is used, it is destroyed
	/// at the end of the task.
	/// @param execDestroy the {@link ExecutorService} to be destroyed by the
	/// task.
	/// @return a task for the background initialization.
	fn create_task(&self, exec_destroy: &java::util::concurrent::ExecutorService) -> java::util::concurrent::Callable { InitializationTask::new(exec_destroy) }
	/// Gets the result of the background initialization. This method blocks
	/// until initialization is complete. If the background processing caused a
	/// runtime exception, it is directly thrown by this method. Checked
	/// exceptions, including {@link InterruptedException} are wrapped in a
	/// {@link ConcurrentException}. Calling this method before {@link #start()}
	/// was called causes an {@link IllegalStateException} exception to be
	/// thrown.
	/// @return the object produced by this initializer.
	/// @throws ConcurrentException if a checked exception occurred during
	/// background processing.
	/// @throws IllegalStateException if {@link #start()} has not been called.
	fn get(&self) -> T {
		let r0 = 'try0: {
			return match self.get_future() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			}.get();
			break 'try0 Ok(());
		};
		match r0 {
			Err(execex) if java::lang::instance_of::<ExecutionException>(execex) => {
				if let Err(e) = ConcurrentUtils::handle_cause(execex) {
					return Err(e);
				};
				// should not be reached
				unimplemented!();
			},
			Err(iex) if java::lang::instance_of::<InterruptedException>(iex) => {
				// reset interrupted state
				Thread::currentThread().interrupt();
				break 'try0 Err(ConcurrentException::new(iex));
			},
			Err(_) => (),
			Ok(_) => {
				return self.get_future()?.get();
			}
		}
	}
	/// Gets the {@link ExecutorService} that is actually used for executing
	/// the background task. This method can be called after {@link #start()}
	/// (before {@code start()} it returns <strong>null</strong>). If an external executor
	/// was set, this is also the active executor. Otherwise this method returns
	/// the temporary executor that was created by this object.
	/// @return the {@link ExecutorService} for executing the background task.
	fn get_active_executor(&self) -> java::util::concurrent::ExecutorService { self.base.executor }
	/// Gets the external {@link ExecutorService} to be used by this class.
	/// @return the {@link ExecutorService}.
	fn get_external_executor(&self) -> java::util::concurrent::ExecutorService { self.base.external_executor }
	/// Gets the {@link Future} object that was created when {@link #start()}
	/// was called. Therefore this method can only be called after {@code
	/// start()}.
	/// @return the {@link Future} object wrapped by this initializer.
	/// @throws IllegalStateException if {@link #start()} has not been called.
	fn get_future(&self) -> java::util::concurrent::Future {
		if self.base.future == null {
			return Err(IllegalStateException::new("start() must be called first!"));
		}
		return self.base.future;
	}
	/// Gets the number of background tasks to be created for this
	/// initializer. This information is evaluated when a temporary {@code
	/// ExecutorService} is created. This base implementation returns 1. Derived
	/// classes that do more complex background processing can override it. This
	/// method is called from a synchronized block by the {@link #start()}
	/// method. Therefore overriding methods should be careful with obtaining
	/// other locks and return as fast as possible.
	/// @return the number of background tasks required by this initializer.
	fn get_task_count(&self) -> i32 { 1 }
	/// Tests whether this {@link BackgroundInitializer} has already
	/// been started.
	/// @return a flag whether the {@link #start()} method has already been
	/// called.
	fn is_started(&self) -> bool { self.base.future != null }
	/// Sets an {@link ExecutorService} to be used by this class. The {@code
	/// ExecutorService} passed to this method is used for executing the
	/// background task. Thus it is possible to re-use an already existing
	/// {@link ExecutorService} or to use a specially configured one. If no
	/// {@link ExecutorService} is set, this instance creates a temporary one and
	/// destroys it after background initialization is complete. Note that this
	/// method must be called before {@link #start()}; otherwise an exception is
	/// thrown.
	/// @param externalExecutor the {@link ExecutorService} to be used.
	/// @throws IllegalStateException if this initializer has already been
	/// started.
	fn set_external_executor(&mut self, external_executor: &java::util::concurrent::ExecutorService) /* thrown(java.lang.IllegalStateException) */ {
		if self.is_started() {
			return Err(IllegalStateException::new("Cannot set ExecutorService after start()!"));
		}
		self.base.externalExecutor = external_executor;
	}
	/// Starts the background initialization. With this method the initializer
	/// becomes active and invokes the {@link #initialize()} method in a
	/// background task. A {@link BackgroundInitializer} can be started exactly
	/// once. The return value of this method determines whether the start was
	/// successful: only the first invocation of this method returns <strong>true</strong>,
	/// following invocations will return <strong>false</strong>.
	/// @return a flag whether the initializer could be started successfully.
	fn start(&mut self) -> bool {
		// Not yet started?
		if !self.is_started() {
			// Determine the executor to use and whether a temporary one has to be created.
			/* final */ let mut temp_exec: ExecutorService;
			self.base.executor = self.get_external_executor();
			if self.base.executor == null {
				self.base.executor = temp_exec = self.create_executor();
			} else {
				temp_exec = null;
			}
			self.base.future = self.base.executor.submit(&self.create_task(temp_exec));
			return true;
		}
		return false;
	}
}

impl crate::org::apache::commons::lang3::concurrent::callable_background_initializer::CallableBackgroundInitializer for CallableBackgroundInitializer {
	/// Tests the passed in {@link Callable} and throws an exception if it is undefined.
	/// @param callable the object to check.
	/// @throws IllegalArgumentException if the {@link Callable} is <strong>null</strong>.
	fn check_callable(&self, callable: &java::util::concurrent::Callable) { Objects::requireNonNull(callable, "callable") }
}

impl<T> CallableBackgroundInitializer {
	pub fn new(call: &java::util::concurrent::Callable) -> crate::org::apache::commons::lang3::concurrent::callable_background_initializer::CallableBackgroundInitializer {
		let mut self_ = CallableBackgroundInitializer {
			base: crate::org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer::new(),
			callable: null,
		};

		self_.check_callable(call);
		self_.callable = call;
		self_
	}

	pub fn new(call: &java::util::concurrent::Callable, exec: &java::util::concurrent::ExecutorService) -> crate::org::apache::commons::lang3::concurrent::callable_background_initializer::CallableBackgroundInitializer {
		let mut self_ = CallableBackgroundInitializer {
			base: BackgroundInitializer::new(exec),
			callable: null,
		};

		self_.check_callable(call);
		self_.callable = call;
		self_
	}
}

impl<T> crate::org::apache::commons::lang3::concurrent::concurrent_initializer::ConcurrentInitializer for CallableBackgroundInitializer<T> {}

impl<T> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for CallableBackgroundInitializer<T> {}