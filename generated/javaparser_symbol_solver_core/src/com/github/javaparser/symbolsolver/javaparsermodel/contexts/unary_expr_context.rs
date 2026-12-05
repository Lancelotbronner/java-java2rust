use crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::*;
use javaparser_core::com::github::javaparser::ast::expr::unary_expr::UnaryExpr;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;

pub struct UnaryExprContext {
	base: ExpressionContext,
}

impl UnaryExprContext {
	pub fn new(wrapped_node: &UnaryExpr, type_solver: &TypeSolver) -> UnaryExprContext {
		UnaryExprContext {
			base: ExpressionContext::new(wrapped_node, type_solver),
		}
	}
}

impl javaparser_core::com::github::javaparser::resolution::context::Context for UnaryExprContext {}