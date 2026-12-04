use java::util::Objects;
use crate::org::apache::commons::lang3::builder::abstract_supplier::AbstractSupplier;
use crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils;
use crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer;
use crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier;

/// Abstracts and defines operations for {@link ConcurrentInitializer} implementations.
/// @param <T> the type of the object managed by this initializer class.
/// @param <E> The exception type thrown by {@link #initialize()}.
/// @since 3.14.0
pub struct AbstractConcurrentInitializer<T, E: java::lang::Exception> {
	closer: crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer,
	initializer: crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier,
}

impl<T, E: java::lang::Exception> AbstractConcurrentInitializer {
	pub fn new() -> crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer {
		let mut self_ = AbstractConcurrentInitializer::new(&FailableSupplier::nul(), &FailableConsumer::nop());
		self_
	}

	fn new(initializer: &crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier, closer: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer) -> crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractConcurrentInitializer {
		let mut self_ = AbstractConcurrentInitializer {
			closer: null,
			initializer: null,
		};

		self_.closer = Objects::requireNonNull(closer, "closer");
		self_.initializer = Objects::requireNonNull(initializer, "initializer");
		self_
	}

	/// Calls the closer with the manager object.
	/// @throws ConcurrentException Thrown by the closer.
	/// @since 3.14.0
	pub fn close(&self) /* thrown(java.lang.Throwable | org.apache.commons.lang3.concurrent.ConcurrentException) */ {
		if self.is_initialized() {
			let r0 = 'try0: {
				self.closer.accept(&self.get());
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

	/// Gets an Exception with a type of E as defined by a concrete subclass of this class.
	/// @param e The actual exception that was thrown.
	/// @return a new exception with the actual type of E, that wraps e.
	fn get_typed_exception(&self, e: &java::lang::Exception) -> E {}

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
			return self.initializer.get();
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
				return self.initializer.get();
			}
		}
	}

	/// Tests whether initialization has been completed. If initialization threw an exception this will return false, but it will return true if a subsequent
	/// call to initialize completes successfully. If the implementation of ConcurrentInitializer can initialize multiple objects, this will only return true if
	/// all objects have been initialized.
	/// @return true if all initialization is complete, otherwise false.
	fn is_initialized(&self) -> bool {}
}

impl<T, E: java::lang::Exception> crate::org::apache::commons::lang3::concurrent::concurrent_initializer::ConcurrentInitializer for AbstractConcurrentInitializer<T, E> {}

impl<T, E: java::lang::Exception> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for AbstractConcurrentInitializer<T, E> {}

/// Builds a new instance for subclasses.
/// @param <I> The type of results supplied by this builder.
/// @param <T> The type of the object managed by the initializer class.
/// @param <B> The type of builder.
/// @param <E> The exception type thrown by {@link #initialize()}.
pub struct AbstractBuilder<I, T, B, E: java::lang::Exception> {
	base: crate::org::apache::commons::lang3::builder::abstract_supplier::AbstractSupplier,
	closer: crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer = FailableConsumer::nop(),
	initializer: crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier = FailableSupplier::nul(),
}

impl<I, T, B, E: java::lang::Exception> AbstractBuilder {
	pub fn new() -> crate::org::apache::commons::lang3::concurrent::abstract_concurrent_initializer::AbstractBuilder {
		let mut self_ = AbstractBuilder {
			base: crate::org::apache::commons::lang3::builder::abstract_supplier::AbstractSupplier::new(),
			..
		};
	// empty
		self_
	}

	/// Gets the closer consumer called by {@link #close()}.
	/// @return the closer consumer called by {@link #close()}.
	pub fn get_closer(&self) -> crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer {
		return self.closer;
	}

	/// Gets the initializer supplier called by {@link #initialize()}.
	/// @return the initializer supplier called by {@link #initialize()}.
	pub fn get_initializer(&self) -> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier {
		return self.initializer;
	}

	/// Sets the closer consumer called by {@link #close()}.
	/// @param closer the consumer called by {@link #close()}.
	/// @return {@code this} instance.
	pub fn set_closer(&mut self, closer: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer) -> B {
		self.closer = if closer != null { closer } else { FailableConsumer::nop() };
		return self.as_this();
	}

	/// Sets the initializer supplier called by {@link #initialize()}.
	/// @param initializer the supplier called by {@link #initialize()}.
	/// @return {@code this} instance.
	pub fn set_initializer(&mut self, initializer: &crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier) -> B {
		self.initializer = if initializer != null { initializer } else { FailableSupplier::nul() };
		return self.as_this();
	}
}

impl<I, T, B, E: java::lang::Exception> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for AbstractBuilder<I, T, B, E> {}