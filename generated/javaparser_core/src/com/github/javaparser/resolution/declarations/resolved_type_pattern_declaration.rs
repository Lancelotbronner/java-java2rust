use crate::com::github::javaparser::resolution::declarations::*;
use java::lang::*;
use crate::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr;

/// Declaration of a type pattern expression.
/// <p>
/// WARNING: Implemented fairly blindly. Unsure if required or even appropriate. Use with extreme caution.
/// @author Roger Howell
/// @see TypePatternExpr
pub trait ResolvedTypePatternDeclaration: ResolvedValueDeclaration {
	fn is_type_pattern(&self) -> bool {
		return true;
	}

	fn as_type_pattern(&self) -> ResolvedTypePatternDeclaration {
		return self;
	}

	fn has_name(&self) -> bool {
		return true;
	}

	fn describe_type(&self) -> String {
		return self.get_type().describe();
	}
}