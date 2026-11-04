use java::util::LinkedHashSet;
use java::util::Set;

/// /// Collects diagnostic messages during the pipeline and mirrors them to
/// /// stderr. Every message is recorded as a single line: javaparser's resolution
/// /// exceptions embed whole node dumps, which otherwise turn one diagnostic into
/// /// hundreds of lines. The collected lines are what {@link JavaTranspiler}
/// /// writes into {@link LOG_FILE} beside the generated sources.
pub struct Diagnostics {
	seen: java::util::Set,
}

impl Diagnostics {
	pub const LOG_FILE: java::lang::String = "stderr.log";

	pub const MESSAGE_LIMIT: i32 = 400;

	/// /// Prints the message to stderr the first time this message is seen; later
	/// /// duplicates are recorded but not printed.
	pub fn error(&self, message: &java::lang::String) {
		let printed: String = crate::java2rust::diagnostics::Diagnostics::one_line(message);
		if self.seen.add(printed) {
			System::err.println(printed);
		}
	}

	/// /// Prints the message to stderr on every call (no deduplication); the printed
	/// /// line is stored once.
	pub fn error_every_time(&self, message: &java::lang::String) {
		self.seen.add(&crate::java2rust::diagnostics::Diagnostics::one_line(message));
		System::err.println(&crate::java2rust::diagnostics::Diagnostics::one_line(message));
	}

	/// /// The collected diagnostics, one message per line.
	pub fn log(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		for message in self.seen {
			sb.append(message).append('\n');
		}
		return sb.toString();
	}

	/// /// The printed form of a message: whitespace runs — including a dumped node's
	/// /// newlines — collapse to single spaces, and anything past {@link MESSAGE_LIMIT}
	/// /// is replaced by an ellipsis.
	fn one_line(message: &java::lang::String) -> java::lang::String {
		let line: String = message.strip().replaceAll("\\s+", " ");
		if line.length() <= self.MESSAGE_LIMIT {
			return line;
		}
		return line.substring(0, self.MESSAGE_LIMIT) + "…";
	}
}