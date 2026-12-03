use javaparser_core::com::github::javaparser::ast::expr::match_all_pattern_expr::MatchAllPatternExpr::UNNAMED_PLACEHOLDER;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::expr;
use javaparser_core::com::github::javaparser::ast::visitor::generic_visitor_with_defaults::GenericVisitorWithDefaults;
use java::util;

pub trait PatternVariableVisitor: crate::com::github::javaparser::ast::visitor::generic_visitor_with_defaults::GenericVisitorWithDefaults {}

pub struct PatternVariableVisitor {
	base: crate::com::github::javaparser::ast::visitor::generic_visitor_with_defaults::GenericVisitorWithDefaults,
}

impl crate::com::github::javaparser::ast::visitor::generic_visitor_with_defaults::GenericVisitorWithDefaults for PatternVariableVisitor {
	fn default_action(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult { PatternVariableResult::new() }
	fn default_action(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult { PatternVariableResult::new() }
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
	fn visit(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, unused: &java::lang::Void) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::And) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_and(expression);
		}
		if expression.get_operator().equals(javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Or) {
			return crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor::get_variables_introduced_by_or(expression);
		}
		return PatternVariableResult::new();
	}
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor for PatternVariableVisitor {

}

impl PatternVariableVisitor {
	/// The following rules apply to a conditional-and expression a && b:
	/// - A pattern variable is introduced by a && b when true iff either
	/// (i) it is introduced by a when true or
	/// (ii) it is introduced by b when true.
	/// It should be noted that there is no rule for introducing a pattern variable by a && b when false.
	/// This is because it cannot be determined at compile time which operand will evaluate to false.
	/// https://docs.oracle.com/javase/specs/jls/se22/html/jls-6.html#jls-6.3.1.1
	fn get_variables_introduced_by_and(expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		let variable_visitor: PatternVariableVisitor = PatternVariableVisitor::new();
		let introduced_by_left: PatternVariableResult = expression.get_left().accept(variable_visitor, null);
		let introduced_by_right: PatternVariableResult = expression.get_right().accept(variable_visitor, null);
		introduced_by_left.add_variables_introduced_if_true(&introduced_by_right.get_variables_introduced_if_true());
		introduced_by_left.clear_variables_introduced_if_false();
		return introduced_by_left;
	}

	/// The following rules apply to a conditional-or expression a || b:
	/// - A pattern variable is introduced by a || b when false iff either
	/// (i) it is introduced by a when false or
	/// (ii) it is introduced by b when false.
	/// It should be noted that there is no rule for introducing a pattern variable by a || b when true.
	/// This is because it cannot be determined at compile time which operand will evaluate to true.
	/// https://docs.oracle.com/javase/specs/jls/se22/html/jls-6.html#jls-6.3.1.2
	fn get_variables_introduced_by_or(expression: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		let variable_visitor: PatternVariableVisitor = PatternVariableVisitor::new();
		let introduced_by_left: PatternVariableResult = expression.get_left().accept(variable_visitor, null);
		let introduced_by_right: PatternVariableResult = expression.get_right().accept(variable_visitor, null);
		introduced_by_left.add_variables_introduced_if_false(&introduced_by_right.get_variables_introduced_if_false());
		introduced_by_left.clear_variables_introduced_if_true();
		return introduced_by_left;
	}

	/// The following rules apply to a logical complement expression !a:
	/// - A pattern variable is introduced by !a when true iff it is introduced by a when false.
	/// - A pattern variable is introduced by !a when false iff it is introduced by a when true.
	/// https://docs.oracle.com/javase/specs/jls/se22/html/jls-6.html#jls-6.3.1.3
	fn get_variables_introduced_by_logical_complement(unary_expr: &javaparser_core::com::github::javaparser::ast::expr::unary_expr::UnaryExpr) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult {
		let variable_visitor: PatternVariableVisitor = PatternVariableVisitor::new();
		let introduced_by_child: PatternVariableResult = unary_expr.get_expression().accept(variable_visitor, null);
		introduced_by_child.swap_true_and_false();
		return introduced_by_child;
	}
}

impl crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor for PatternVariableVisitor {}