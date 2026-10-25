use crate::com::github::javaparser::ast::expr::SwitchExpr;
use crate::com::github::javaparser::ast::stmt::SwitchEntry;
use crate::com::github::javaparser::ast::validator::ProblemReporter;
use crate::com::github::javaparser::ast::validator::TypedValidator;

pub struct SwitchExprValidator;

impl SwitchExprValidator {
	pub fn accept(&self, node: &com::github::javaparser::ast::expr::switch_expr::SwitchExpr, reporter: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		self.validate_has_result_expressions(node, reporter);
	}

	/// "It is a compile-time error if a switch expression has no result expressions." (JLS 15.28.1)
	/// A result expression is a non-throwing switch rule - if all switch rules throw,
	/// there are no result expressions.
	fn validate_has_result_expressions(&self, n: &com::github::javaparser::ast::expr::switch_expr::SwitchExpr, reporter: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		let all_throw: bool = n.get_entries().stream().allMatch(|entry| entry.get_type() == SwitchEntry::Type::THROWS_STATEMENT);
		if all_throw {
			reporter.report(n, "Switch expression does not have any result expressions.");
		}
	}
}

impl com::github::javaparser::ast::validator::typed_validator::TypedValidator for SwitchExprValidator {}

impl /* Java */ java::util::function::BiConsumer /**/ for SwitchExprValidator {}