use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use java::util::List;
use java::util::Optional;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub struct JavaParserConstructorDeclaration<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> {
	declaring_type: N,
	wrapped_node: javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> JavaParserConstructorDeclaration {
	fn new(declaring_type: N, wrapped_node: &javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_constructor_declaration::JavaParserConstructorDeclaration {
		let mut self_ = JavaParserConstructorDeclaration {
			declaring_type: null,
			wrapped_node: null,
			type_solver: null,
		};

		self_.declaringType = declaring_type;
		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn declaring_type(&self) -> N {
		return self.declaring_type;
	}

	pub fn get_number_of_params(&self) -> i32 {
		return self.wrappedNode.get_parameters().size();
	}

	pub fn get_param(&self, i: i32) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration {
		if i < 0 || i >= self.get_number_of_params() {
			return Err(IllegalArgumentException::new(&String::format("No param with index %d. Number of params: %d", i, &self.get_number_of_params())));
		}
		return JavaParserParameterDeclaration::new(&self.wrapped_node.get_parameters().get(i), self.type_solver);
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.declaringType.get_name();
	}

	/// Returns the JavaParser node associated with this JavaParserConstructorDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	pub fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration {
		return self.wrapped_node;
	}

	pub fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier {
		return self.wrapped_node.get_access_specifier();
	}

	pub fn get_type_parameters(&self) -> java::util::List {
		return self.wrappedNode.get_type_parameters().stream().map(|ast_tp| JavaParserTypeParameter::new(ast_tp, self.type_solver)).collect(&Collectors::toList());
	}

	pub fn get_number_of_specified_exceptions(&self) -> i32 {
		return self.wrapped_node.get_thrown_exceptions().size();
	}

	pub fn get_specified_exception(&self, index: i32) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if index < 0 || index >= self.get_number_of_specified_exceptions() {
			return Err(IllegalArgumentException::new(&String::format("No exception with index %d. Number of exceptions: %d", index, &self.get_number_of_specified_exceptions())));
		}
		return JavaParserFacade::get(self.type_solver).convert(&self.wrapped_node.get_thrown_exceptions().get(index), self.wrapped_node);
	}

	pub fn to_ast(&self) -> java::util::Optional {
		return Optional::of(self.wrapped_node);
	}
}

impl<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> crate::com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration for JavaParserConstructorDeclaration<N> {}

impl<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> crate::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration for JavaParserConstructorDeclaration<N> {}

impl<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserConstructorDeclaration<N> {}

impl<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserConstructorDeclaration<N> {}

impl<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavaParserConstructorDeclaration<N> {}

impl<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for JavaParserConstructorDeclaration<N> {}