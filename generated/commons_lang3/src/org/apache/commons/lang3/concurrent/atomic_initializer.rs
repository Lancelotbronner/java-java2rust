use java::util::concurrent::atomic::AtomicReference;
use crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer;
use crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier;

/// A specialized implementation of the {@link ConcurrentInitializer} interface
/// based on an {@link AtomicReference} variable.
/// <p>
/// This class maintains a member field of type {@link AtomicReference}. It
/// implements the following algorithm to create and initialize an object in its
/// {@link #get()} method:
/// </p>
/// <ul>
/// <li>First it is checked whether the {@link AtomicReference} variable contains
/// already a value. If this is the case, the value is directly returned.</li>
/// <li>Otherwise the {@link #initialize()} method is called. This method must be
/// defined in concrete subclasses to actually create the managed object.</li>
/// <li>After the object was created by {@link #initialize()} it is checked
/// whether the {@link AtomicReference} variable is still undefined. This has to
/// be done because in the meantime another thread may have initialized the
/// object. If the reference is still empty, the newly created object is stored
/// in it and returned by this method.</li>
/// <li>Otherwise the value stored in the {@link AtomicReference} is returned.</li>
/// </ul>
/// <p>
/// Because atomic variables are used this class does not need any
/// synchronization. So there is no danger of deadlock, and access to the managed
/// object is efficient. However, if multiple threads access the {@code
/// AtomicInitializer} object before it has been initialized almost at the same
/// time, it can happen that {@link #initialize()} is called multiple times. The
/// algorithm outlined above guarantees that {@link #get()} always returns the
/// same object though.
/// </p>
/// <p>
/// Compared with the {@link LazyInitializer} class, this class can be more
/// efficient because it does not need synchronization. The drawback is that the
/// {@link #initialize()} method can be called multiple times which may be
/// problematic if the creation of the managed object is expensive. As a rule of
/// thumb this initializer implementation is preferable if there are not too many
/// threads involved and the probability that multiple threads access an
/// uninitialized object is small. If there is high parallelism,
/// {@link LazyInitializer} is more appropriate.
/// </p>
/// @param <T> the type of the object managed by this initializer class.
/// @since 3.0
pub trait AtomicInitializer: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer {
	/// Gets the object managed by this initializer. The object is created if it is not available yet and stored internally. This method always returns the same
	/// object.
	/// @return the object created by this {@link AtomicInitializer}.
	/// @throws ConcurrentException if an error occurred during initialization of the object.
	fn get(&self) -> T;
	/// Gets the internal no-init object cast for this instance.
	fn get_no_init(&self) -> T;
}

pub struct AtomicInitializer<T> {
	base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer,
	reference: java::util::concurrent::atomic::AtomicReference = AtomicReference::new(&self.get_no_init()),
}

impl crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer for AtomicInitializer {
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
	fn is_initialized(&self) -> bool { self.reference.get() != crate::org::apache::commons::lang3::concurrent::atomic_initializer::NO_INIT }
}

impl crate::org::apache::commons::lang3::concurrent::atomic_initializer::AtomicInitializer for AtomicInitializer {
	/// Gets the object managed by this initializer. The object is created if it is not available yet and stored internally. This method always returns the same
	/// object.
	/// @return the object created by this {@link AtomicInitializer}.
	/// @throws ConcurrentException if an error occurred during initialization of the object.
	fn get(&self) -> T {
		let mut result: T = self.reference.get();
		if result == self.get_no_init() {
			result = self.initialize()?;
			if !self.reference.compareAndSet(&self.get_no_init(), result) {
				// another thread has initialized the reference
				result = self.reference.get();
			}
		}
		return result;
	}
	/// Gets the internal no-init object cast for this instance.
	fn get_no_init(&self) -> T { crate::org::apache::commons::lang3::concurrent::atomic_initializer::NO_INIT as T }
}

impl<T> AtomicInitializer {
	/// Creates a new builder.
	/// @param <T> the type of object to build.
	/// @return a new builder.
	/// @since 3.14.0
	pub fn builder<T>() -> crate::org::apache::commons::lang3::concurrent::atomic_initializer::Builder {
		return Builder::new();
	}

	pub fn new() -> crate::org::apache::commons::lang3::concurrent::atomic_initializer::AtomicInitializer {
		let mut self_ = AtomicInitializer {
			base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer::new(),
			..
		};
	// empty
		self_
	}

	fn new(initializer: &crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier, closer: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer) -> crate::org::apache::commons::lang3::concurrent::atomic_initializer::AtomicInitializer {
		let mut self_ = AtomicInitializer {
			base: AbstractConcurrentInitializer::new(initializer, closer),
			..
		};
		self_
	}
}

impl<T> crate::org::apache::commons::lang3::concurrent::concurrent_initializer::ConcurrentInitializer for AtomicInitializer<T> {}

impl<T> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for AtomicInitializer<T> {}

static NO_INIT: java::lang::Object = Object::new();

/// Builds a new instance.
/// @param <T> The type of results supplied by this builder.
/// @param <I> The type of the initializer managed by this builder.
/// @since 3.14.0
pub struct Builder<I, T> {
	base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractBuilder,
}

impl<I, T> Builder {
	pub fn new() -> crate::org::apache::commons::lang3::concurrent::atomic_initializer::Builder {
		let mut self_ = Builder {
			base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractBuilder::new(),
		};
	// empty
		self_
	}

	pub fn get(&self) -> I {
		return AtomicInitializer::new(&self.get_initializer(), &self.get_closer()) as I;
	}
}

impl<I, T> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for Builder<I, T> {}