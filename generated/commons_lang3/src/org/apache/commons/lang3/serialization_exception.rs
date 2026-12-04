/// Exception thrown when the Serialization process fails.
/// <p>The original error is wrapped within this one.</p>
/// <p>#NotThreadSafe# because Throwable is not thread-safe</p>
/// @since 1.0
pub struct SerializationException {
	base: java::lang::RuntimeException,
}

impl SerializationException {
	const serialVersionUID: i64 = 4029025366392702726;

	pub fn new() -> crate::org::apache::commons::lang3::serialization_exception::SerializationException {
		SerializationException {
			base: java::lang::RuntimeException::new(),
		}
	}

	pub fn new(msg: &java::lang::String) -> crate::org::apache::commons::lang3::serialization_exception::SerializationException {
		SerializationException {
			base: RuntimeException::new(msg),
		}
	}

	pub fn new(msg: &java::lang::String, cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::serialization_exception::SerializationException {
		SerializationException {
			base: RuntimeException::new(msg, cause),
		}
	}

	pub fn new(cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::serialization_exception::SerializationException {
		SerializationException {
			base: RuntimeException::new(cause),
		}
	}
}

impl java::io::Serializable for SerializationException {}