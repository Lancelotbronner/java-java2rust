use crate::com::github::javaparser::ast::node_types::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::expression::Expression;

pub trait NodeWithCondition<N: Node> {
	fn get_condition(&self) -> Expression;

	fn set_condition(&self, condition: &Expression) -> N;
}