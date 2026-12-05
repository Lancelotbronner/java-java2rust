use crate::org::apache::commons::lang3::*;
use java::lang::*;

/// Exception thrown when the Serialization process fails.
/// <p>The original error is wrapped within this one.</p>
/// <p>#NotThreadSafe# because Throwable is not thread-safe</p>
/// @since 1.0
pub struct SerializationException {
	base: RuntimeException,
}

impl SerializationException {
	const serialVersionUID: i64 = 4029025366392702726;

	pub fn new() -> SerializationException {
		SerializationException {
			base: RuntimeException::new(),
		}
	}

	pub fn new(msg: &String) -> SerializationException {
		SerializationException {
			base: RuntimeException::new(msg),
		}
	}

	pub fn new(msg: &String, cause: &Throwable) -> SerializationException {
		SerializationException {
			base: RuntimeException::new(msg, cause),
		}
	}

	pub fn new(cause: &Throwable) -> SerializationException {
		SerializationException {
			base: RuntimeException::new(cause),
		}
	}
}

impl java::io::Serializable for SerializationException {}