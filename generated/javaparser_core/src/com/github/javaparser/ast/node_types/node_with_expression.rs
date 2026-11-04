use crate::com::github::javaparser::StaticJavaParser::parseExpression;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::expr::Expression;

/// A node that has an expression in it.
pub trait NodeWithExpression<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_expression(&self) -> crate::com::github::javaparser::ast::expr::expression::Expression;

	fn set_expression(&self, expression: &crate::com::github::javaparser::ast::expr::expression::Expression) -> N;

	fn set_expression(&self, expression: &java::lang::String) -> N {
		return self.set_expression(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_expression(expression));
	}
}