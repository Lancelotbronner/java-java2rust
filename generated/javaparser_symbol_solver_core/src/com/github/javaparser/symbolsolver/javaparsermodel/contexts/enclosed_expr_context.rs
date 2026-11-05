use javaparser_core::com::github::javaparser::ast::expr::enclosed_expr::EnclosedExpr;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;

pub struct EnclosedExprContext {
	base: crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::expression_context::ExpressionContext,
}

impl EnclosedExprContext {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::expr::enclosed_expr::EnclosedExpr, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::enclosed_expr_context::EnclosedExprContext {
		let mut self_ = EnclosedExprContext {
			base: ExpressionContext::new(wrapped_node, type_solver),
		};
		self_
	}
}

impl crate::com::github::javaparser::resolution::context::Context for EnclosedExprContext {}