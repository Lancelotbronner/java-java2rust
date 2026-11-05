use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_pattern_declaration::ResolvedTypePatternDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use java::util::Optional;

/// WARNING: Implemented fairly blindly. Unsure if required or even appropriate. Use with extreme caution.
/// @author Roger Howell
pub struct JavaParserTypePatternDeclaration {
	wrapped_node: javaparser_core::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl JavaParserTypePatternDeclaration {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_type_pattern_declaration::JavaParserTypePatternDeclaration {
		let mut self_ = JavaParserTypePatternDeclaration {
			wrapped_node: null,
			type_solver: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.wrapped_node.get_name().get_id();
	}

	pub fn get_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return JavaParserFacade::get(self.type_solver).convert(&self.wrapped_node.get_type(), self.wrapped_node);
	}

	/// Returns the JavaParser node associated with this JavaParserPatternDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	pub fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr {
		return self.wrapped_node;
	}

	pub fn to_ast(&self) -> java::util::Optional {
		return Optional::of(self.wrapped_node);
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_pattern_declaration::ResolvedTypePatternDeclaration for JavaParserTypePatternDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for JavaParserTypePatternDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserTypePatternDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserTypePatternDeclaration {}