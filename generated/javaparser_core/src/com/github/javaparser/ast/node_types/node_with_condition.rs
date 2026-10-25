use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::expr::Expression;

pub trait NodeWithCondition<N: com::github::javaparser::ast::node::Node> {
	fn get_condition(&self) -> com::github::javaparser::ast::expr::expression::Expression;

	fn set_condition(&self, condition: &com::github::javaparser::ast::expr::expression::Expression) -> N;
}