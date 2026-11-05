use java::util::concurrent::ExecutionException;

/// An exception class used for reporting error conditions related to accessing data of background tasks.
/// <p>
/// The purpose of this exception class is analogous to the default JDK exception class {@link ExecutionException}, i.e.
/// it wraps an exception that occurred during the execution of a task. However, in contrast to
/// {@link ExecutionException}, it wraps only checked exceptions. Runtime exceptions are thrown directly.
/// </p>
/// @since 3.0
pub struct ConcurrentException {
	base: java::lang::Exception,
}

impl ConcurrentException {
	const serialVersionUID: i64 = 6622707671812226130;

	fn new() -> crate::org::apache::commons::lang3::concurrent::concurrent_exception::ConcurrentException {
		let mut self_ = ConcurrentException {
			base: java::lang::Exception::new(),
		};
		self_
	}

	pub fn new(message: &java::lang::String) -> crate::org::apache::commons::lang3::concurrent::concurrent_exception::ConcurrentException {
		let mut self_ = ConcurrentException {
			base: Exception::new(message),
		};
		self_
	}

	pub fn new(msg: &java::lang::String, cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::concurrent::concurrent_exception::ConcurrentException {
		let mut self_ = ConcurrentException {
			base: Exception::new(msg, &ConcurrentUtils::checked_exception(cause)),
		};
		self_
	}

	pub fn new(cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::concurrent::concurrent_exception::ConcurrentException {
		let mut self_ = ConcurrentException {
			base: Exception::new(&ConcurrentUtils::checked_exception(cause)),
		};
		self_
	}
}

impl java::io::Serializable for ConcurrentException {}