use java::util::LinkedHashSet;
use java::util::Set;

/// /// Collects diagnostic messages during the pipeline and mirrors them to
/// /// stderr, preserving the pre-existing per-site behavior.
pub struct Diagnostics {
	seen: HashSet<String>,
}

impl Diagnostics {
	/// /// Prints the message to stderr the first time this exact message is
	/// /// seen; later duplicates are recorded but not printed.
	pub fn error(&self, message: String) {
		if self.seen.add(message) {
			System::err.println(message);
		}
	}

	/// /// Prints the message to stderr on every call (no deduplication).
	pub fn error_every_time(&self, message: String) {
		System::err.println(message);
	}
}