use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::Collections;
use java::util::List;

/// This represents the default constructor added by the compiler for objects not declaring one.
/// It takes no parameters. See JLS 8.8.9 for details.
/// @author Federico Tomassetti
pub struct DefaultConstructorDeclaration<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> {
	declaring_type: N,
}

impl<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> DefaultConstructorDeclaration {
	fn new(declaring_type: N) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::default_constructor_declaration::DefaultConstructorDeclaration {
		let mut self_ = DefaultConstructorDeclaration {
			declaring_type: null,
		};

		self_.declaringType = declaring_type;
		self_
	}

	pub fn declaring_type(&self) -> N {
		return self.declaring_type;
	}

	pub fn get_number_of_params(&self) -> i32 {
		return 0;
	}

	pub fn get_param(&self, i: i32) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration {
		return Err(UnsupportedOperationException::new("The default constructor has no parameters"));
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.declaring_type.get_name();
	}

	pub fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier {
		return javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::Public;
	}

	pub fn get_type_parameters(&self) -> java::util::List {
		return Collections::emptyList();
	}

	pub fn get_number_of_specified_exceptions(&self) -> i32 {
		return 0;
	}

	pub fn get_specified_exception(&self, index: i32) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new("The default constructor does not throw exceptions"));
	}
}

impl<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> crate::com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration for DefaultConstructorDeclaration<N> {}

impl<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> crate::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration for DefaultConstructorDeclaration<N> {}

impl<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for DefaultConstructorDeclaration<N> {}

impl<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for DefaultConstructorDeclaration<N> {}

impl<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for DefaultConstructorDeclaration<N> {}

impl<N: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration> crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for DefaultConstructorDeclaration<N> {}