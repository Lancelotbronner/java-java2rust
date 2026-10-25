use java::util::concurrent::ExecutionException;

/// An exception class used for reporting error conditions related to accessing data of background tasks.
/// <p>
/// The purpose of this exception class is analogous to the default JDK exception class {@link ExecutionException}, i.e.
/// it wraps an exception that occurred during the execution of a task. However, in contrast to
/// {@link ExecutionException}, it wraps only checked exceptions. Runtime exceptions are thrown directly.
/// </p>
/// @since 3.0
pub struct ConcurrentException;

impl ConcurrentException {
	static serialVersionUID: i64 = 6622707671812226130;

	fn new() -> org::apache::commons::lang3::concurrent::concurrent_exception::ConcurrentException {}

	pub fn new(message: String) -> org::apache::commons::lang3::concurrent::concurrent_exception::ConcurrentException {
		super(message);
	}

	pub fn new(msg: String, cause: &/* Java */ java::lang::Throwable /**/) -> org::apache::commons::lang3::concurrent::concurrent_exception::ConcurrentException {
		super(msg, &ConcurrentUtils::checked_exception(cause));
	}

	pub fn new(cause: &/* Java */ java::lang::Throwable /**/) -> org::apache::commons::lang3::concurrent::concurrent_exception::ConcurrentException {
		super(&ConcurrentUtils::checked_exception(cause));
	}
}

impl /* Java */ java::io::Serializable /**/ for ConcurrentException {}