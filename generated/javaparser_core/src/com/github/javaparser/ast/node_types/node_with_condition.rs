use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::expression::Expression;

pub trait NodeWithCondition<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_condition(&self) -> crate::com::github::javaparser::ast::expr::expression::Expression;

	fn set_condition(&self, condition: &crate::com::github::javaparser::ast::expr::expression::Expression) -> N;
}