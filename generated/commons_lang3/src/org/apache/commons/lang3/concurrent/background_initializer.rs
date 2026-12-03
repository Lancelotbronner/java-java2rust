use java::util::concurrent::Callable;
use java::util::concurrent::CancellationException;
use java::util::concurrent::ExecutionException;
use java::util::concurrent::ExecutorService;
use java::util::concurrent::Executors;
use java::util::concurrent::Future;
use crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer;
use crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier;

/// A class that allows complex initialization operations in a background task.
/// <p>
/// Applications often have to do some expensive initialization steps when they
/// are started, e.g. constructing a connection to a database, reading a
/// configuration file, etc. Doing these things in parallel can enhance
/// performance as the CPU load can be improved. However, when access to the
/// resources initialized in a background thread is actually required,
/// synchronization has to be performed to ensure that their initialization is
/// complete.
/// </p>
/// <p>
/// This abstract base class provides support for this use case. A concrete
/// subclass must implement the {@link #initialize()} method. Here an arbitrary
/// initialization can be implemented, and a result object can be returned. With
/// this method in place the basic usage of this class is as follows (where
/// {@code MyBackgroundInitializer} is a concrete subclass):
/// </p>
/// <pre>
/// MyBackgroundInitializer initializer = new MyBackgroundInitializer();
/// initializer.start();
/// // Now do some other things. Initialization runs in a parallel thread
/// ...
/// // Wait for the end of initialization and access the result object
/// Object result = initializer.get();
/// </pre>
/// <p>
/// After the construction of a {@link BackgroundInitializer} object its
/// {@link #start()} method has to be called. This starts the background
/// processing. The application can now continue to do other things. When it
/// needs access to the object produced by the {@link BackgroundInitializer} it
/// calls its {@link #get()} method. If initialization is already complete,
/// {@link #get()} returns the result object immediately. Otherwise it blocks
/// until the result object is fully constructed.
/// </p>
/// <p>
/// {@link BackgroundInitializer} is a thin wrapper around a {@link Future}
/// object and uses an {@link ExecutorService} for running the background
/// initialization task. It is possible to pass in an {@link ExecutorService} at
/// construction time or set one using {@code setExternalExecutor()} before
/// {@code start()} was called. Then this object is used to spawn the background
/// task. If no {@link ExecutorService} has been provided, {@code
/// BackgroundInitializer} creates a temporary {@link ExecutorService} and
/// destroys it when initialization is complete.
/// </p>
/// <p>
/// The methods provided by {@link BackgroundInitializer} provide for minimal
/// interaction with the wrapped {@link Future} object. It is also possible to
/// obtain the {@link Future} object directly. Then the enhanced functionality
/// offered by {@link Future} can be used, e.g. to check whether the background
/// operation is complete or to cancel the operation.
/// </p>
/// @param <T> the type of the object managed by this initializer class
/// @since 3.0
pub trait BackgroundInitializer: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer {
	/// The external executor service for executing tasks.
	/// A reference to the executor service that is actually used.
	/// Stores the handle to the background task.
	/// Creates the {@link ExecutorService} to be used. This method is called if
	/// no {@link ExecutorService} was provided at construction time.
	/// @return the {@link ExecutorService} to be used.
	fn create_executor(&self) -> java::util::concurrent::ExecutorService;
	/// Creates a task for the background initialization. The {@link Callable}
	/// object returned by this method is passed to the {@link ExecutorService}.
	/// This implementation returns a task that invokes the {@link #initialize()}
	/// method. If a temporary {@link ExecutorService} is used, it is destroyed
	/// at the end of the task.
	/// @param execDestroy the {@link ExecutorService} to be destroyed by the
	/// task.
	/// @return a task for the background initialization.
	fn create_task(&self, exec_destroy: &java::util::concurrent::ExecutorService) -> java::util::concurrent::Callable;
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
	fn get(&self) -> T;
	/// Gets the {@link ExecutorService} that is actually used for executing
	/// the background task. This method can be called after {@link #start()}
	/// (before {@code start()} it returns <strong>null</strong>). If an external executor
	/// was set, this is also the active executor. Otherwise this method returns
	/// the temporary executor that was created by this object.
	/// @return the {@link ExecutorService} for executing the background task.
	fn get_active_executor(&self) -> java::util::concurrent::ExecutorService;
	/// Gets the external {@link ExecutorService} to be used by this class.
	/// @return the {@link ExecutorService}.
	fn get_external_executor(&self) -> java::util::concurrent::ExecutorService;
	/// Gets the {@link Future} object that was created when {@link #start()}
	/// was called. Therefore this method can only be called after {@code
	/// start()}.
	/// @return the {@link Future} object wrapped by this initializer.
	/// @throws IllegalStateException if {@link #start()} has not been called.
	fn get_future(&self) -> java::util::concurrent::Future;
	/// Gets the number of background tasks to be created for this
	/// initializer. This information is evaluated when a temporary {@code
	/// ExecutorService} is created. This base implementation returns 1. Derived
	/// classes that do more complex background processing can override it. This
	/// method is called from a synchronized block by the {@link #start()}
	/// method. Therefore overriding methods should be careful with obtaining
	/// other locks and return as fast as possible.
	/// @return the number of background tasks required by this initializer.
	fn get_task_count(&self) -> i32;
	/// Tests whether this {@link BackgroundInitializer} has already
	/// been started.
	/// @return a flag whether the {@link #start()} method has already been
	/// called.
	fn is_started(&self) -> bool;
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
	fn set_external_executor(&mut self, external_executor: &java::util::concurrent::ExecutorService) /* thrown(java.lang.IllegalStateException) */;
	/// Starts the background initialization. With this method the initializer
	/// becomes active and invokes the {@link #initialize()} method in a
	/// background task. A {@link BackgroundInitializer} can be started exactly
	/// once. The return value of this method determines whether the start was
	/// successful: only the first invocation of this method returns <strong>true</strong>,
	/// following invocations will return <strong>false</strong>.
	/// @return a flag whether the initializer could be started successfully.
	fn start(&mut self) -> bool;
}

pub struct BackgroundInitializer<T> {
	base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer,
	external_executor: java::util::concurrent::ExecutorService,
	executor: java::util::concurrent::ExecutorService,
	future: java::util::concurrent::Future,
}

impl crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer for BackgroundInitializer {
	/// Calls the closer with the manager object.
	/// @throws ConcurrentException Thrown by the closer.
	/// @since 3.14.0
	fn close(&self) /* thrown(java.lang.Throwable | org.apache.commons.lang3.concurrent.ConcurrentException) */ {
		if self.is_initialized() {
			let r0 = 'try0: {
				if let Err(e) = self.base.closer.accept(&match self.get() {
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
	/// Creates and initializes the object managed by this {@code
	/// ConcurrentInitializer}. This method is called by {@link #get()} when the object is accessed for the first time. An implementation can focus on the
	/// creation of the object. No synchronization is needed, as this is already handled by {@code get()}.
	/// <p>
	/// Subclasses and clients that do not provide an initializer are expected to implement this method.
	/// </p>
	/// @return the managed data object.
	/// @throws E if an error occurs during object creation.
	fn initialize(&self) -> T {
		let r0 = 'try0: {
			return match self.base.initializer.get() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<Exception>(e) => {
				// Do this first so we don't pass a RuntimeException or Error into an exception constructor
				match ExceptionUtils::throw_unchecked(e) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				// Depending on the subclass of AbstractConcurrentInitializer E can be Exception or ConcurrentException
				// if E is Exception the if statement below will always be true, and the new Exception object created
				// in getTypedException will never be thrown. If E is ConcurrentException and the if statement is false
				// we throw the ConcurrentException returned from getTypedException, which wraps the original exception.
				/* final */ let typed_exception: E = self.get_typed_exception(e);
				if typed_exception.getClass().isAssignableFrom(&e.getClass()) {
					break 'try0 Err(e as E);
				}
				return Err(typed_exception);
			},
			Err(_) => (),
			Ok(_) => {
				return self.base.initializer.get()?;
			}
		}
	}
	/// Tests whether this instance is initialized. Once initialized, always returns true.
	/// If initialization failed then the failure will be cached and this will never return
	/// true.
	/// @return true if initialization completed successfully, otherwise false.
	/// @since 3.14.0
	fn is_initialized(&self) -> bool {
		if self.future == null || !self.future.isDone() {
			return false;
		}
		let r0 = 'try0: {
			self.future.get();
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

impl crate::org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer for BackgroundInitializer {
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
	fn get_active_executor(&self) -> java::util::concurrent::ExecutorService { self.executor }
	/// Gets the external {@link ExecutorService} to be used by this class.
	/// @return the {@link ExecutorService}.
	fn get_external_executor(&self) -> java::util::concurrent::ExecutorService { self.external_executor }
	/// Gets the {@link Future} object that was created when {@link #start()}
	/// was called. Therefore this method can only be called after {@code
	/// start()}.
	/// @return the {@link Future} object wrapped by this initializer.
	/// @throws IllegalStateException if {@link #start()} has not been called.
	fn get_future(&self) -> java::util::concurrent::Future {
		if self.future == null {
			return Err(IllegalStateException::new("start() must be called first!"));
		}
		return self.future;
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
	fn is_started(&self) -> bool { self.future != null }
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
		self.externalExecutor = external_executor;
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
			self.executor = self.get_external_executor();
			if self.executor == null {
				self.executor = temp_exec = self.create_executor();
			} else {
				temp_exec = null;
			}
			self.future = self.executor.submit(&self.create_task(temp_exec));
			return true;
		}
		return false;
	}
}

impl<T> BackgroundInitializer {
	/// Creates a new builder.
	/// @param <T> the type of object to build.
	/// @return a new builder.
	/// @since 3.14.0
	pub fn builder<T>() -> crate::org::apache::commons::lang3::concurrent::background_initializer::Builder {
		return Builder::new();
	}

	fn new() -> crate::org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer {
		let mut self_ = BackgroundInitializer::new(null);
		self_
	}

	fn new(exec: &java::util::concurrent::ExecutorService) /* thrown(java.lang.IllegalStateException) */ -> crate::org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer {
		let mut self_ = BackgroundInitializer {
			base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer::new(),
			external_executor: null,
			executor: null,
			future: null,
		};

		self_.set_external_executor(exec)?;
		self_
	}

	fn new(initializer: &crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier, closer: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer, exec: &java::util::concurrent::ExecutorService) /* thrown(java.lang.IllegalStateException) */ -> crate::org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer {
		let mut self_ = BackgroundInitializer {
			base: AbstractConcurrentInitializer::new(initializer, closer),
			external_executor: null,
			executor: null,
			future: null,
		};

		self_.set_external_executor(exec)?;
		self_
	}
}

impl<T> crate::org::apache::commons::lang3::concurrent::concurrent_initializer::ConcurrentInitializer for BackgroundInitializer<T> {}

impl<T> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for BackgroundInitializer<T> {}

/// Builds a new instance.
/// @param <T> The type of results supplied by this builder.
/// @param <I> The type of the initializer managed by this builder.
/// @since 3.14.0
pub struct Builder<I, T> {
	base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractBuilder,
	external_executor: java::util::concurrent::ExecutorService,
}

impl<I, T> Builder {
	pub fn new() -> crate::org::apache::commons::lang3::concurrent::background_initializer::Builder {
		let mut self_ = Builder {
			base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractBuilder::new(),
			external_executor: null,
		};
	// empty
		self_
	}

	pub fn get(&self) -> I {
		return BackgroundInitializer::new(&self.get_initializer(), &self.get_closer(), self.external_executor) as I;
	}

	/// Sets the external executor service for executing tasks. null is a permitted value.
	/// @see org.apache.commons.lang3.concurrent.BackgroundInitializer#setExternalExecutor(ExecutorService)
	/// @param externalExecutor the {@link ExecutorService} to be used.
	/// @return {@code this} instance.
	pub fn set_external_executor(&mut self, external_executor: &java::util::concurrent::ExecutorService) -> crate::org::apache::commons::lang3::concurrent::background_initializer::Builder {
		self.externalExecutor = external_executor;
		return self.as_this();
	}
}

impl<I, T> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for Builder<I, T> {}

struct InitializationTask {
	exec_finally: java::util::concurrent::ExecutorService,
}

impl InitializationTask {
	fn new(exec: &java::util::concurrent::ExecutorService) -> crate::org::apache::commons::lang3::concurrent::background_initializer::InitializationTask {
		let mut self_ = InitializationTask {
			exec_finally: null,
		};

		self_.exec_finally = exec;
		self_
	}

	/// Initiates initialization and returns the result.
	/// @return the result object
	/// @throws Exception if an error occurs
	pub fn call(&self) -> T {
		let r0 = 'try0: {
			return match self.initialize() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) => (),
			Ok(_) => {
				return match self.initialize() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			}
		}
		if self.exec_finally != null {
			self.exec_finally.shutdown();
		}

	}
}

impl java::util::concurrent::Callable for InitializationTask {}