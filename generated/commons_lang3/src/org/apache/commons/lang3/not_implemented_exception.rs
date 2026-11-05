/// Thrown to indicate that a block of code has not been implemented.
/// This exception supplements {@link UnsupportedOperationException}
/// by providing a more semantically rich description of the problem.
/// <p>{@link NotImplementedException} represents the case where the
/// author has yet to implement the logic at this point in the program.
/// This can act as an exception based TODO tag.</p>
/// <pre>
/// public void foo() {
/// try {
/// // do something that throws an Exception
/// } catch (Exception ex) {
/// // don't know what to do here yet
/// throw new NotImplementedException("TODO", ex);
/// }
/// }
/// </pre>
/// This class was originally added in Lang 2.0, but removed in 3.0.
/// @since 3.2
pub struct NotImplementedException {
	base: java::lang::UnsupportedOperationException,
	code: java::lang::String,
}

impl NotImplementedException {
	const serialVersionUID: i64 = 20131021;

	pub fn new() -> crate::org::apache::commons::lang3::not_implemented_exception::NotImplementedException {
		let mut self_ = NotImplementedException {
			base: java::lang::UnsupportedOperationException::new(),
			code: null,
		};

		self_.code = null;
		self_
	}

	pub fn new(message: &java::lang::String) -> crate::org::apache::commons::lang3::not_implemented_exception::NotImplementedException {
		let mut self_ = NotImplementedException::new(message, null as String);
		self_
	}

	pub fn new(message: &java::lang::String, code: &java::lang::String) -> crate::org::apache::commons::lang3::not_implemented_exception::NotImplementedException {
		let mut self_ = NotImplementedException {
			base: UnsupportedOperationException::new(message),
			code: null,
		};

		self_.code = code;
		self_
	}

	pub fn new(message: &java::lang::String, cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::not_implemented_exception::NotImplementedException {
		let mut self_ = NotImplementedException::new(message, cause, null);
		self_
	}

	pub fn new(message: &java::lang::String, cause: &java::lang::Throwable, code: &java::lang::String) -> crate::org::apache::commons::lang3::not_implemented_exception::NotImplementedException {
		let mut self_ = NotImplementedException {
			base: UnsupportedOperationException::new(message, cause),
			code: null,
		};

		self_.code = code;
		self_
	}

	pub fn new(cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::not_implemented_exception::NotImplementedException {
		let mut self_ = NotImplementedException::new(cause, null);
		self_
	}

	pub fn new(cause: &java::lang::Throwable, code: &java::lang::String) -> crate::org::apache::commons::lang3::not_implemented_exception::NotImplementedException {
		let mut self_ = NotImplementedException {
			base: UnsupportedOperationException::new(cause),
			code: null,
		};

		self_.code = code;
		self_
	}

	/// Obtain the not implemented code. This is an unformatted piece of text intended to point to
	/// further information regarding the lack of implementation. It might, for example, be an issue
	/// tracker ID or a URL.
	/// @return a code indicating a resource for more information regarding the lack of implementation
	pub fn get_code(&self) -> java::lang::String {
		return self.code;
	}
}

impl java::io::Serializable for NotImplementedException {}