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
	code: String,
}

impl NotImplementedException {
	static serialVersionUID: i64 = 20131021;

	pub fn new() -> org::apache::commons::lang3::not_implemented_exception::NotImplementedException {
		self.code = null;
	}

	pub fn new(message: String) -> org::apache::commons::lang3::not_implemented_exception::NotImplementedException {
		this(message, null as String);
	}

	pub fn new(message: String, code: String) -> org::apache::commons::lang3::not_implemented_exception::NotImplementedException {
		super(message);
		self.code = code;
	}

	pub fn new(message: String, cause: &/* Java */ java::lang::Throwable /**/) -> org::apache::commons::lang3::not_implemented_exception::NotImplementedException {
		this(message, cause, null);
	}

	pub fn new(message: String, cause: &/* Java */ java::lang::Throwable /**/, code: String) -> org::apache::commons::lang3::not_implemented_exception::NotImplementedException {
		super(message, cause);
		self.code = code;
	}

	pub fn new(cause: &/* Java */ java::lang::Throwable /**/) -> org::apache::commons::lang3::not_implemented_exception::NotImplementedException {
		this(cause, null);
	}

	pub fn new(cause: &/* Java */ java::lang::Throwable /**/, code: String) -> org::apache::commons::lang3::not_implemented_exception::NotImplementedException {
		super(cause);
		self.code = code;
	}

	/// Obtain the not implemented code. This is an unformatted piece of text intended to point to
	/// further information regarding the lack of implementation. It might, for example, be an issue
	/// tracker ID or a URL.
	/// @return a code indicating a resource for more information regarding the lack of implementation
	pub fn get_code(&self) -> String {
		return self.code;
	}
}

impl /* Java */ java::io::Serializable /**/ for NotImplementedException {}