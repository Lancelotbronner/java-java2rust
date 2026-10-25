/// Exception thrown when a clone cannot be created. In contrast to
/// {@link CloneNotSupportedException} this is a {@link RuntimeException}.
/// @since 3.0
pub struct CloneFailedException;

impl CloneFailedException {
	static serialVersionUID: i64 = 20091223;

	pub fn new(message: String) -> org::apache::commons::lang3::exception::clone_failed_exception::CloneFailedException {
		super(message);
	}

	pub fn new(message: String, cause: &/* Java */ java::lang::Throwable /**/) -> org::apache::commons::lang3::exception::clone_failed_exception::CloneFailedException {
		super(message, cause);
	}

	pub fn new(cause: &/* Java */ java::lang::Throwable /**/) -> org::apache::commons::lang3::exception::clone_failed_exception::CloneFailedException {
		super(cause);
	}
}

impl /* Java */ java::io::Serializable /**/ for CloneFailedException {}