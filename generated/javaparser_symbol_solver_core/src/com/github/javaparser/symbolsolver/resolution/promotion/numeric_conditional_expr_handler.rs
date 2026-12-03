use javaparser_core::com::github::javaparser::resolution::promotion::conditional_expr_handler::ConditionalExprHandler;
use javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::Arrays;
use java::util::HashMap;
use java::util::List;
use java::util::Map;

/*
 * Numeric conditional expressions are standalone expressions (§15.2).
 * The type of a numeric conditional expression is determined as follows:
 * If the second and third operands have the same type, then that is the type of the conditional expression.
 * If one of the second and third operands is of primitive type T, and the type of the other is the result of applying boxing conversion (§5.1.7) to T, then the type of the conditional expression is T.
 * If one of the operands is of type byte or Byte and the other is of type short or Short, then the type of the conditional expression is short.
 * If one of the operands is of type T where T is byte, short, or char, and the other operand is a constant expression (§15.28) of type int whose value is representable in type T, then the type of the conditional expression is T.
 * If one of the operands is of type T, where T is Byte, Short, or Character, and the other operand is a constant expression of type int whose value is representable in the type U which is the result of applying unboxing conversion to T, then the type of the conditional expression is U.
 * Otherwise, binary numeric promotion (§5.6.2) is applied to the operand types, and the type of the conditional expression is the promoted type of the second and third operands.
 */
pub struct NumericConditionalExprHandler {
	then_expr: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	else_expr: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
}

impl NumericConditionalExprHandler {
	// init {  // Rust has no static initializer
	// 	// first type is the type of the resolution
	// 	// the list indicates the types that can be resolved in the type specified as
	// 	// key
	// 	crate::com::github::javaparser::symbolsolver::resolution::promotion::numeric_conditional_expr_handler::NumericConverter.put(javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Short, &Arrays::asList(javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Short, javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Byte));
	// }

	pub fn new(then_expr: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, else_expr: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::symbolsolver::resolution::promotion::numeric_conditional_expr_handler::NumericConditionalExprHandler {
		let mut self_ = NumericConditionalExprHandler {
			then_expr: null,
			else_expr: null,
		};

		self_.thenExpr = then_expr;
		self_.elseExpr = else_expr;
		self_
	}

	pub fn resolve_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let qname_type_then_expr: String = if self.then_expr.is_primitive() { self.then_expr.as_primitive()?.describe() } else { self.then_expr.as_reference_type()?.describe() };
		let qname_type_else_expr: String = if self.else_expr.is_primitive() { self.else_expr.as_primitive()?.describe() } else { self.else_expr.as_reference_type()?.describe() };
		if qname_type_then_expr.equals(qname_type_else_expr) {
			return self.then_expr;
		}
		/* 
	         * If one of the second and third operands is of primitive type T, and the type of the other is the result of
	         * applying boxing conversion (§5.1.7) to T, then the type of the conditional expression is T.
	         */ 
		if self.then_expr.is_primitive() && self.else_expr.is_reference_type() && self.else_expr.as_reference_type()?.is_unboxable_to(ResolvedPrimitiveType::by_name(qname_type_then_expr)? as ResolvedPrimitiveType) {
			return self.then_expr;
		}
		if self.else_expr.is_primitive() && self.then_expr.is_reference_type() && self.then_expr.as_reference_type()?.is_unboxable_to(ResolvedPrimitiveType::by_name(qname_type_else_expr)? as ResolvedPrimitiveType) {
			return self.else_expr;
		}
		if (self.is_resolvable_to(javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Short, self.then_expr) && self.relax_match(self.else_expr, javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Byte)) || (self.is_resolvable_to(javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Short, self.else_expr) && self.relax_match(self.then_expr, javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Byte)) {
			return javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Short;
		}
		if self.then_expr.is_primitive() && self.else_expr.is_primitive() {
			if (self.then_expr as ResolvedPrimitiveType).r#in(crate::com::github::javaparser::symbolsolver::resolution::promotion::numeric_conditional_expr_handler::resolvedPrimitiveTypeSubList) && (self.else_expr as ResolvedPrimitiveType).equals(javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Int) {
				return self.then_expr;
			}
			if (self.else_expr as ResolvedPrimitiveType).r#in(crate::com::github::javaparser::symbolsolver::resolution::promotion::numeric_conditional_expr_handler::resolvedPrimitiveTypeSubList) && (self.then_expr as ResolvedPrimitiveType).equals(javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Int) {
				return self.else_expr;
			}
		}
		if self.then_expr.is_reference() && self.else_expr.is_primitive() && self.then_expr.as_reference_type()?.is_unboxable() && self.then_expr.as_reference_type()?.to_unboxed_type().get().r#in(crate::com::github::javaparser::symbolsolver::resolution::promotion::numeric_conditional_expr_handler::resolvedPrimitiveTypeSubList) && (self.else_expr as ResolvedPrimitiveType).equals(javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Int) {
			return self.then_expr.as_reference_type()?.to_unboxed_type().get();
		}
		if self.else_expr.is_reference() && self.then_expr.is_primitive() && self.else_expr.as_reference_type()?.is_unboxable() && self.else_expr.as_reference_type()?.to_unboxed_type().get().r#in(crate::com::github::javaparser::symbolsolver::resolution::promotion::numeric_conditional_expr_handler::resolvedPrimitiveTypeSubList) && (self.then_expr as ResolvedPrimitiveType).equals(javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Int) {
			return self.else_expr.as_reference_type()?.to_unboxed_type().get();
		}
		// Otherwise, binary numeric promotion (§5.6.2) is applied to the operand types,
		// and the type of the conditional expression is the promoted type of the second
		// and third operands.
		let PrimitiveThenExpr: ResolvedPrimitiveType = if self.then_expr.is_primitive() { self.then_expr.as_primitive()? } else { self.then_expr.as_reference_type()?.to_unboxed_type().get() };
		let PrimitiveElseExpr: ResolvedPrimitiveType = if self.else_expr.is_primitive() { self.else_expr.as_primitive()? } else { self.else_expr.as_reference_type()?.to_unboxed_type().get() };
		return PrimitiveThenExpr.bnp(PrimitiveElseExpr);
	}

	/*
	     * Verify if the {code ResolvedType} is equals to one of the specified primitive types
	     */
	fn exact_match(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, types: &[javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType]) -> bool {
		return r#type.is_primitive() && r#type.as_primitive()?.r#in(types);
	}

	fn relax_match(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, types: &[javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType]) -> bool {
		return self.exact_match(r#type, types)? || (r#type.is_reference_type() && Arrays::stream(types).anyMatch(|t| r#type.as_reference_type()?.get_qualified_name().equals(&t.get_box_type_q_name())));
	}

	/*
	     * Verify if the {code ResolvedType} can be resolve to the specified primitive type
	     */
	fn is_resolvable_to(&self, to_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType, resolved_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		// force to verify boxed type
		return self.is_resolvable_to(to_type, resolved_type, true);
	}

	fn is_resolvable_to(&self, to_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType, resolved_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, verify_boxed_type: bool) -> bool {
		return crate::com::github::javaparser::symbolsolver::resolution::promotion::numeric_conditional_expr_handler::NumericConverter.entrySet().stream().filter(|e| e.getKey() == to_type).flatMap(|entry| entry.getValue().stream()).anyMatch(|rt| rt == resolved_type || (verify_boxed_type && resolved_type.is_reference_type() && resolved_type.as_reference_type()?.to_unboxed_type().get() == to_type));
	}
}

impl crate::com::github::javaparser::resolution::promotion::conditional_expr_handler::ConditionalExprHandler for NumericConditionalExprHandler {}

static NumericConverter: java::util::Map = HashMap::new();

static resolvedPrimitiveTypeSubList: &[javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType] = &[javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Byte, javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Short, javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Char];