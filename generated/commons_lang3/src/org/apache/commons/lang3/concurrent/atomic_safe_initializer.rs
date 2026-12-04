use java::util::concurrent::atomic::AtomicReference;
use crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils;
use crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer;
use crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier;

/// A specialized {@link ConcurrentInitializer} implementation which is similar
/// to {@link AtomicInitializer}, but ensures that the {@link #initialize()}
/// method is called only once.
/// <p>
/// As {@link AtomicInitializer} this class is based on atomic variables, so it
/// can create an object under concurrent access without synchronization.
/// However, it implements an additional check to guarantee that the
/// {@link #initialize()} method which actually creates the object cannot be
/// called multiple times.
/// </p>
/// <p>
/// Because of this additional check this implementation is slightly less
/// efficient than {@link AtomicInitializer}, but if the object creation in the
/// {@code initialize()} method is expensive or if multiple invocations of
/// {@code initialize()} are problematic, it is the better alternative.
/// </p>
/// <p>
/// From its semantics this class has the same properties as
/// {@link LazyInitializer}. It is a &quot;save&quot; implementation of the lazy
/// initializer pattern. Comparing both classes in terms of efficiency is
/// difficult because which one is faster depends on multiple factors. Because
/// {@link AtomicSafeInitializer} does not use synchronization at all it probably
/// outruns {@link LazyInitializer}, at least under low or moderate concurrent
/// access. Developers should run their own benchmarks on the expected target
/// platform to decide which implementation is suitable for their specific use
/// case.
/// </p>
/// @param <T> the type of the object managed by this initializer class
/// @since 3.0
pub trait AtomicSafeInitializer: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer {
	/// Gets (and initialize, if not initialized yet) the required object.
	/// @return lazily initialized object.
	/// @throws ConcurrentException if the initialization of the object causes an exception.
	fn get(&self) -> T;
	/// Gets the internal no-init object cast for this instance.
	fn get_no_init(&self) -> T;
}

pub struct AtomicSafeInitializer<T> {
	base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer,
	factory: java::util::concurrent::atomic::AtomicReference = AtomicReference::new(),
	reference: java::util::concurrent::atomic::AtomicReference = AtomicReference::new(&self.get_no_init()),
}

impl crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer for AtomicSafeInitializer {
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
	fn get_typed_exception(&self, e: &java::lang::Exception) -> crate::org::apache::commons::lang3::concurrent::concurrent_exception::ConcurrentException { ConcurrentException::new(e) }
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
	/// @return whether this instance is initialized. Once initialized, always returns true.
	/// @since 3.14.0
	fn is_initialized(&self) -> bool { self.reference.get() != crate::org::apache::commons::lang3::concurrent::atomic_safe_initializer::NO_INIT }
}

impl crate::org::apache::commons::lang3::concurrent::atomic_safe_initializer::AtomicSafeInitializer for AtomicSafeInitializer {
	/// Gets (and initialize, if not initialized yet) the required object.
	/// @return lazily initialized object.
	/// @throws ConcurrentException if the initialization of the object causes an exception.
	fn get(&self) -> T {
		let mut result: T;
		while (result = self.reference.get()) == self.get_no_init() {
			if self.factory.compareAndSet(null, self) {
				let r0 = 'try0: {
					self.reference.set(&match self.initialize() {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					});
					break 'try0 Ok(());
				};
				match r0 {
					Err(t) if java::lang::instance_of::<Throwable>(t) => {
						// Allow retry on failure; otherwise callers spin forever.
						self.factory.set(null);
						// Rethrow preserving original semantics: unchecked as-is, checked wrapped.
						/* final */ let checked: Throwable = match ExceptionUtils::throw_unchecked(t) {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
						break 'try0 Err(if java::lang::instance_of::<ConcurrentException>(checked) { checked as ConcurrentException } else { ConcurrentException::new(checked) });
					},
					Err(_) => (),
					Ok(_) => (),
				}
			}
		}
		return result;
	}
	/// Gets the internal no-init object cast for this instance.
	fn get_no_init(&self) -> T { crate::org::apache::commons::lang3::concurrent::atomic_safe_initializer::NO_INIT as T }
}

impl<T> AtomicSafeInitializer {
	/// Creates a new builder.
	/// @param <T> the type of object to build.
	/// @return a new builder.
	/// @since 3.14.0
	pub fn builder<T>() -> crate::org::apache::commons::lang3::concurrent::atomic_safe_initializer::Builder {
		return Builder::new();
	}

	pub fn new() -> crate::org::apache::commons::lang3::concurrent::atomic_safe_initializer::AtomicSafeInitializer {
		let mut self_ = AtomicSafeInitializer {
			base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer::new(),
			..
		};
	// empty
		self_
	}

	fn new(initializer: &crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier, closer: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer) -> crate::org::apache::commons::lang3::concurrent::atomic_safe_initializer::AtomicSafeInitializer {
		let mut self_ = AtomicSafeInitializer {
			base: AbstractConcurrentInitializer::new(initializer, closer),
			..
		};
		self_
	}
}

impl<T> crate::org::apache::commons::lang3::concurrent::concurrent_initializer::ConcurrentInitializer for AtomicSafeInitializer<T> {}

impl<T> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for AtomicSafeInitializer<T> {}

static NO_INIT: java::lang::Object = Object::new();

/// Builds a new instance.
/// @param <T> The type of results supplied by this builder.
/// @param <I> The type of the initializer managed by this builder.
/// @since 3.14.0
pub struct Builder<I, T> {
	base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractBuilder,
}

impl<I, T> Builder {
	pub fn new() -> crate::org::apache::commons::lang3::concurrent::atomic_safe_initializer::Builder {
		let mut self_ = Builder {
			base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractBuilder::new(),
		};
	// empty
		self_
	}

	pub fn get(&self) -> I {
		return AtomicSafeInitializer::new(&self.get_initializer(), &self.get_closer()) as I;
	}
}

impl<I, T> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for Builder<I, T> {}