use crate::com::github::javaparser::utils::*;
use java::lang::*;
use java::util::Optional;

/// A representation of line endings, that can be used throughout the codebase.
/// <br>This is to replace {@code Utils.EOL} which is not explicit in representing the system's EOL character.
/// <br>It also exposes helper methods for, e.g., detection of the line ending of a given string.
/// @author Roger Howell
/// @see <a href="https://github.com/javaparser/javaparser/issues/2647">https://github.com/javaparser/javaparser/issues/2647</a>
pub enum LineSeparator {
	Cr,
	Lf,
	Crlf,
	System,
	Arbitrary,
	Mixed,
	Unknown,
	None
}

impl LineSeparator {
	pub fn text(self) -> String {
		match self {
			LineSeparator::Cr => "\r",
			LineSeparator::Lf => "\n",
			LineSeparator::Crlf => "\r\n",
			LineSeparator::System => System::getProperty("line.separator"),
			LineSeparator::Arbitrary => "\n",
			LineSeparator::Mixed => "",
			LineSeparator::Unknown => "",
			LineSeparator::None => "",
		}
	}

	pub fn description(self) -> String {
		match self {
			LineSeparator::Cr => "CR (\\r)",
			LineSeparator::Lf => "LF (\\n)",
			LineSeparator::Crlf => "CRLF (\\r\\n)",
			LineSeparator::System => "SYSTEM : (" + System::getProperty("line.separator").replace("\r", "\\r").replace("\n", "\\n") + ")",
			LineSeparator::Arbitrary => "ARBITRARY (\\n)",
			LineSeparator::Mixed => "MIXED",
			LineSeparator::Unknown => "UNKNOWN",
			LineSeparator::None => "NONE",
		}
	}
}