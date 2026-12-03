use java::util::Objects;
use java::util::concurrent::locks::Lock;
use java::util::concurrent::locks::ReadWriteLock;
use java::util::concurrent::locks::ReentrantLock;
use java::util::concurrent::locks::ReentrantReadWriteLock;
use java::util::concurrent::locks::StampedLock;
use java::util::function::Supplier;
use crate::org::apache::commons::lang3::builder::abstract_supplier::AbstractSupplier;
use crate::org::apache::commons::lang3::function::failable::Failable;
use crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer;
use crate::org::apache::commons::lang3::function::failable_function::FailableFunction;
use crate::org::apache::commons::lang3::function::suppliers::Suppliers;

/// Combines the monitor and visitor pattern to work with {@link Lock}s as an alternative to synchronization.
/// <p>
/// Locking may be preferable to synchronization or when an application needs a distinction between read access (multiple threads may have read access
/// concurrently) and write access (only one thread may have write access at any given time).
/// </p>
/// <p>
/// For example, to use this class with a {@link ReentrantLock}:
/// </p>
/// <ol>
/// <li>In single threaded mode, call {@link #reentrantLockVisitor(Object)}, passing the object to protect. This creates a
/// {@link LockingVisitors.ReentrantLockVisitor}
/// </li>
/// <li>To access the protected object, create a {@link FailableConsumer} lambda. The consumer will receive the object as a parameter while the visitor holds the
/// lock. Then call
/// {@link LockingVisitors.LockVisitor#acceptReadLocked(FailableConsumer)}, or
/// {@link LockingVisitors.LockVisitor#acceptWriteLocked(FailableConsumer)}, passing the consumer.
/// </li>
/// <li>Alternatively, to receive a result object, use a {@link FailableFunction} lambda. To have the function executed, call
/// {@link LockingVisitors.LockVisitor#applyReadLocked(FailableFunction)}, or
/// {@link LockingVisitors.LockVisitor#applyWriteLocked(FailableFunction)}.
/// </li>
/// </ol>
/// <p>
/// Example 1: A thread safe logger class using a {@link ReentrantLockVisitor}.
/// </p>
/// <pre>{@code
/// public class SimpleLogger1 {
/// private final ReentrantLockVisitor<PrintStream> lock;
/// private final PrintStream ps;
/// public SimpleLogger(OutputStream out) {
/// ps = new PrintStream(out);
/// lock = LockingVisitors.reentrantLockVisitor(ps);
/// }
/// public void log(String message) {
/// lock.acceptWriteLocked(ps -> ps.println(message));
/// }
/// public void log(byte[] buffer) {
/// lock.acceptWriteLocked(ps -> { ps.write(buffer); ps.println(); });
/// }
/// }
/// }
/// </pre>
/// <p>
/// Example 2: A thread safe logger class using a {@link ReadWriteLockVisitor}.
/// </p>
/// <pre>{@code
/// public class SimpleLogger2 {
/// private final ReadWriteLockVisitor<PrintStream> lock;
/// private final PrintStream ps;
/// public SimpleLogger(OutputStream out) {
/// ps = new PrintStream(out);
/// lock = LockingVisitors.readWriteLockVisitor(ps);
/// }
/// public void log(String message) {
/// lock.acceptWriteLocked(ps -> ps.println(message));
/// }
/// public void log(byte[] buffer) {
/// lock.acceptWriteLocked(ps -> { ps.write(buffer); ps.println(); });
/// }
/// }
/// }
/// </pre>
/// <p>
/// Example 3: A thread safe logger class using a {@link StampedLock}.
/// </p>
/// <pre>{@code
/// public class SimpleLogger3 {
/// private final StampedLockVisitor<PrintStream> lock;
/// private final PrintStream ps;
/// public SimpleLogger(OutputStream out) {
/// ps = new PrintStream(out);
/// lock = LockingVisitors.stampedLockVisitor(ps);
/// }
/// public void log(String message) {
/// lock.acceptWriteLocked(ps -> ps.println(message));
/// }
/// public void log(byte[] buffer) {
/// lock.acceptWriteLocked(ps -> { ps.write(buffer); ps.println(); });
/// }
/// }
/// }
/// </pre>
/// @since 3.11
pub struct LockingVisitors;

impl LockingVisitors {
	/// Creates a new instance of {@link ReadWriteLockVisitor} with the given object and lock.
	/// @param <O> The type of the object to protect.
	/// @param object The object to protect.
	/// @param readWriteLock The lock to use.
	/// @return A new {@link ReadWriteLockVisitor}.
	/// @see LockingVisitors
	/// @since 3.13.0
	pub fn create<O>(object: O, read_write_lock: &java::util::concurrent::locks::ReadWriteLock) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::ReadWriteLockVisitor {
		return ReadWriteLockVisitor::new(object, read_write_lock);
	}

	/// Creates a new instance of {@link ReentrantLockVisitor} with the given object and lock.
	/// @param <O> The type of the object to protect.
	/// @param object The object to protect.
	/// @param reentrantLock The lock to use.
	/// @return A new {@link ReentrantLockVisitor}.
	/// @see LockingVisitors
	/// @since 3.18.0
	pub fn create<O>(object: O, reentrant_lock: &java::util::concurrent::locks::ReentrantLock) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::ReentrantLockVisitor {
		return ReentrantLockVisitor::new(object, reentrant_lock);
	}

	/// Creates a new instance of {@link ReentrantLockVisitor} with the given object.
	/// @param <O> The type of the object to protect.
	/// @param object The object to protect.
	/// @return A new {@link ReentrantLockVisitor}.
	/// @see LockingVisitors
	/// @since 3.18.0
	pub fn reentrant_lock_visitor<O>(object: O) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::ReentrantLockVisitor {
		return crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LockingVisitors::create(object, ReentrantLock::new());
	}

	/// Creates a new instance of {@link ReadWriteLockVisitor} with the given object.
	/// @param <O> The type of the object to protect.
	/// @param object The object to protect.
	/// @return A new {@link ReadWriteLockVisitor}.
	/// @see LockingVisitors
	pub fn reentrant_read_write_lock_visitor<O>(object: O) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::ReadWriteLockVisitor {
		return crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LockingVisitors::create(object, ReentrantReadWriteLock::new());
	}

	/// Creates a new instance of {@link StampedLockVisitor} with the given object.
	/// @param <O> The type of the object to protect.
	/// @param object The object to protect.
	/// @return A new {@link StampedLockVisitor}.
	/// @see LockingVisitors
	pub fn stamped_lock_visitor<O>(object: O) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::StampedLockVisitor {
		return StampedLockVisitor::new(object, StampedLock::new());
	}

	pub fn new() -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LockingVisitors {
		let mut self_ = LockingVisitors;
	// empty
		self_
	}
}

/// Wraps a domain object and a lock for access by lambdas.
/// @param <O> the wrapped object type.
/// @param <L> the wrapped lock type.
/// @see LockingVisitors
pub struct LockVisitor<O, L> {
	lock: L,
	object: O,
	read_lock_supplier: java::util::function::Supplier,
	write_lock_supplier: java::util::function::Supplier,
}

impl<O, L> LockVisitor {
	fn new(builder: &crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LVBuilder) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LockVisitor {
		let mut self_ = LockVisitor {
			lock: null,
			object: null,
			read_lock_supplier: null,
			write_lock_supplier: null,
		};

		self_.object = Objects::requireNonNull(builder.object, "object");
		self_.lock = Objects::requireNonNull(builder.lock, "lock");
		self_.readLockSupplier = Objects::requireNonNull(builder.readLockSupplier, "readLockSupplier");
		self_.writeLockSupplier = Objects::requireNonNull(builder.writeLockSupplier, "writeLockSupplier");
		self_
	}

	fn new(object: O, lock: L, read_lock_supplier: &java::util::function::Supplier, write_lock_supplier: &java::util::function::Supplier) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LockVisitor {
		let mut self_ = LockVisitor {
			lock: null,
			object: null,
			read_lock_supplier: null,
			write_lock_supplier: null,
		};

		self_.object = Objects::requireNonNull(object, "object");
		self_.lock = Objects::requireNonNull(lock, "lock");
		self_.readLockSupplier = Objects::requireNonNull(read_lock_supplier, "readLockSupplier");
		self_.writeLockSupplier = Objects::requireNonNull(write_lock_supplier, "writeLockSupplier");
		self_
	}

	/// Provides read (shared, non-exclusive) access to The object to protect. More precisely, what the method
	/// will do (in the given order):
	/// <ol>
	/// <li>Obtain a read (shared) lock on The object to protect. The current thread may block, until such a
	/// lock is granted.</li>
	/// <li>Invokes the given {@link FailableConsumer consumer}, passing the locked object as the parameter.</li>
	/// <li>Release the lock, as soon as the consumers invocation is done. If the invocation results in an error, the
	/// lock will be released anyways.</li>
	/// </ol>
	/// @param consumer The consumer, which is being invoked to use the hidden object, which will be passed as the
	/// consumers parameter.
	/// @see #acceptWriteLocked(FailableConsumer)
	/// @see #applyReadLocked(FailableFunction)
	pub fn accept_read_locked(&self, consumer: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer) {
		self.lock_accept_unlock(self.read_lock_supplier, consumer);
	}

	/// Provides write (exclusive) access to The object to protect. More precisely, what the method will do (in
	/// the given order):
	/// <ol>
	/// <li>Obtain a write (shared) lock on The object to protect. The current thread may block, until such a
	/// lock is granted.</li>
	/// <li>Invokes the given {@link FailableConsumer consumer}, passing the locked object as the parameter.</li>
	/// <li>Release the lock, as soon as the consumers invocation is done. If the invocation results in an error, the
	/// lock will be released anyways.</li>
	/// </ol>
	/// @param consumer The consumer, which is being invoked to use the hidden object, which will be passed as the
	/// consumers parameter.
	/// @see #acceptReadLocked(FailableConsumer)
	/// @see #applyWriteLocked(FailableFunction)
	pub fn accept_write_locked(&self, consumer: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer) {
		self.lock_accept_unlock(self.write_lock_supplier, consumer);
	}

	/// Provides read (shared, non-exclusive) access to The object to protect for the purpose of computing a
	/// result object. More precisely, what the method will do (in the given order):
	/// <ol>
	/// <li>Obtain a read (shared) lock on The object to protect. The current thread may block, until such a
	/// lock is granted.</li>
	/// <li>Invokes the given {@link FailableFunction function}, passing the locked object as the parameter,
	/// receiving the functions result.</li>
	/// <li>Release the lock, as soon as the consumers invocation is done. If the invocation results in an error, the
	/// lock will be released anyways.</li>
	/// <li>Return the result object, that has been received from the functions invocation.</li>
	/// </ol>
	/// <p>
	/// <em>Example:</em> Consider that the hidden object is a list, and we wish to know the current size of the
	/// list. This might be achieved with the following:
	/// </p>
	/// <pre>{@code
	/// private Lock<List<Object>> listLock;
	/// public int getCurrentListSize() {
	/// final Integer sizeInteger = listLock.applyReadLocked(list -> Integer.valueOf(list.size));
	/// return sizeInteger.intValue();
	/// }
	/// }
	/// </pre>
	/// @param <T> The result type (both the functions, and this method's.)
	/// @param function The function, which is being invoked to compute the result. The function will receive the
	/// hidden object.
	/// @return The result object, which has been returned by the functions invocation.
	/// @throws IllegalStateException The result object would be, in fact, the hidden object. This would extend
	/// access to the hidden object beyond this methods lifetime and will therefore be prevented.
	/// @see #acceptReadLocked(FailableConsumer)
	/// @see #applyWriteLocked(FailableFunction)
	pub fn apply_read_locked<T>(&self, function: &crate::org::apache::commons::lang3::function::failable_function::FailableFunction) -> T {
		return self.lock_apply_unlock(self.read_lock_supplier, function);
	}

	/// Provides write (exclusive) access to The object to protect for the purpose of computing a result object.
	/// More precisely, what the method will do (in the given order):
	/// <ol>
	/// <li>Obtain a read (shared) lock on The object to protect. The current thread may block, until such a
	/// lock is granted.</li>
	/// <li>Invokes the given {@link FailableFunction function}, passing the locked object as the parameter,
	/// receiving the functions result.</li>
	/// <li>Release the lock, as soon as the consumers invocation is done. If the invocation results in an error, the
	/// lock will be released anyways.</li>
	/// <li>Return the result object, that has been received from the functions invocation.</li>
	/// </ol>
	/// @param <T> The result type (both the functions, and this method's.)
	/// @param function The function, which is being invoked to compute the result. The function will receive the
	/// hidden object.
	/// @return The result object, which has been returned by the functions invocation.
	/// @throws IllegalStateException The result object would be, in fact, the hidden object. This would extend
	/// access to the hidden object beyond this methods lifetime and will therefore be prevented.
	/// @see #acceptReadLocked(FailableConsumer)
	/// @see #applyWriteLocked(FailableFunction)
	pub fn apply_write_locked<T>(&self, function: &crate::org::apache::commons::lang3::function::failable_function::FailableFunction) -> T {
		return self.lock_apply_unlock(self.write_lock_supplier, function);
	}

	/// Gets the lock.
	/// @return the lock.
	pub fn get_lock(&self) -> L {
		return self.lock;
	}

	/// Gets the guarded object.
	/// @return the object.
	pub fn get_object(&self) -> O {
		return self.object;
	}

	/// This method provides the default implementation for {@link #acceptReadLocked(FailableConsumer)}, and
	/// {@link #acceptWriteLocked(FailableConsumer)}.
	/// @param lockSupplier A supplier for the lock. (This provides, in fact, a long, because a {@link StampedLock} is used
	/// internally.)
	/// @param consumer The consumer, which is to be given access to The object to protect, which will be passed
	/// as a parameter.
	/// @see #acceptReadLocked(FailableConsumer)
	/// @see #acceptWriteLocked(FailableConsumer)
	fn lock_accept_unlock(&self, lock_supplier: &java::util::function::Supplier, consumer: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer) {
		/* final */ let lock: Lock = Objects::requireNonNull(&Suppliers::get(lock_supplier), "lock");
		lock.lock();
		let r0 = 'try0: {
			Failable::accept(consumer, self.object);
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) => (),
			Ok(_) => (),
		}
		lock.unlock();

	}

	/// This method provides the actual implementation for {@link #applyReadLocked(FailableFunction)}, and
	/// {@link #applyWriteLocked(FailableFunction)}.
	/// @param <T> The result type (both the functions, and this method's.)
	/// @param lockSupplier A supplier for the lock. (This provides, in fact, a long, because a {@link StampedLock} is used
	/// internally.)
	/// @param function The function, which is being invoked to compute the result object. This function will receive
	/// The object to protect as a parameter.
	/// @return The result object, which has been returned by the functions invocation.
	/// @throws IllegalStateException The result object would be, in fact, the hidden object. This would extend
	/// access to the hidden object beyond this methods lifetime and will therefore be prevented.
	/// @see #applyReadLocked(FailableFunction)
	/// @see #applyWriteLocked(FailableFunction)
	fn lock_apply_unlock<T>(&self, lock_supplier: &java::util::function::Supplier, function: &crate::org::apache::commons::lang3::function::failable_function::FailableFunction) -> T {
		/* final */ let lock: Lock = Objects::requireNonNull(&Suppliers::get(lock_supplier), "lock");
		lock.lock();
		let r0 = 'try0: {
			return Failable::apply(function, self.object);
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) => (),
			Ok(_) => {
				return Failable::apply(function, self.object);
			}
		}
		lock.unlock();

	}
}

/// Builds {@link LockVisitor} instances.
/// @param <O> the wrapped object type.
/// @param <L> the wrapped lock type.
/// @param <B> the builder type.
/// @since 3.18.0
pub struct LVBuilder<O, L, B> {
	base: crate::org::apache::commons::lang3::builder::abstract_supplier::AbstractSupplier,
	lock: L,
	object: O,
	read_lock_supplier: java::util::function::Supplier,
	write_lock_supplier: java::util::function::Supplier,
}

impl<O, L, B> LVBuilder {
	pub fn new() -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LVBuilder {
		let mut self_ = LVBuilder {
			base: crate::org::apache::commons::lang3::builder::abstract_supplier::AbstractSupplier::new(),
			lock: null,
			object: null,
			read_lock_supplier: null,
			write_lock_supplier: null,
		};
	// empty
		self_
	}

	pub fn get(&self) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LockVisitor {
		return LockVisitor::new(self);
	}

	fn get_read_lock_supplier(&self) -> java::util::function::Supplier {
		return self.read_lock_supplier;
	}

	fn get_write_lock_supplier(&self) -> java::util::function::Supplier {
		return self.write_lock_supplier;
	}

	/// Set the lock used from accept methods.
	/// @param lock the lock.
	/// @return {@code this} instance.
	pub fn set_lock(&mut self, lock: L) -> B {
		self.lock = lock;
		return self.as_this();
	}

	/// Set the resource.
	/// @param object the resource.
	/// @return {@code this} instance.
	pub fn set_object(&mut self, object: O) -> B {
		self.object = object;
		return self.as_this();
	}

	/// Supplies the read lock.
	/// @param readLockSupplier Supplies the read lock.
	/// @return {@code this} instance.
	pub fn set_read_lock_supplier(&mut self, read_lock_supplier: &java::util::function::Supplier) -> B {
		self.readLockSupplier = read_lock_supplier;
		return self.as_this();
	}

	/// Supplies the write lock.
	/// @param writeLockSupplier Supplies the write lock.
	/// @return {@code this} instance.
	pub fn set_write_lock_supplier(&mut self, write_lock_supplier: &java::util::function::Supplier) -> B {
		self.writeLockSupplier = write_lock_supplier;
		return self.as_this();
	}
}

impl<O, L, B> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for LVBuilder<O, L, B> {}

/// Wraps a {@link ReadWriteLock} and object to protect. To access the object, use the methods {@link #acceptReadLocked(FailableConsumer)},
/// {@link #acceptWriteLocked(FailableConsumer)}, {@link #applyReadLocked(FailableFunction)}, and {@link #applyWriteLocked(FailableFunction)}. The visitor
/// holds the lock while the consumer or function is called.
/// @param <O> The type of the object to protect.
/// @see LockingVisitors#create(Object, ReadWriteLock)
pub struct ReadWriteLockVisitor<O> {
	base: crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LockVisitor,
}

impl<O> ReadWriteLockVisitor {
	/// Creates a new builder.
	/// @param <O> the wrapped object type.
	/// @return a new builder.
	/// @since 3.18.0
	pub fn builder<O>() -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::Builder {
		return Builder::new();
	}

	fn new(builder: &crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::Builder) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::ReadWriteLockVisitor {
		let mut self_ = ReadWriteLockVisitor {
			base: LockVisitor::new(builder),
		};
		self_
	}

	fn new(object: O, read_write_lock: &java::util::concurrent::locks::ReadWriteLock) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::ReadWriteLockVisitor {
		let mut self_ = ReadWriteLockVisitor {
			base: LockVisitor::new(object, read_write_lock, readWriteLock::readLock, readWriteLock::writeLock),
		};
		self_
	}
}

/// Builds {@link LockVisitor} instances.
/// @param <O> the wrapped object type.
/// @since 3.18.0
pub struct Builder<O> {
	base: crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LVBuilder,
}

impl<O> Builder {
	pub fn new() -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::Builder {
		let mut self_ = Builder {
			base: crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LVBuilder::new(),
		};
	// empty
		self_
	}

	pub fn get(&self) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::ReadWriteLockVisitor {
		return ReadWriteLockVisitor::new(self);
	}

	pub fn set_lock(&mut self, read_write_lock: &java::util::concurrent::locks::ReadWriteLock) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::Builder {
		self.set_read_lock_supplier(readWriteLock::readLock);
		self.set_write_lock_supplier(readWriteLock::writeLock);
		return self.base.set_lock(read_write_lock);
	}
}

impl<O> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for Builder<O> {}

/// Wraps a {@link ReentrantLock} and object to protect. To access the object, use the methods {@link #acceptReadLocked(FailableConsumer)},
/// {@link #acceptWriteLocked(FailableConsumer)}, {@link #applyReadLocked(FailableFunction)}, and {@link #applyWriteLocked(FailableFunction)}. The visitor
/// holds the lock while the consumer or function is called.
/// @param <O> The type of the object to protect.
/// @see LockingVisitors#reentrantLockVisitor(Object)
/// @since 3.18.0
pub struct ReentrantLockVisitor<O> {
	base: crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LockVisitor,
}

impl<O> ReentrantLockVisitor {
	/// Creates a new builder.
	/// @param <O> the wrapped object type.
	/// @return a new builder.
	/// @since 3.18.0
	pub fn builder<O>() -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::Builder {
		return Builder::new();
	}

	fn new(builder: &crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::Builder) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::ReentrantLockVisitor {
		let mut self_ = ReentrantLockVisitor {
			base: LockVisitor::new(builder),
		};
		self_
	}

	fn new(object: O, reentrant_lock: &java::util::concurrent::locks::ReentrantLock) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::ReentrantLockVisitor {
		let mut self_ = ReentrantLockVisitor {
			base: LockVisitor::new(object, reentrant_lock, || reentrant_lock, || reentrant_lock),
		};
		self_
	}
}

/// Builds {@link LockVisitor} instances.
/// @param <O> the wrapped object type.
/// @since 3.18.0
pub struct Builder<O> {
	base: crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LVBuilder,
}

impl<O> Builder {
	pub fn new() -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::Builder {
		let mut self_ = Builder {
			base: crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LVBuilder::new(),
		};
	// empty
		self_
	}

	pub fn get(&self) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::ReentrantLockVisitor {
		return ReentrantLockVisitor::new(self);
	}

	pub fn set_lock(&mut self, reentrant_lock: &java::util::concurrent::locks::ReentrantLock) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::Builder {
		self.set_read_lock_supplier(|| reentrant_lock);
		self.set_write_lock_supplier(|| reentrant_lock);
		return self.base.set_lock(reentrant_lock);
	}
}

impl<O> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for Builder<O> {}

/// Wraps a {@link StampedLock} and object to protect. To access the object, use the methods {@link #acceptReadLocked(FailableConsumer)},
/// {@link #acceptWriteLocked(FailableConsumer)}, {@link #applyReadLocked(FailableFunction)}, and {@link #applyWriteLocked(FailableFunction)}. The visitor
/// holds the lock while the consumer or function is called.
/// @param <O> The type of the object to protect.
/// @see LockingVisitors#stampedLockVisitor(Object)
pub struct StampedLockVisitor<O> {
	base: crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LockVisitor,
}

impl<O> StampedLockVisitor {
	/// Creates a new builder.
	/// @param <O> the wrapped object type.
	/// @return a new builder.
	/// @since 3.18.0
	pub fn builder<O>() -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::Builder {
		return Builder::new();
	}

	fn new(builder: &crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::Builder) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::StampedLockVisitor {
		let mut self_ = StampedLockVisitor {
			base: LockVisitor::new(builder),
		};
		self_
	}

	fn new(object: O, stamped_lock: &java::util::concurrent::locks::StampedLock) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::StampedLockVisitor {
		let mut self_ = StampedLockVisitor {
			base: LockVisitor::new(object, stamped_lock, stampedLock::asReadLock, stampedLock::asWriteLock),
		};
		self_
	}
}

/// Builds {@link LockVisitor} instances.
/// @param <O> the wrapped object type.
/// @since 3.18.0
pub struct Builder<O> {
	base: crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LVBuilder,
}

impl<O> Builder {
	pub fn new() -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::Builder {
		let mut self_ = Builder {
			base: crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::LVBuilder::new(),
		};
	// empty
		self_
	}

	pub fn get(&self) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::StampedLockVisitor {
		return StampedLockVisitor::new(self);
	}

	pub fn set_lock(&mut self, stamped_lock: &java::util::concurrent::locks::StampedLock) -> crate::org::apache::commons::lang3::concurrent::locks::locking_visitors::Builder {
		self.set_read_lock_supplier(stampedLock::asReadLock);
		self.set_write_lock_supplier(stampedLock::asWriteLock);
		return self.base.set_lock(stamped_lock);
	}
}

impl<O> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for Builder<O> {}