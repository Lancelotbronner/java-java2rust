use crate::com::github::javaparser::utils::Utils::assertNotNull;
use java::util::Collections::singletonList;
use crate::com::github::javaparser::utils::LineSeparator;
use java::util::List;

/// Thrown when parsing problems occur during parsing with the static methods on JavaParser.
pub struct ParseProblemException {
	problems: Vec<com::github::javaparser::problem::Problem>,
}

impl ParseProblemException {
	pub fn new(problems: Vec<com::github::javaparser::problem::Problem>) /* thrown(java.lang.AssertionError) */ -> com::github::javaparser::parse_problem_exception::ParseProblemException {
		super(&com::github::javaparser::parse_problem_exception::ParseProblemException::create_message(&com::github::javaparser::utils::utils::Utils::assert_not_null(problems)?));
		self.problems = problems;
	}

	pub fn new(throwable: &/* Java */ java::lang::Throwable /**/) -> com::github::javaparser::parse_problem_exception::ParseProblemException {
		this(&/* Java */ java::util::Collections /**/::singletonList(Problem::new(&throwable.getMessage(), null, throwable)));
	}

	fn create_message(problems: Vec<com::github::javaparser::problem::Problem>) -> String {
		let message: StringBuilder = StringBuilder::new();
		for problem in problems {
			message.append(&problem.to_string()).append(LineSeparator::SYSTEM);
		}
		return message.toString();
	}

	pub fn get_problems(&self) -> Vec<com::github::javaparser::problem::Problem> {
		return self.problems;
	}
}

impl /* Java */ java::io::Serializable /**/ for ParseProblemException {}