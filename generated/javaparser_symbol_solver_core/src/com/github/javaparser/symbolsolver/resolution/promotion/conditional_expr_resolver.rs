use javaparser_core::com::github::javaparser::resolution::promotion::conditional_expr_handler::ConditionalExprHandler;
use javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

/*
 * The conditional operator has three operand expressions.
 * ? appears between the first and second expressions,
 * and : appears between the second and third expressions.
 * There are three kinds of conditional expressions, classified according to the second and third operand expressions: boolean conditional expressions, numeric conditional expressions, and reference conditional expressions.
 * The classification rules are as follows:
 * 1/ If both the second and the third operand expressions are boolean expressions, the conditional expression is a boolean conditional expression.
 * 2/ If both the second and the third operand expressions are numeric expressions, the conditional expression is a numeric conditional expression.
 * 3/ Otherwise, the conditional expression is a reference conditional expression
 */
pub struct ConditionalExprResolver;

impl ConditionalExprResolver {
	pub fn get_condition_expr_handler(then_expr: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, else_expr: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> javaparser_core::com::github::javaparser::resolution::promotion::conditional_expr_handler::ConditionalExprHandler {
		// boolean conditional expressions
		if !then_expr.is_null() && !else_expr.is_null() && then_expr.is_assignable_by(crate::com::github::javaparser::symbolsolver::resolution::promotion::conditional_expr_resolver::TYPE_BOOLEAN) && else_expr.is_assignable_by(crate::com::github::javaparser::symbolsolver::resolution::promotion::conditional_expr_resolver::TYPE_BOOLEAN) {
			return BooleanConditionalExprHandler::new(then_expr, else_expr);
		// numeric conditional expressions
		}
		if then_expr.is_numeric_type()? && else_expr.is_numeric_type()? {
			return NumericConditionalExprHandler::new(then_expr, else_expr);
		}
		// reference conditional expressions
		return ReferenceConditionalExprHandler::new(then_expr, else_expr);
	}
}

static TYPE_BOOLEAN: javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType = javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Boolean;