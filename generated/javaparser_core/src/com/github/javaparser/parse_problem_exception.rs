use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use java::util::Collections::singletonList;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use java::util::List;

/// Thrown when parsing problems occur during parsing with the static methods on JavaParser.
pub struct ParseProblemException {
	base: java::lang::RuntimeException,
	problems: java::util::List,
}

impl ParseProblemException {
	pub fn new(problems: &java::util::List) /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::parse_problem_exception::ParseProblemException {
		let mut self_ = ParseProblemException {
			base: RuntimeException::new(&crate::com::github::javaparser::parse_problem_exception::ParseProblemException::create_message(&crate::com::github::javaparser::utils::utils::Utils::assert_not_null(problems)?)),
			problems: null,
		};

		self_.problems = problems;
		self_
	}

	pub fn new(throwable: &java::lang::Throwable) -> crate::com::github::javaparser::parse_problem_exception::ParseProblemException {
		let mut self_ = ParseProblemException::new(&java::util::Collections::singletonList(Problem::new(&throwable.getMessage(), null, throwable)));
		self_
	}

	fn create_message(problems: &java::util::List) -> java::lang::String {
		let message: StringBuilder = StringBuilder::new();
		for problem in problems {
			message.append(&problem.to_string()).append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
		}
		return message.toString();
	}

	pub fn get_problems(&self) -> java::util::List {
		return self.problems;
	}
}

impl java::io::Serializable for ParseProblemException {}