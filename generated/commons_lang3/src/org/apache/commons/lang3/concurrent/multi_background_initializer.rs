use java::util::Collections;
use java::util::HashMap;
use java::util::Map;
use java::util::NoSuchElementException;
use java::util::Objects;
use java::util::Set;
use java::util::concurrent::ExecutorService;

/// A specialized {@link BackgroundInitializer} implementation that can deal with
/// multiple background initialization tasks.
/// <p>
/// This class has a similar purpose as {@link BackgroundInitializer}. However,
/// it is not limited to a single background initialization task. Rather it
/// manages an arbitrary number of {@link BackgroundInitializer} objects,
/// executes them, and waits until they are completely initialized. This is
/// useful for applications that have to perform multiple initialization tasks
/// that can run in parallel (i.e. that do not depend on each other). This class
/// takes care about the management of an {@link ExecutorService} and shares it
/// with the {@link BackgroundInitializer} objects it is responsible for; so the
/// using application need not bother with these details.
/// </p>
/// <p>
/// The typical usage scenario for {@link MultiBackgroundInitializer} is as
/// follows:
/// </p>
/// <ul>
/// <li>Create a new instance of the class. Optionally pass in a pre-configured
/// {@link ExecutorService}. Alternatively {@link MultiBackgroundInitializer} can
/// create a temporary {@link ExecutorService} and delete it after initialization
/// is complete.</li>
/// <li>Create specialized {@link BackgroundInitializer} objects for the
/// initialization tasks to be performed and add them to the {@code
/// MultiBackgroundInitializer} using the
/// {@link #addInitializer(String, BackgroundInitializer)} method.</li>
/// <li>After all initializers have been added, call the {@link #start()} method.
/// </li>
/// <li>When access to the result objects produced by the {@code
/// BackgroundInitializer} objects is needed call the {@link #get()} method. The
/// object returned here provides access to all result objects created during
/// initialization. It also stores information about exceptions that have
/// occurred.</li>
/// </ul>
/// <p>
/// {@link MultiBackgroundInitializer} starts a special controller task that
/// starts all {@link BackgroundInitializer} objects added to the instance.
/// Before the an initializer is started it is checked whether this initializer
/// already has an {@link ExecutorService} set. If this is the case, this {@code
/// ExecutorService} is used for running the background task. Otherwise the
/// current {@link ExecutorService} of this {@link MultiBackgroundInitializer} is
/// shared with the initializer.
/// </p>
/// <p>
/// The easiest way of using this class is to let it deal with the management of
/// an {@link ExecutorService} itself: If no external {@link ExecutorService} is
/// provided, the class creates a temporary {@link ExecutorService} (that is
/// capable of executing all background tasks in parallel) and destroys it at the
/// end of background processing.
/// </p>
/// <p>
/// Alternatively an external {@link ExecutorService} can be provided - either at
/// construction time or later by calling the
/// {@link #setExternalExecutor(ExecutorService)} method. In this case all
/// background tasks are scheduled at this external {@link ExecutorService}.
/// <strong>Important note:</strong> When using an external {@code
/// ExecutorService} be sure that the number of threads managed by the service is
/// large enough. Otherwise a deadlock can happen! This is the case in the
/// following scenario: {@link MultiBackgroundInitializer} starts a task that
/// starts all registered {@link BackgroundInitializer} objects and waits for
/// their completion. If for instance a single threaded {@link ExecutorService}
/// is used, none of the background tasks can be executed, and the task created
/// by {@link MultiBackgroundInitializer} waits forever.
/// </p>
/// @since 3.0
pub trait MultiBackgroundInitializer: org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer {
	/// Adds a new {@link BackgroundInitializer} to this object. When this {@link MultiBackgroundInitializer} is started, the given initializer will be
	/// processed. This method must not be called after {@link #start()} has been invoked.
	/// @param name                  the name of the initializer (must not be <strong>null</strong>).
	/// @param backgroundInitializer the {@link BackgroundInitializer} to add (must not be <strong>null</strong>).
	/// @throws NullPointerException  if either {@code name} or {@code backgroundInitializer} is {@code null}.
	/// @throws IllegalStateException if {@code start()} has already been called.
	fn add_initializer(&self, name: String, background_initializer: &org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer) /* thrown(java.lang.IllegalStateException) */;
}

pub struct MultiBackgroundInitializer {
	closer: org::apache::commons::lang3::function::failable_consumer::FailableConsumer,
	initializer: org::apache::commons::lang3::function::failable_supplier::FailableSupplier,
	external_executor: /* Java */ java::util::concurrent::ExecutorService /**/,
	executor: /* Java */ java::util::concurrent::ExecutorService /**/,
	future: /* Java */ java::util::concurrent::Future /**/,
	child_initializers: HashMap<String, org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer>,
}

impl org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer for MultiBackgroundInitializer {
	/// Calls the closer of all child {@code BackgroundInitializer} objects.
	/// @throws ConcurrentException throws an ConcurrentException that will have all other exceptions as suppressed exceptions. ConcurrentException thrown by
	/// children will be unwrapped.
	/// @since 3.14.0
	fn close(&self) /* thrown(java.lang.Throwable | org.apache.commons.lang3.concurrent.ConcurrentException) */ {
		let mut exception: ConcurrentException = null;
		for /* final */ child in self.child_initializers.values() {
			let r0 = 'try0: {
				if let Err(e) = child.close() {
					return Err(e);
				};
				break 'try0 Ok(());
			};
			match r0 {
				Err(e @ Exception) => {
					if exception == null {
						exception = ConcurrentException::new();
					}
					if e instanceof ConcurrentException {
						// Because ConcurrentException is only created by classes in this package
						// we can safely unwrap it.
						exception.addSuppressed(&e.getCause());
					} else {
						exception.addSuppressed(e);
					}
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		if exception != null {
			break 'try0 Err(exception);
		}
	}
	/// {@inheritDoc}
	fn get_typed_exception(&self, e: &/* Java */ java::lang::Exception /**/) -> /* Java */ java::lang::Exception /**/ { Exception::new(e) }
	/// Creates the results object. This implementation starts all child {@code
	/// BackgroundInitializer} objects. Then it collects their results and
	/// creates a {@link MultiBackgroundInitializerResults} object with this
	/// data. If a child initializer throws a checked exceptions, it is added to
	/// the results object. Unchecked exceptions are propagated.
	/// @return the results object.
	/// @throws Exception if an error occurs.
	fn initialize(&self) -> org::apache::commons::lang3::concurrent::multi_background_initializer::MultiBackgroundInitializerResults {
		/* final */ let mut inits: HashMap<String, BackgroundInitializer<?>>;
		synchronized (self) {
			// create a snapshot to operate on
			inits = HashMap::new(self.child_initializers);
		}
		// start the child initializers
		/* final */ let exec: ExecutorService = self.get_active_executor();
		inits.values().forEach(|bi| {
			if bi.get_external_executor() == null {
				// share the executor service if necessary
				bi.set_external_executor(exec);
			}
			bi.start();
		});
		// collect the results
		/* final */ let results: HashMap<String, ()> = HashMap::new();
		/* final */ let excepts: HashMap<String, ConcurrentException> = HashMap::new();
		inits.forEach(|k, v| {
			let r0 = 'try0: {
				results.put(k, &match v.get() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				});
				break 'try0 Ok(());
			};
			match r0 {
				Err(e @ ConcurrentException) => {
					excepts.put(k, cex);
				},
				Err(_) => (),
				Ok(_) => (),
			}
		});
		return MultiBackgroundInitializerResults::new(inits, results, excepts);
	}
	/// Tests whether this all child {@code BackgroundInitializer} objects are initialized. Once initialized, always returns true.
	/// @return Whether all child {@code BackgroundInitializer} objects instance are initialized. Once initialized, always returns true. If there are no child
	/// {@code BackgroundInitializer} objects return false.
	/// @since 3.14.0
	fn is_initialized(&self) -> bool {
		if self.child_initializers.isEmpty() {
			return false;
		}
		return self.child_initializers.values().stream().allMatch(BackgroundInitializer::isInitialized);
	}
}

impl org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer for MultiBackgroundInitializer {
	/// The external executor service for executing tasks.
	/// A reference to the executor service that is actually used.
	/// Stores the handle to the background task.
	/// Creates the {@link ExecutorService} to be used. This method is called if
	/// no {@link ExecutorService} was provided at construction time.
	/// @return the {@link ExecutorService} to be used.
	fn create_executor(&self) -> /* Java */ java::util::concurrent::ExecutorService /**/ { Executors::newFixedThreadPool(&self.get_task_count()) }
	/// Creates a task for the background initialization. The {@link Callable}
	/// object returned by this method is passed to the {@link ExecutorService}.
	/// This implementation returns a task that invokes the {@link #initialize()}
	/// method. If a temporary {@link ExecutorService} is used, it is destroyed
	/// at the end of the task.
	/// @param execDestroy the {@link ExecutorService} to be destroyed by the
	/// task.
	/// @return a task for the background initialization.
	fn create_task(&self, exec_destroy: &/* Java */ java::util::concurrent::ExecutorService /**/) -> /* Java */ java::util::concurrent::Callable /**/ { InitializationTask::new(exec_destroy) }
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
			Err(e @ ExecutionException) => {
				if let Err(e) = ConcurrentUtils::handle_cause(execex) {
					return Err(e);
				};
				// should not be reached
				unimplemented!();
			},
			Err(e @ InterruptedException) => {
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
	fn get_active_executor(&self) -> /* Java */ java::util::concurrent::ExecutorService /**/ { self.executor }
	/// Gets the external {@link ExecutorService} to be used by this class.
	/// @return the {@link ExecutorService}.
	fn get_external_executor(&self) -> /* Java */ java::util::concurrent::ExecutorService /**/ { self.external_executor }
	/// Gets the {@link Future} object that was created when {@link #start()}
	/// was called. Therefore this method can only be called after {@code
	/// start()}.
	/// @return the {@link Future} object wrapped by this initializer.
	/// @throws IllegalStateException if {@link #start()} has not been called.
	fn get_future(&self) -> /* Java */ java::util::concurrent::Future /**/ {
		if self.future == null {
			return Err(IllegalStateException::new("start() must be called first!"));
		}
		return self.future;
	}
	/// Gets the number of tasks needed for executing all child {@code
	/// BackgroundInitializer} objects in parallel. This implementation sums up
	/// the required tasks for all child initializers (which is necessary if one
	/// of the child initializers is itself a {@link MultiBackgroundInitializer}
	/// ). Then it adds 1 for the control task that waits for the completion of
	/// the children.
	/// @return the number of tasks required for background processing.
	fn get_task_count(&self) -> i32 { 1 + self.child_initializers.values().stream().mapToInt(BackgroundInitializer::getTaskCount).sum() }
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
	fn set_external_executor(&mut self, external_executor: &/* Java */ java::util::concurrent::ExecutorService /**/) /* thrown(java.lang.IllegalStateException) */ {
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

impl org::apache::commons::lang3::concurrent::multi_background_initializer::MultiBackgroundInitializer for MultiBackgroundInitializer {
	/// Adds a new {@link BackgroundInitializer} to this object. When this {@link MultiBackgroundInitializer} is started, the given initializer will be
	/// processed. This method must not be called after {@link #start()} has been invoked.
	/// @param name                  the name of the initializer (must not be <strong>null</strong>).
	/// @param backgroundInitializer the {@link BackgroundInitializer} to add (must not be <strong>null</strong>).
	/// @throws NullPointerException  if either {@code name} or {@code backgroundInitializer} is {@code null}.
	/// @throws IllegalStateException if {@code start()} has already been called.
	fn add_initializer(&self, name: String, background_initializer: &org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer) /* thrown(java.lang.IllegalStateException) */ {
		Objects::requireNonNull(name, "name");
		Objects::requireNonNull(background_initializer, "backgroundInitializer");
		synchronized (self) {
			if self.is_started() {
				return Err(IllegalStateException::new("addInitializer() must not be called after start()!"));
			}
			self.child_initializers.put(name, background_initializer);
		}
	}
}

impl MultiBackgroundInitializer {
	pub fn new() -> org::apache::commons::lang3::concurrent::multi_background_initializer::MultiBackgroundInitializer {}

	pub fn new(exec: &/* Java */ java::util::concurrent::ExecutorService /**/) -> org::apache::commons::lang3::concurrent::multi_background_initializer::MultiBackgroundInitializer {
		super(exec);
	}
}

impl org::apache::commons::lang3::concurrent::concurrent_initializer::ConcurrentInitializer for MultiBackgroundInitializer {}

impl org::apache::commons::lang3::function::failable_supplier::FailableSupplier for MultiBackgroundInitializer {}

/// A data class for storing the results of the background initialization
/// performed by {@link MultiBackgroundInitializer}. Objects of this inner
/// class are returned by {@link MultiBackgroundInitializer#initialize()}.
/// They allow access to all result objects produced by the
/// {@link BackgroundInitializer} objects managed by the owning instance. It
/// is also possible to retrieve status information about single
/// {@link BackgroundInitializer}s, i.e. whether they completed normally or
/// caused an exception.
pub struct MultiBackgroundInitializerResults {
	initializers: HashMap<String, org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer>,
	result_objects: HashMap<String, ()>,
	exceptions: HashMap<String, org::apache::commons::lang3::concurrent::concurrent_exception::ConcurrentException>,
}

impl MultiBackgroundInitializerResults {
	fn new(initializers: HashMap<String, org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer>, result_objects: HashMap<String, ()>, exceptions: HashMap<String, org::apache::commons::lang3::concurrent::concurrent_exception::ConcurrentException>) -> org::apache::commons::lang3::concurrent::multi_background_initializer::MultiBackgroundInitializerResults {
		self.initializers = initializers;
		self.resultObjects = result_objects;
		self.exceptions = exceptions;
	}

	/// Checks whether an initializer with the given name exists. If not,
	/// throws an exception. If it exists, the associated child initializer
	/// is returned.
	/// @param name the name to check.
	/// @return the initializer with this name.
	/// @throws NoSuchElementException if the name is unknown.
	fn check_name(&self, name: String) -> org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer {
		/* final */ let init: BackgroundInitializer<?> = self.initializers.get(name);
		if init == null {
			return Err(NoSuchElementException::new(format!("No child initializer with name {name}")));
		}
		return init;
	}

	/// Gets the {@link ConcurrentException} object that was thrown by the
	/// {@link BackgroundInitializer} with the given name. If this
	/// initializer did not throw an exception, the return value is
	/// <strong>null</strong>. If the name cannot be resolved, an exception is thrown.
	/// @param name the name of the {@link BackgroundInitializer}.
	/// @return the exception thrown by this initializer.
	/// @throws NoSuchElementException if the name cannot be resolved.
	pub fn get_exception(&self, name: String) -> org::apache::commons::lang3::concurrent::concurrent_exception::ConcurrentException {
		self.check_name(name)?;
		return self.exceptions.get(name);
	}

	/// Gets the {@link BackgroundInitializer} with the given name. If the
	/// name cannot be resolved, an exception is thrown.
	/// @param name the name of the {@link BackgroundInitializer}.
	/// @return the {@link BackgroundInitializer} with this name.
	/// @throws NoSuchElementException if the name cannot be resolved.
	pub fn get_initializer(&self, name: String) -> org::apache::commons::lang3::concurrent::background_initializer::BackgroundInitializer {
		return self.check_name(name)?;
	}

	/// Gets the result object produced by the {@code
	/// BackgroundInitializer} with the given name. This is the object returned by the initializer's {@code initialize()} method. If this
	/// {@link BackgroundInitializer} caused an exception, <strong>null</strong> is returned. If the name cannot be resolved, an exception is thrown.
	/// @param name the name of the {@link BackgroundInitializer}.
	/// @return the result object produced by this {@code BackgroundInitializer}.
	/// @throws NoSuchElementException if the name cannot be resolved.
	pub fn get_result_object(&self, name: String) -> () {
		self.check_name(name)?;
		return self.result_objects.get(name);
	}

	/// Returns a set with the names of all {@link BackgroundInitializer} objects managed by the {@link MultiBackgroundInitializer}.
	/// @return an (unmodifiable) set with the names of the managed {@code BackgroundInitializer} objects.
	pub fn initializer_names(&self) -> HashSet<String> {
		return Collections::unmodifiableSet(&self.initializers.keySet());
	}

	/// Tests whether the {@link BackgroundInitializer} with the
	/// given name caused an exception.
	/// @param name the name of the {@link BackgroundInitializer}.
	/// @return a flag whether this initializer caused an exception.
	/// @throws NoSuchElementException if the name cannot be resolved.
	pub fn is_exception(&self, name: String) -> bool {
		self.check_name(name)?;
		return self.exceptions.containsKey(name);
	}

	/// Tests whether the whole initialization was successful. This
	/// is the case if no child initializer has thrown an exception.
	/// @return a flag whether the initialization was successful.
	pub fn is_successful(&self) -> bool {
		return self.exceptions.isEmpty();
	}
}