use crate::com::github::javaparser::*;
use java::lang::*;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use java::util::Comparator;
use java::util::Optional;

/// A problem that was encountered during parsing.
pub struct Problem {
	message: String,
	location: TokenRange,
	cause: Throwable,
}

impl Problem {
	pub fn new(message: &String, location: &TokenRange, cause: &Throwable) /* thrown(java.lang.AssertionError) */ -> Problem {
		let mut self_ = Problem {
			message: null,
			location: null,
			cause: null,
		};

		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(message)?;
		self_.message = message;
		self_.location = location;
		self_.cause = cause;
		self_
	}

	pub fn to_string(&self) -> String {
		/* final */ let str: StringBuilder = StringBuilder::new(&self.get_verbose_message());
		if self.cause != null {
			str.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System).append("Problem stacktrace : ").append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
			for i in 0..self.cause.getStackTrace().length {
				let ste: StackTraceElement = self.cause.getStackTrace()[i];
				str.append("  ").append(&ste.toString());
				if i + 1 != self.cause.getStackTrace().length {
					str.append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
				}
			}
		}
		return str.toString();
	}

	/// @return the message that was passed into the constructor.
	pub fn get_message(&self) -> String {
		return self.message;
	}

	/// @return the message plus location information.
	pub fn get_verbose_message(&self) -> String {
		return self.get_location().map(|l| l.get_begin().get_range().map(|r| r.begin.to_string()).orElse("(line ?,col ?)") + " " + self.message).orElse(self.message);
	}

	/// @return the location that was passed into the constructor.
	pub fn get_location(&self) -> Optional {
		return Optional::ofNullable(self.location);
	}

	/// @return the cause that was passed into the constructor.
	pub fn get_cause(&self) -> Optional {
		return Optional::ofNullable(self.cause);
	}
}

pub static PROBLEM_BY_BEGIN_POSITION: Comparator = |a, b| {
	/* final */ let a_begin: Optional = a.get_location().flatMap(|l| l.get_begin().get_range().map(|r| r.begin));
	/* final */ let b_begin: Optional = b.get_location().flatMap(|l| l.get_begin().get_range().map(|r| r.begin));
	if a_begin.isPresent() && b_begin.isPresent() {
		return a_begin.get().compare_to(&b_begin.get())?;
	}
	if a.get_location().isPresent() || b.get_location().isPresent() {
		if a.get_location().isPresent() {
			return 1;
		}
		return -1;
	}
	return 0;
};