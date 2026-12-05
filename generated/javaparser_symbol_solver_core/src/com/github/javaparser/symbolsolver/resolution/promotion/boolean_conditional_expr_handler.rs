use crate::com::github::javaparser::symbolsolver::resolution::promotion::*;
use javaparser_core::com::github::javaparser::resolution::promotion::conditional_expr_handler::ConditionalExprHandler;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

/*
 * Boolean conditional expressions are standalone expressions
 * The type of a boolean conditional expression is determined as follows:
 * If the second and third operands are both of type Boolean, the conditional expression has type Boolean.
 * Otherwise, the conditional expression has type boolean.
 */
pub struct BooleanConditionalExprHandler {
	then_expr: ResolvedType,
	else_expr: ResolvedType,
}

impl BooleanConditionalExprHandler {
	pub fn new(then_expr: &ResolvedType, else_expr: &ResolvedType) -> BooleanConditionalExprHandler {
		let mut self_ = BooleanConditionalExprHandler {
			then_expr: null,
			else_expr: null,
		};

		self_.thenExpr = then_expr;
		self_.elseExpr = else_expr;
		self_
	}

	pub fn resolve_type(&self) -> ResolvedType {
		if self.then_expr.is_reference_type() && self.else_expr.is_reference_type() {
			return self.then_expr.as_reference_type()?;
		}
		return if self.then_expr.is_primitive() { self.then_expr } else { self.else_expr };
	}
}

impl ConditionalExprHandler for BooleanConditionalExprHandler {}