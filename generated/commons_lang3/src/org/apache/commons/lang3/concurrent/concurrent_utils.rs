use java::util::concurrent::ConcurrentMap;
use java::util::concurrent::ExecutionException;
use java::util::concurrent::Future;
use java::util::concurrent::TimeUnit;
use crate::org::apache::commons::lang3::validate::Validate;
use crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils;

/// A utility class providing functionality related to the {@code
/// java.util.concurrent} package.
/// @since 3.0
pub struct ConcurrentUtils;

impl ConcurrentUtils {
	/// Tests whether the specified {@link Throwable} is a checked exception. If
	/// not, an exception is thrown.
	/// @param ex the {@link Throwable} to check
	/// @return a flag whether the passed in exception is a checked exception
	/// @throws IllegalArgumentException if the {@link Throwable} is not a
	/// checked exception
	fn checked_exception(ex: &java::lang::Throwable) -> java::lang::Throwable {
		Validate::is_true(&ExceptionUtils::is_checked(ex), "Not a checked exception: %s", ex)?;
		return ex;
	}

	/// Gets an implementation of {@link Future} that is immediately done
	/// and returns the specified constant value.
	/// <p>
	/// This can be useful to return a simple constant immediately from the
	/// concurrent processing, perhaps as part of avoiding nulls.
	/// A constant future can also be useful in testing.
	/// </p>
	/// @param <T> the type of the value used by this {@link Future} object
	/// @param value  the constant value to return, may be null
	/// @return an instance of Future that will return the value, never null
	pub fn constant_future<T>(value: T) -> java::util::concurrent::Future {
		return ConstantFuture::new(value);
	}

	/// Checks if a concurrent map contains a key and creates a corresponding
	/// value if not. This method first checks the presence of the key in the
	/// given map. If it is already contained, its value is returned. Otherwise
	/// the {@code get()} method of the passed in {@link ConcurrentInitializer}
	/// is called. With the resulting object
	/// {@link #putIfAbsent(ConcurrentMap, Object, Object)} is called. This
	/// handles the case that in the meantime another thread has added the key to
	/// the map. Both the map and the initializer can be <strong>null</strong>; in this
	/// case this method simply returns <strong>null</strong>.
	/// @param <K> the type of the keys of the map
	/// @param <V> the type of the values of the map
	/// @param map the map to be modified
	/// @param key the key of the value to be added
	/// @param init the {@link ConcurrentInitializer} for creating the value
	/// @return the value stored in the map after this operation; this may or may
	/// not be the object created by the {@link ConcurrentInitializer}
	/// @throws ConcurrentException if the initializer throws an exception
	pub fn create_if_absent<K, V>(map: &java::util::concurrent::ConcurrentMap, key: K, init: &crate::org::apache::commons::lang3::concurrent::concurrent_initializer::ConcurrentInitializer) -> V {
		if map == null || init == null {
			unimplemented!();
		}
		/* final */ let value: V = map.get(key);
		if value == null {
			return crate::org::apache::commons::lang3::concurrent::concurrent_utils::ConcurrentUtils::put_if_absent(map, key, &init.get());
		}
		return value;
	}

	/// Checks if a concurrent map contains a key and creates a corresponding
	/// value if not, suppressing checked exceptions. This method calls
	/// {@code createIfAbsent()}. If a {@link ConcurrentException} is thrown, it
	/// is caught and re-thrown as a {@link ConcurrentRuntimeException}.
	/// @param <K> the type of the keys of the map
	/// @param <V> the type of the values of the map
	/// @param map the map to be modified
	/// @param key the key of the value to be added
	/// @param init the {@link ConcurrentInitializer} for creating the value
	/// @return the value stored in the map after this operation; this may or may
	/// not be the object created by the {@link ConcurrentInitializer}
	/// @throws ConcurrentRuntimeException if the initializer throws an exception
	pub fn create_if_absent_unchecked<K, V>(map: &java::util::concurrent::ConcurrentMap, key: K, init: &crate::org::apache::commons::lang3::concurrent::concurrent_initializer::ConcurrentInitializer) -> V {
		let r0 = 'try0: {
			return match crate::org::apache::commons::lang3::concurrent::concurrent_utils::ConcurrentUtils::create_if_absent(map, key, init) {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(cex) if java::lang::instance_of::<ConcurrentException>(cex) => {
				break 'try0 Err(ConcurrentRuntimeException::new(&cex.getCause()));
			},
			Err(_) => (),
			Ok(_) => {
				return crate::org::apache::commons::lang3::concurrent::concurrent_utils::ConcurrentUtils::create_if_absent(map, key, init)?;
			}
		}
	}

	/// Inspects the cause of the specified {@link ExecutionException} and
	/// creates a {@link ConcurrentException} with the checked cause if
	/// necessary. This method performs the following checks on the cause of the
	/// passed in exception:
	/// <ul>
	/// <li>If the passed in exception is <strong>null</strong> or the cause is
	/// <strong>null</strong>, this method returns <strong>null</strong>.</li>
	/// <li>If the cause is a runtime exception, it is directly thrown.</li>
	/// <li>If the cause is an error, it is directly thrown, too.</li>
	/// <li>In any other case the cause is a checked exception. The method then
	/// creates a {@link ConcurrentException}, initializes it with the cause, and
	/// returns it.</li>
	/// </ul>
	/// @param ex the exception to be processed
	/// @return a {@link ConcurrentException} with the checked cause
	pub fn extract_cause(ex: &java::util::concurrent::ExecutionException) -> crate::org::apache::commons::lang3::concurrent::concurrent_exception::ConcurrentException {
		if ex == null || ex.getCause() == null {
			unimplemented!();
		}
		ExceptionUtils::throw_unchecked(&ex.getCause())?;
		return ConcurrentException::new(&ex.getMessage(), &ex.getCause());
	}

	/// Inspects the cause of the specified {@link ExecutionException} and
	/// creates a {@link ConcurrentRuntimeException} with the checked cause if
	/// necessary. This method works exactly like
	/// {@link #extractCause(ExecutionException)}. The only difference is that
	/// the cause of the specified {@link ExecutionException} is extracted as a
	/// runtime exception. This is an alternative for client code that does not
	/// want to deal with checked exceptions.
	/// @param ex the exception to be processed
	/// @return a {@link ConcurrentRuntimeException} with the checked cause
	pub fn extract_cause_unchecked(ex: &java::util::concurrent::ExecutionException) -> crate::org::apache::commons::lang3::concurrent::concurrent_runtime_exception::ConcurrentRuntimeException {
		if ex == null || ex.getCause() == null {
			unimplemented!();
		}
		ExceptionUtils::throw_unchecked(&ex.getCause())?;
		return ConcurrentRuntimeException::new(&ex.getMessage(), &ex.getCause());
	}

	/// Handles the specified {@link ExecutionException}. This method calls
	/// {@link #extractCause(ExecutionException)} for obtaining the cause of the
	/// exception - which might already cause an unchecked exception or an error
	/// being thrown. If the cause is a checked exception however, it is wrapped
	/// in a {@link ConcurrentException}, which is thrown. If the passed in
	/// exception is <strong>null</strong> or has no cause, the method simply returns
	/// without throwing an exception.
	/// @param ex the exception to be handled
	/// @throws ConcurrentException if the cause of the {@code
	/// ExecutionException} is a checked exception
	pub fn handle_cause(ex: &java::util::concurrent::ExecutionException) /* thrown(java.lang.Throwable | org.apache.commons.lang3.concurrent.ConcurrentException) */ {
		/* final */ let cause: ConcurrentException = crate::org::apache::commons::lang3::concurrent::concurrent_utils::ConcurrentUtils::extract_cause(ex)?;
		if cause != null {
			return Err(cause);
		}
	}

	/// Handles the specified {@link ExecutionException} and transforms it into a
	/// runtime exception. This method works exactly like
	/// {@link #handleCause(ExecutionException)}, but instead of a
	/// {@link ConcurrentException} it throws a
	/// {@link ConcurrentRuntimeException}. This is an alternative for client
	/// code that does not want to deal with checked exceptions.
	/// @param ex the exception to be handled
	/// @throws ConcurrentRuntimeException if the cause of the {@code
	/// ExecutionException} is a checked exception; this exception is then
	/// wrapped in the thrown runtime exception
	pub fn handle_cause_unchecked(ex: &java::util::concurrent::ExecutionException) /* thrown(java.lang.Throwable | org.apache.commons.lang3.concurrent.ConcurrentRuntimeException) */ {
		/* final */ let cause: ConcurrentRuntimeException = crate::org::apache::commons::lang3::concurrent::concurrent_utils::ConcurrentUtils::extract_cause_unchecked(ex)?;
		if cause != null {
			return Err(cause);
		}
	}

	/// Invokes the specified {@link ConcurrentInitializer} and returns the
	/// object produced by the initializer. This method just invokes the {@code
	/// get()} method of the given {@link ConcurrentInitializer}. It is
	/// <strong>null</strong>-safe: if the argument is <strong>null</strong>, result is also
	/// <strong>null</strong>.
	/// @param <T> the type of the object produced by the initializer
	/// @param initializer the {@link ConcurrentInitializer} to be invoked
	/// @return the object managed by the {@link ConcurrentInitializer}
	/// @throws ConcurrentException if the {@link ConcurrentInitializer} throws
	/// an exception
	pub fn initialize<T>(initializer: &crate::org::apache::commons::lang3::concurrent::concurrent_initializer::ConcurrentInitializer) -> T {
		return if initializer != null { initializer.get() } else { null };
	}

	/// Invokes the specified {@link ConcurrentInitializer} and transforms
	/// occurring exceptions to runtime exceptions. This method works like
	/// {@link #initialize(ConcurrentInitializer)}, but if the {@code
	/// ConcurrentInitializer} throws a {@link ConcurrentException}, it is
	/// caught, and the cause is wrapped in a {@link ConcurrentRuntimeException}.
	/// So client code does not have to deal with checked exceptions.
	/// @param <T> the type of the object produced by the initializer
	/// @param initializer the {@link ConcurrentInitializer} to be invoked
	/// @return the object managed by the {@link ConcurrentInitializer}
	/// @throws ConcurrentRuntimeException if the initializer throws an exception
	pub fn initialize_unchecked<T>(initializer: &crate::org::apache::commons::lang3::concurrent::concurrent_initializer::ConcurrentInitializer) -> T {
		let r0 = 'try0: {
			return match crate::org::apache::commons::lang3::concurrent::concurrent_utils::ConcurrentUtils::initialize(initializer) {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(cex) if java::lang::instance_of::<ConcurrentException>(cex) => {
				break 'try0 Err(ConcurrentRuntimeException::new(&cex.getCause()));
			},
			Err(_) => (),
			Ok(_) => {
				return crate::org::apache::commons::lang3::concurrent::concurrent_utils::ConcurrentUtils::initialize(initializer)?;
			}
		}
	}

	/// Puts a value in the specified {@link ConcurrentMap} if the key is not yet
	/// present. This method works similar to the {@code putIfAbsent()} method of
	/// the {@link ConcurrentMap} interface, but the value returned is different.
	/// Basically, this method is equivalent to the following code fragment:
	/// <pre>
	/// if (!map.containsKey(key)) {
	/// map.put(key, value);
	/// return value;
	/// } else {
	/// return map.get(key);
	/// }
	/// </pre>
	/// <p>
	/// except that the action is performed atomically. So this method always
	/// returns the value which is stored in the map.
	/// </p>
	/// <p>
	/// This method is <strong>null</strong>-safe: It accepts a <strong>null</strong> map as input
	/// without throwing an exception. In this case the return value is
	/// <strong>null</strong>, too.
	/// </p>
	/// @param <K> the type of the keys of the map
	/// @param <V> the type of the values of the map
	/// @param map the map to be modified
	/// @param key the key of the value to be added
	/// @param value the value to be added
	/// @return the value stored in the map after this operation
	pub fn put_if_absent<K, V>(map: &java::util::concurrent::ConcurrentMap, key: K, value: V) -> V {
		if map == null {
			unimplemented!();
		}
		/* final */ let result: V = map.putIfAbsent(key, value);
		return if result != null { result } else { value };
	}

	fn new() -> crate::org::apache::commons::lang3::concurrent::concurrent_utils::ConcurrentUtils {
		let mut self_ = ConcurrentUtils;
		self_
	}
}

/// A specialized {@link Future} implementation which wraps a constant value.
/// @param <T> the type of the value wrapped by this class
struct ConstantFuture<T> {
	value: T,
}

impl<T> ConstantFuture {
	fn new(value: T) -> crate::org::apache::commons::lang3::concurrent::concurrent_utils::ConstantFuture {
		let mut self_ = ConstantFuture {
			value: null,
		};

		self_.value = value;
		self_
	}

	/// {@inheritDoc} The cancel operation is not supported. This
	/// implementation always returns <strong>false</strong>.
	pub fn cancel(&self, may_interrupt_if_running: bool) -> bool {
		return false;
	}

	/// {@inheritDoc} This implementation just returns the constant value.
	pub fn get(&self) -> T {
		return self.value;
	}

	/// {@inheritDoc} This implementation just returns the constant value; it
	/// does not block, therefore the timeout has no meaning.
	pub fn get(&self, timeout: i64, unit: &java::util::concurrent::TimeUnit) -> T {
		return self.value;
	}

	/// {@inheritDoc} This implementation always returns <strong>false</strong>; there
	/// is no background process which could be cancelled.
	pub fn is_cancelled(&self) -> bool {
		return false;
	}

	/// {@inheritDoc} This implementation always returns <strong>true</strong> because
	/// the constant object managed by this {@link Future} implementation is
	/// always available.
	pub fn is_done(&self) -> bool {
		return true;
	}
}

impl<T> java::util::concurrent::Future for ConstantFuture<T> {}