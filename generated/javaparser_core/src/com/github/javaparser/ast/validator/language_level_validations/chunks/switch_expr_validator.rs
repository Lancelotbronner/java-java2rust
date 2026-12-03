use crate::com::github::javaparser::ast::expr::switch_expr::SwitchExpr;
use crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
use crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter;
use crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator;

pub struct SwitchExprValidator;

impl SwitchExprValidator {
	pub fn accept(&self, node: &crate::com::github::javaparser::ast::expr::switch_expr::SwitchExpr, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		self.validate_has_result_expressions(node, reporter);
	}

	/// "It is a compile-time error if a switch expression has no result expressions." (JLS 15.28.1)
	/// A result expression is a non-throwing switch rule - if all switch rules throw,
	/// there are no result expressions.
	fn validate_has_result_expressions(&self, n: &crate::com::github::javaparser::ast::expr::switch_expr::SwitchExpr, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		let all_throw: bool = n.get_entries().stream().allMatch(|entry| entry.get_type() == crate::com::github::javaparser::ast::stmt::switch_entry::Type::ThrowsStatement);
		if all_throw {
			reporter.report(n, "Switch expression does not have any result expressions.");
		}
	}
}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for SwitchExprValidator {}

impl java::util::function::BiConsumer for SwitchExprValidator {}