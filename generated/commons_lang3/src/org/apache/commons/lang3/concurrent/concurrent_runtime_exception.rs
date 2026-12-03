/// An exception class used for reporting runtime error conditions related to
/// accessing data of background tasks.
/// <p>
/// This class is an analogue of the {@link ConcurrentException} exception class.
/// However, it is a runtime exception and thus does not need explicit catch
/// clauses. Some methods of {@link ConcurrentUtils} throw {@code
/// ConcurrentRuntimeException} exceptions rather than
/// {@link ConcurrentException} exceptions. They can be used by client code that
/// does not want to be bothered with checked exceptions.
/// </p>
/// @since 3.0
pub struct ConcurrentRuntimeException {
	base: java::lang::RuntimeException,
}

impl ConcurrentRuntimeException {
	const serialVersionUID: i64 = -6582182735562919670;

	fn new() -> crate::org::apache::commons::lang3::concurrent::concurrent_runtime_exception::ConcurrentRuntimeException {
		let mut self_ = ConcurrentRuntimeException {
			base: java::lang::RuntimeException::new(),
		};
		self_
	}

	pub fn new(msg: &java::lang::String, cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::concurrent::concurrent_runtime_exception::ConcurrentRuntimeException {
		let mut self_ = ConcurrentRuntimeException {
			base: RuntimeException::new(msg, &ConcurrentUtils::checked_exception(cause)),
		};
		self_
	}

	pub fn new(cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::concurrent::concurrent_runtime_exception::ConcurrentRuntimeException {
		let mut self_ = ConcurrentRuntimeException {
			base: RuntimeException::new(&ConcurrentUtils::checked_exception(cause)),
		};
		self_
	}
}

impl java::io::Serializable for ConcurrentRuntimeException {}