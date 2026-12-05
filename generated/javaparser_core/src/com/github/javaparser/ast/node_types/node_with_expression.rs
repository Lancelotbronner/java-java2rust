use crate::com::github::javaparser::ast::node_types::*;
use java::lang::*;
use crate::com::github::javaparser::static_java_parser::StaticJavaParser::parseExpression;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::expression::Expression;

/// A node that has an expression in it.
pub trait NodeWithExpression<N: Node> {
	fn get_expression(&self) -> Expression;

	fn set_expression(&self, expression: &Expression) -> N;

	fn set_expression(&self, expression: &String) -> N {
		return self.set_expression(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_expression(expression));
	}
}