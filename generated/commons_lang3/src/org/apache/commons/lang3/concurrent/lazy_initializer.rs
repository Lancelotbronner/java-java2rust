use crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer;
use crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier;

/// This class provides a generic implementation of the lazy initialization pattern.
/// <p>
/// Sometimes an application has to deal with an object only under certain circumstances, e.g. when the user selects a specific menu item or if a special event
/// is received. If the creation of the object is costly or the consumption of memory or other system resources is significant, it may make sense to defer the
/// creation of this object until it is really needed. This is a use case for the lazy initialization pattern.
/// </p>
/// <p>
/// This abstract base class provides an implementation of the double-check idiom for an instance field as discussed in Joshua Bloch's "Effective Java", 2nd
/// edition, item 71. The class already implements all necessary synchronization. A concrete subclass has to implement the {@code initialize()} method, which
/// actually creates the wrapped data object.
/// </p>
/// <p>
/// As an usage example consider that we have a class {@code ComplexObject} whose instantiation is a complex operation. In order to apply lazy initialization to
/// this class, a subclass of {@link LazyInitializer} has to be created:
/// </p>
/// <pre>{@code
/// public class ComplexObjectInitializer extends LazyInitializer<ComplexObject> {
/// &#064;Override
/// protected ComplexObject initialize() {
/// return new ComplexObject();
/// }
/// }
/// }
/// </pre>
/// <p>
/// Access to the data object is provided through the {@code get()} method. So, code that wants to obtain the {@code ComplexObject} instance would simply look
/// like this:
/// </p>
/// <pre>
/// // Create an instance of the lazy initializer
/// ComplexObjectInitializer initializer = new ComplexObjectInitializer();
/// ...
/// // When the object is actually needed:
/// ComplexObject cobj = initializer.get();
/// </pre>
/// <p>
/// If multiple threads call the {@code get()} method when the object has not yet been created, they are blocked until initialization completes. The algorithm
/// guarantees that only a single instance of the wrapped object class is created, which is passed to all callers. Once initialized, calls to the {@code get()}
/// method are pretty fast because no synchronization is needed (only an access to a <strong>volatile</strong> member field).
/// </p>
/// @param <T> the type of the object managed by the initializer.
/// @since 3.0
pub trait LazyInitializer: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer {
	/// Gets the object wrapped by this instance. On first access the object is created. After that it is cached and can be accessed pretty fast.
	/// @return the object initialized by this {@link LazyInitializer}.
	/// @throws ConcurrentException if an error occurred during initialization of the object.
	fn get(&mut self) -> T;
}

pub struct LazyInitializer<T> {
	base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer,
	object: T,
}

impl crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer for LazyInitializer {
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
	fn is_initialized(&self) -> bool { self.object != crate::org::apache::commons::lang3::concurrent::lazy_initializer::NO_INIT }
}

impl crate::org::apache::commons::lang3::concurrent::lazy_initializer::LazyInitializer for LazyInitializer {
	/// Gets the object wrapped by this instance. On first access the object is created. After that it is cached and can be accessed pretty fast.
	/// @return the object initialized by this {@link LazyInitializer}.
	/// @throws ConcurrentException if an error occurred during initialization of the object.
	fn get(&mut self) -> T {
		// use a temporary variable to reduce the number of reads of the
		// volatile field
		let mut result: T = self.object;
		if result == crate::org::apache::commons::lang3::concurrent::lazy_initializer::NO_INIT {
			synchronized (self) {
				result = self.object;
				if result == crate::org::apache::commons::lang3::concurrent::lazy_initializer::NO_INIT {
					self.object = result = self.initialize()?;
				}
			}
		}
		return result;
	}
}

impl<T> LazyInitializer {
	/// Creates a new builder.
	/// @param <T> the type of object to build.
	/// @return a new builder.
	/// @since 3.14.0
	pub fn builder<T>() -> crate::org::apache::commons::lang3::concurrent::lazy_initializer::Builder {
		return Builder::new();
	}

	pub fn new() -> crate::org::apache::commons::lang3::concurrent::lazy_initializer::LazyInitializer {
		let mut self_ = LazyInitializer {
			base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer::new(),
			object: crate::org::apache::commons::lang3::concurrent::lazy_initializer::NO_INIT as T,
		};
	// empty
		self_
	}

	fn new(initializer: &crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier, closer: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer) -> crate::org::apache::commons::lang3::concurrent::lazy_initializer::LazyInitializer {
		let mut self_ = LazyInitializer {
			base: AbstractConcurrentInitializer::new(initializer, closer),
			object: crate::org::apache::commons::lang3::concurrent::lazy_initializer::NO_INIT as T,
		};
		self_
	}
}

impl<T> crate::org::apache::commons::lang3::concurrent::concurrent_initializer::ConcurrentInitializer for LazyInitializer<T> {}

impl<T> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for LazyInitializer<T> {}

static NO_INIT: java::lang::Object = Object::new();

/// Builds a new instance.
/// @param <T> The type of results supplied by this builder.
/// @param <I> The type of the initializer managed by this builder.
/// @since 3.14.0
pub struct Builder<I, T> {
	base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractBuilder,
}

impl<I, T> Builder {
	pub fn new() -> crate::org::apache::commons::lang3::concurrent::lazy_initializer::Builder {
		let mut self_ = Builder {
			base: crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractBuilder::new(),
		};
	// empty
		self_
	}

	pub fn get(&self) -> I {
		return LazyInitializer::new(&self.get_initializer(), &self.get_closer()) as I;
	}
}

impl<I, T> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for Builder<I, T> {}