use crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::*;
use javaparser_core::com::github::javaparser::ast::expr::enclosed_expr::EnclosedExpr;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;

pub struct EnclosedExprContext {
	base: ExpressionContext,
}

impl EnclosedExprContext {
	pub fn new(wrapped_node: &EnclosedExpr, type_solver: &TypeSolver) -> EnclosedExprContext {
		EnclosedExprContext {
			base: ExpressionContext::new(wrapped_node, type_solver),
		}
	}
}

impl javaparser_core::com::github::javaparser::resolution::context::Context for EnclosedExprContext {}