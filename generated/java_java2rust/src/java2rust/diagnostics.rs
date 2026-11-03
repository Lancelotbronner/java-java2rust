use java::util::LinkedHashSet;
use java::util::Set;

/// /// Collects diagnostic messages during the pipeline and mirrors them to
/// /// stderr, preserving the pre-existing per-site behavior. The collected set
/// /// is what {@link JavaTranspiler} writes into {@link LOG_FILE} beside the
/// /// generated sources.
pub struct Diagnostics {
	seen: java::util::Set,
}

impl Diagnostics {
	pub const LOG_FILE: java::lang::String = "stderr.log";

	/// /// Prints the message to stderr the first time this exact message is
	/// /// seen; later duplicates are recorded but not printed.
	pub fn error(&self, message: &java::lang::String) {
		if self.seen.add(message) {
			System::err.println(message);
		}
	}

	/// /// Prints the message to stderr on every call (no deduplication);
	/// /// duplicates are recorded once.
	pub fn error_every_time(&self, message: &java::lang::String) {
		self.seen.add(message);
		System::err.println(message);
	}

	/// /// The collected diagnostics, one message per line.
	pub fn log(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		for message in self.seen {
			sb.append(message).append('\n');
		}
		return sb.toString();
	}
}