use crate::com::github::javaparser::ast::validator::*;
use java::lang::*;
use crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f;
use crate::com::github::javaparser::problem::Problem;
use crate::com::github::javaparser::token_range::TokenRange;
use crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange;
use crate::com::github::javaparser::ast::validator::language_level_validations::upgrade_java_message::UpgradeJavaMessage;
use java::util::function::Consumer;

/// A simple interface where validators can report found problems.
pub struct ProblemReporter {
	problem_consumer: Consumer,
}

impl ProblemReporter {
	pub fn new(problem_consumer: &Consumer) -> ProblemReporter {
		let mut self_ = ProblemReporter {
			problem_consumer: null,
		};

		self_.problemConsumer = problem_consumer;
		self_
	}

	/// Report a problem.
	/// @param message description of the problem
	/// @param node the node in which the problem occurred, used to find the Range of the problem.
	pub fn report(&self, node: &NodeWithTokenRange, message: &UpgradeJavaMessage, args: &[Object]) {
		self.report(&node.get_token_range().orElse(null), &message.to_string(), args);
	}

	/// Report a problem.
	/// @param message description of the problem
	/// @param node the node in which the problem occurred, used to find the Range of the problem.
	pub fn report(&self, node: &NodeWithTokenRange, message: &String, args: &[Object]) {
		self.report(&node.get_token_range().orElse(null), message, args);
	}

	pub fn report(&self, range: &TokenRange, message: &String, args: &[Object]) {
		self.problem_consumer.accept(Problem::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f(message, args), range, null));
	}
}