use crate::com::github::javaparser::*;
use java::lang::*;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use java::util::Collections::singletonList;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use java::util::List;

/// Thrown when parsing problems occur during parsing with the static methods on JavaParser.
pub struct ParseProblemException {
	base: RuntimeException,
	problems: List,
}

impl ParseProblemException {
	pub fn new(problems: &List) /* thrown(java.lang.AssertionError) */ -> ParseProblemException {
		let mut self_ = ParseProblemException {
			base: RuntimeException::new(&ParseProblemException::create_message(&crate::com::github::javaparser::utils::utils::Utils::assert_not_null(problems)?)),
			problems: null,
		};

		self_.problems = problems;
		self_
	}

	pub fn new(throwable: &Throwable) -> ParseProblemException {
		ParseProblemException::new(&java::util::Collections::singletonList(Problem::new(&throwable.getMessage(), null, throwable)))
	}

	fn create_message(problems: &List) -> String {
		let message: StringBuilder = StringBuilder::new();
		for problem in problems {
			message.append(&problem.to_string()).append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
		}
		return message.toString();
	}

	pub fn get_problems(&self) -> List {
		return self.problems;
	}
}

impl java::io::Serializable for ParseProblemException {}