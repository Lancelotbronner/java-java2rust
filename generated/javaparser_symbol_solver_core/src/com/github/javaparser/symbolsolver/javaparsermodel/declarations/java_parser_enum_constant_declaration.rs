use javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demandParentNode;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_enum_constant_declaration::ResolvedEnumConstantDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::Optional;

/// @author Federico Tomassetti
pub struct JavaParserEnumConstantDeclaration {
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	wrapped_node: javaparser_core::com::github::javaparser::ast::body::enum_constant_declaration::EnumConstantDeclaration,
}

impl JavaParserEnumConstantDeclaration {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::body::enum_constant_declaration::EnumConstantDeclaration, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_constant_declaration::JavaParserEnumConstantDeclaration {
		let mut self_ = JavaParserEnumConstantDeclaration {
			type_solver: null,
			wrapped_node: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn get_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return ReferenceTypeImpl::new(JavaParserEnumDeclaration::new(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.wrapped_node) as EnumDeclaration, self.type_solver));
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.wrapped_node.get_name().get_id();
	}

	/// Returns the JavaParser node associated with this JavaParserEnumConstantDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	pub fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::body::enum_constant_declaration::EnumConstantDeclaration {
		return self.wrapped_node;
	}

	pub fn to_ast(&self) -> java::util::Optional {
		return Optional::of(self.wrapped_node);
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_enum_constant_declaration::ResolvedEnumConstantDeclaration for JavaParserEnumConstantDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for JavaParserEnumConstantDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserEnumConstantDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserEnumConstantDeclaration {}