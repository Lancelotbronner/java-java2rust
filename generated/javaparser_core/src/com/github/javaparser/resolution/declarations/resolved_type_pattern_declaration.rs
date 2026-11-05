use crate::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr;

/// Declaration of a type pattern expression.
/// <p>
/// WARNING: Implemented fairly blindly. Unsure if required or even appropriate. Use with extreme caution.
/// @author Roger Howell
/// @see TypePatternExpr
pub trait ResolvedTypePatternDeclaration: crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration {
	fn is_type_pattern(&self) -> bool {
		return true;
	}

	fn as_type_pattern(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_type_pattern_declaration::ResolvedTypePatternDeclaration {
		return self;
	}

	fn has_name(&self) -> bool {
		return true;
	}

	fn describe_type(&self) -> java::lang::String {
		return self.get_type().describe();
	}
}