use javaparser_core::com::github::javaparser::resolution::promotion::conditional_expr_handler::ConditionalExprHandler;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper;
use java::util::Arrays;
use java::util::HashSet;

pub struct ReferenceConditionalExprHandler {
	then_expr: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	else_expr: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
}

impl ReferenceConditionalExprHandler {
	pub fn new(then_expr: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, else_expr: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::symbolsolver::resolution::promotion::reference_conditional_expr_handler::ReferenceConditionalExprHandler {
		let mut self_ = ReferenceConditionalExprHandler {
			then_expr: null,
			else_expr: null,
		};

		self_.thenExpr = then_expr;
		self_.elseExpr = else_expr;
		self_
	}

	pub fn resolve_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		// then the type of the conditional expression is that reference type.
		if self.then_expr.is_null() {
			return self.else_expr;
		}
		if self.else_expr.is_null() {
			return self.then_expr;
		}
		return TypeHelper::least_upper_bound(HashSet::new(&Arrays::asList(self.then_expr, self.else_expr)));
	}
}

impl crate::com::github::javaparser::resolution::promotion::conditional_expr_handler::ConditionalExprHandler for ReferenceConditionalExprHandler {}