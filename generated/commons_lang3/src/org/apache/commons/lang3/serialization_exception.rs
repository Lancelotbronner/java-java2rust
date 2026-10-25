/// Exception thrown when the Serialization process fails.
/// <p>The original error is wrapped within this one.</p>
/// <p>#NotThreadSafe# because Throwable is not thread-safe</p>
/// @since 1.0
pub struct SerializationException;

impl SerializationException {
	static serialVersionUID: i64 = 4029025366392702726;

	pub fn new() -> org::apache::commons::lang3::serialization_exception::SerializationException {}

	pub fn new(msg: String) -> org::apache::commons::lang3::serialization_exception::SerializationException {
		super(msg);
	}

	pub fn new(msg: String, cause: &/* Java */ java::lang::Throwable /**/) -> org::apache::commons::lang3::serialization_exception::SerializationException {
		super(msg, cause);
	}

	pub fn new(cause: &/* Java */ java::lang::Throwable /**/) -> org::apache::commons::lang3::serialization_exception::SerializationException {
		super(cause);
	}
}

impl /* Java */ java::io::Serializable /**/ for SerializationException {}