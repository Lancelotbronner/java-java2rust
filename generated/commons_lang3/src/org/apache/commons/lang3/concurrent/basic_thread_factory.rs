use java::lang::Thread::UncaughtExceptionHandler;
use java::util::Objects;
use java::util::concurrent::ExecutorService;
use java::util::concurrent::Executors;
use java::util::concurrent::ThreadFactory;
use java::util::concurrent::atomic::AtomicLong;

/// An implementation of the {@link ThreadFactory} interface that provides some
/// configuration options for the threads it creates.
/// <p>
/// A {@link ThreadFactory} is used for instance by an {@link ExecutorService} to
/// create the threads it uses for executing tasks. In many cases users do not
/// have to care about a {@link ThreadFactory} because the default one used by an
/// {@link ExecutorService} will do. However, if there are special requirements
/// for the threads, a custom {@link ThreadFactory} has to be created.
/// </p>
/// <p>
/// This class provides some frequently needed configuration options for the
/// threads it creates. These are the following:
/// </p>
/// <ul>
/// <li>A name pattern for the threads created by this factory can be specified.
/// This is often useful if an application uses multiple executor services for
/// different purposes. If the names of the threads used by these services have
/// meaningful names, log output or exception traces can be much easier to read.
/// Naming patterns are <em>format strings</em> as used by the {@code
/// String.format()} method. The string can contain the place holder {@code %d}
/// which will be replaced by the number of the current thread ({@code
/// ThreadFactoryImpl} keeps a counter of the threads it has already created).
/// For instance, the naming pattern {@code "My %d. worker thread"} will result
/// in thread names like {@code "My 1. worker thread"}, {@code
/// "My 2. worker thread"} and so on.</li>
/// <li>A flag whether the threads created by this factory should be daemon
/// threads. This can impact the exit behavior of the current Java application
/// because the JVM shuts down if there are only daemon threads running.</li>
/// <li>The priority of the thread. Here an integer value can be provided. The
/// {@link Thread} class defines constants for valid ranges of priority
/// values.</li>
/// <li>The {@link UncaughtExceptionHandler} for the thread. This handler is
/// called if an uncaught exception occurs within the thread.</li>
/// </ul>
/// <p>
/// {@link BasicThreadFactory} wraps another thread factory which actually
/// creates new threads. The configuration options are set on the threads created
/// by the wrapped thread factory. On construction time the factory to be wrapped
/// can be specified. If none is provided, a default {@link ThreadFactory} is
/// used.
/// </p>
/// <p>
/// Instances of {@link BasicThreadFactory} are not created directly, but the
/// nested {@link Builder} class is used for this purpose. Using the builder only
/// the configuration options an application is interested in need to be set. The
/// following example shows how a {@link BasicThreadFactory} is created and
/// installed in an {@link ExecutorService}:
/// </p>
/// <pre>
/// // Create a factory that produces daemon threads with a naming pattern and
/// // a priority
/// BasicThreadFactory factory = new BasicThreadFactory.Builder()
/// .namingPattern(&quot;workerthread-%d&quot;)
/// .daemon(true)
/// .priority(Thread.MAX_PRIORITY)
/// .build();
/// // Create an executor service for single-threaded execution
/// ExecutorService exec = Executors.newSingleThreadExecutor(factory);
/// </pre>
/// @since 3.0
pub struct BasicThreadFactory {
	thread_counter: java::util::concurrent::atomic::AtomicLong,
	wrapped_factory: java::util::concurrent::ThreadFactory,
	uncaught_exception_handler: java::lang::Thread::UncaughtExceptionHandler,
	naming_pattern: java::lang::String,
	priority: java::lang::Integer,
	daemon: java::lang::Boolean,
}

impl BasicThreadFactory {
	/// Creates a new builder.
	/// @return a new builder.
	/// @since 3.18.0
	pub fn builder() -> crate::org::apache::commons::lang3::concurrent::basic_thread_factory::Builder {
		return Builder::new();
	}

	fn new(builder: &crate::org::apache::commons::lang3::concurrent::basic_thread_factory::Builder) -> crate::org::apache::commons::lang3::concurrent::basic_thread_factory::BasicThreadFactory {
		let mut self_ = BasicThreadFactory {
			thread_counter: null,
			wrapped_factory: null,
			uncaught_exception_handler: null,
			naming_pattern: null,
			priority: null,
			daemon: null,
		};

		self_.wrapped_factory = if builder.factory != null { builder.factory } else { Executors::defaultThreadFactory() };
		self_.naming_pattern = builder.namingPattern;
		self_.priority = builder.priority;
		self_.daemon = builder.daemon;
		self_.uncaught_exception_handler = builder.exceptionHandler;
		self_.thread_counter = AtomicLong::new();
		self_
	}

	/// Gets the daemon flag. This flag determines whether newly created
	/// threads should be daemon threads. If <strong>true</strong>, this factory object
	/// calls {@code setDaemon(true)} on the newly created threads. Result can be
	/// <strong>null</strong> if no daemon flag was provided at creation time.
	/// @return the daemon flag
	pub fn get_daemon_flag(&self) -> java::lang::Boolean {
		return self.daemon;
	}

	/// Gets the naming pattern for naming newly created threads. Result can
	/// be <strong>null</strong> if no naming pattern was provided.
	/// @return the naming pattern
	pub fn get_naming_pattern(&self) -> java::lang::String {
		return self.naming_pattern;
	}

	/// Gets the priority of the threads created by this factory. Result can
	/// be <strong>null</strong> if no priority was specified.
	/// @return the priority for newly created threads
	pub fn get_priority(&self) -> java::lang::Integer {
		return self.priority;
	}

	/// Gets the number of threads this factory has already created. This
	/// class maintains an internal counter that is incremented each time the
	/// {@link #newThread(Runnable)} method is invoked.
	/// @return the number of threads created by this factory
	pub fn get_thread_count(&self) -> i64 {
		return self.thread_counter.get();
	}

	/// Gets the {@link UncaughtExceptionHandler} for the threads created by
	/// this factory. Result can be <strong>null</strong> if no handler was provided.
	/// @return the {@link UncaughtExceptionHandler}
	pub fn get_uncaught_exception_handler(&self) -> java::lang::Thread::UncaughtExceptionHandler {
		return self.uncaught_exception_handler;
	}

	/// Gets the wrapped {@link ThreadFactory}. This factory is used for
	/// actually creating threads. This method never returns <strong>null</strong>. If no
	/// {@link ThreadFactory} was passed when this object was created, a default
	/// thread factory is returned.
	/// @return the wrapped {@link ThreadFactory}
	pub fn get_wrapped_factory(&self) -> java::util::concurrent::ThreadFactory {
		return self.wrapped_factory;
	}

	/// Initializes the specified thread. This method is called by
	/// {@link #newThread(Runnable)} after a new thread has been obtained from
	/// the wrapped thread factory. It initializes the thread according to the
	/// options set for this factory.
	/// @param thread the thread to be initialized
	fn initialize_thread(&self, thread: &java::lang::Thread) {
		if self.get_naming_pattern() != null {
			/* final */ let count: Long = Long::valueOf(&self.thread_counter.incrementAndGet());
			thread.setName(&String::format(&self.get_naming_pattern(), count));
		}
		if self.get_uncaught_exception_handler() != null {
			thread.setUncaughtExceptionHandler(&self.get_uncaught_exception_handler());
		}
		if self.get_priority() != null {
			thread.setPriority(&self.get_priority().intValue());
		}
		if self.get_daemon_flag() != null {
			thread.setDaemon(&self.get_daemon_flag().booleanValue());
		}
	}

	/// Creates a new thread. This implementation delegates to the wrapped
	/// factory for creating the thread. Then, on the newly created thread the
	/// corresponding configuration options are set.
	/// @param runnable the {@link Runnable} to be executed by the new thread
	/// @return the newly created thread
	pub fn new_thread(&self, runnable: &java::lang::Runnable) -> java::lang::Thread {
		/* final */ let thread: Thread = self.get_wrapped_factory().newThread(runnable);
		self.initialize_thread(thread);
		return thread;
	}
}

impl java::util::concurrent::ThreadFactory for BasicThreadFactory {}

/// A <em>builder</em> class for creating instances of {@code
/// BasicThreadFactory}.
/// <p>
/// Using this builder class instances of {@link BasicThreadFactory} can be
/// created and initialized. The class provides methods that correspond to
/// the configuration options supported by {@link BasicThreadFactory}. Method
/// chaining is supported. Refer to the documentation of {@code
/// BasicThreadFactory} for a usage example.
/// </p>
pub struct Builder {
	factory: java::util::concurrent::ThreadFactory,
	exception_handler: java::lang::Thread::UncaughtExceptionHandler,
	naming_pattern: java::lang::String,
	priority: java::lang::Integer,
	daemon: java::lang::Boolean,
}

impl Builder {
	pub fn new() -> crate::org::apache::commons::lang3::concurrent::basic_thread_factory::Builder {
		let mut self_ = Builder {
			factory: null,
			exception_handler: null,
			naming_pattern: null,
			priority: null,
			daemon: null,
		};
	// empty
		self_
	}

	/// Creates a new {@link BasicThreadFactory} with all configuration
	/// options that have been specified by calling methods on this builder.
	/// After creating the factory {@link #reset()} is called.
	/// @return the new {@link BasicThreadFactory}
	pub fn build(&mut self) -> crate::org::apache::commons::lang3::concurrent::basic_thread_factory::BasicThreadFactory {
		/* final */ let factory: BasicThreadFactory = BasicThreadFactory::new(self);
		self.reset();
		return factory;
	}

	/// Sets the daemon flag for the new {@link BasicThreadFactory} to {@code true} causing a new thread factory to create daemon threads.
	/// @return a reference to this {@link Builder}
	/// @since 3.18.0
	pub fn daemon(&mut self) -> crate::org::apache::commons::lang3::concurrent::basic_thread_factory::Builder {
		return self.daemon(true);
	}

	/// Sets the daemon flag for the new {@link BasicThreadFactory}. If this
	/// flag is set to <strong>true</strong> the new thread factory will create daemon
	/// threads.
	/// @param daemon the value of the daemon flag
	/// @return a reference to this {@link Builder}
	pub fn daemon(&mut self, daemon: bool) -> crate::org::apache::commons::lang3::concurrent::basic_thread_factory::Builder {
		self.daemon = Boolean::valueOf(daemon);
		return self;
	}

	/// Sets the naming pattern to be used by the new {@code
	/// BasicThreadFactory}.
	/// @param namingPattern the naming pattern (must not be <strong>null</strong>)
	/// @return a reference to this {@link Builder}
	/// @throws NullPointerException if the naming pattern is <strong>null</strong>
	pub fn naming_pattern(&mut self, naming_pattern: &java::lang::String) -> crate::org::apache::commons::lang3::concurrent::basic_thread_factory::Builder {
		self.namingPattern = Objects::requireNonNull(naming_pattern, "pattern");
		return self;
	}

	/// Sets the priority for the threads created by the new {@code
	/// BasicThreadFactory}.
	/// @param priority the priority
	/// @return a reference to this {@link Builder}
	pub fn priority(&mut self, priority: i32) -> crate::org::apache::commons::lang3::concurrent::basic_thread_factory::Builder {
		self.priority = Integer::valueOf(priority);
		return self;
	}

	/// Resets this builder. All configuration options are set to default
	/// values. Note: If the {@link #build()} method was called, it is not
	/// necessary to call {@code reset()} explicitly because this is done
	/// automatically.
	pub fn reset(&mut self) {
		self.factory = null;
		self.exception_handler = null;
		self.naming_pattern = null;
		self.priority = null;
		self.daemon = null;
	}

	/// Sets the uncaught exception handler for the threads created by the
	/// new {@link BasicThreadFactory}.
	/// @param exceptionHandler the {@link UncaughtExceptionHandler} (must not be
	/// <strong>null</strong>)
	/// @return a reference to this {@link Builder}
	/// @throws NullPointerException if the exception handler is <strong>null</strong>
	pub fn uncaught_exception_handler(&mut self, exception_handler: &java::lang::Thread::UncaughtExceptionHandler) -> crate::org::apache::commons::lang3::concurrent::basic_thread_factory::Builder {
		self.exceptionHandler = Objects::requireNonNull(exception_handler, "handler");
		return self;
	}

	/// Sets the {@link ThreadFactory} to be wrapped by the new {@code
	/// BasicThreadFactory}.
	/// @param factory the wrapped {@link ThreadFactory} (must not be
	/// <strong>null</strong>)
	/// @return a reference to this {@link Builder}
	/// @throws NullPointerException if the passed in {@link ThreadFactory}
	/// is <strong>null</strong>
	pub fn wrapped_factory(&mut self, factory: &java::util::concurrent::ThreadFactory) -> crate::org::apache::commons::lang3::concurrent::basic_thread_factory::Builder {
		self.factory = Objects::requireNonNull(factory, "factory");
		return self;
	}
}

impl crate::org::apache::commons::lang3::builder::builder::Builder for Builder {}