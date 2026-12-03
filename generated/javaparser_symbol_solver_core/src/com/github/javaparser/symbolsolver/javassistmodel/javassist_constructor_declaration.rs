use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::List;
// use javassist::CtConstructor;  // no such package in this run

/// @author Fred Lefévère-Laoide
pub struct JavassistConstructorDeclaration {
	ct_constructor: /* Java */ CtConstructor,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	method_like_adaper: crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_method_like_declaration_adapter::JavassistMethodLikeDeclarationAdapter,
}

impl JavassistConstructorDeclaration {
	pub fn to_string(&self) -> java::lang::String {
		return self.getClass().getSimpleName() + "{" + "ctConstructor=" + self.ct_constructor.get_name() + ", typeSolver=" + self.type_solver + '}';
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.ct_constructor.get_name();
	}

	pub fn is_field(&self) -> bool {
		return false;
	}

	pub fn is_parameter(&self) -> bool {
		return false;
	}

	pub fn is_type(&self) -> bool {
		return false;
	}

	pub fn declaring_type(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		return JavassistFactory::to_type_declaration(&self.ct_constructor.get_declaring_class(), self.type_solver);
	}

	pub fn get_number_of_params(&self) -> i32 {
		return self.method_like_adaper.get_number_of_params();
	}

	pub fn get_param(&self, i: i32) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration {
		return self.method_like_adaper.get_param(i);
	}

	pub fn get_type_parameters(&self) -> java::util::List {
		return self.method_like_adaper.get_type_parameters();
	}

	pub fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier {
		return JavassistFactory::modifiers_to_access_level(&self.ct_constructor.get_modifiers());
	}

	pub fn get_number_of_specified_exceptions(&self) -> i32 {
		return self.method_like_adaper.get_number_of_specified_exceptions();
	}

	pub fn get_specified_exception(&self, index: i32) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.method_like_adaper.get_specified_exception(index)?;
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration for JavassistConstructorDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration for JavassistConstructorDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavassistConstructorDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavassistConstructorDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavassistConstructorDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for JavassistConstructorDeclaration {}