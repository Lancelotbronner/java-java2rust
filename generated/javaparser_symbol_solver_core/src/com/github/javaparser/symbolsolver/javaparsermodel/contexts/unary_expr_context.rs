use javaparser_core::com::github::javaparser::ast::expr::unary_expr::UnaryExpr;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;

pub struct UnaryExprContext {
	base: crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::expression_context::ExpressionContext,
}

impl UnaryExprContext {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::expr::unary_expr::UnaryExpr, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::unary_expr_context::UnaryExprContext {
		let mut self_ = UnaryExprContext {
			base: ExpressionContext::new(wrapped_node, type_solver),
		};
		self_
	}
}

impl crate::com::github::javaparser::resolution::context::Context for UnaryExprContext {}