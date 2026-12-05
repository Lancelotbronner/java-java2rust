use crate::com::github::javaparser::symbolsolver::javassistmodel::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::core::resolution::type_variable_resolution_capability::TypeVariableResolutionCapability;
use crate::com::github::javaparser::symbolsolver::declarations::common::method_declaration_common_logic::MethodDeclarationCommonLogic;
use java::lang::reflect::Modifier;
use java::util::List;
// use javassist::CtMethod;  // no such package in this run

/// @author Federico Tomassetti
pub struct JavassistMethodDeclaration {
	ct_method: /* Java */ CtMethod,
	type_solver: TypeSolver,
	method_like_adaper: JavassistMethodLikeDeclarationAdapter,
}

impl JavassistMethodDeclaration {
	pub fn is_default_method(&self) -> bool {
		return self.ct_method.get_declaring_class().is_interface() && !self.is_abstract();
	}

	pub fn is_static(&self) -> bool {
		return Modifier::is_static(&self.ct_method.get_modifiers());
	}

	pub fn to_string(&self) -> String {
		return "JavassistMethodDeclaration{" + "ctMethod=" + self.ct_method + '}';
	}

	pub fn get_name(&self) -> String {
		return self.ct_method.get_name();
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

	pub fn declaring_type(&self) -> ResolvedReferenceTypeDeclaration {
		return JavassistFactory::to_type_declaration(&self.ct_method.get_declaring_class(), self.type_solver);
	}

	pub fn get_return_type(&self) -> ResolvedType {
		return self.method_like_adaper.get_return_type();
	}

	pub fn get_number_of_params(&self) -> i32 {
		return self.method_like_adaper.get_number_of_params();
	}

	pub fn get_param(&self, i: i32) -> ResolvedParameterDeclaration {
		return self.method_like_adaper.get_param(i);
	}

	pub fn get_usage(&self, node: &Node) -> MethodUsage {
		return Err(UnsupportedOperationException::new());
	}

	pub fn resolve_type_variables(&self, context: &Context, parameter_types: &List) -> MethodUsage {
		return MethodDeclarationCommonLogic::new(self, self.type_solver).resolve_type_variables(context, parameter_types)?;
	}

	pub fn is_abstract(&self) -> bool {
		return Modifier::is_abstract(&self.ct_method.get_modifiers());
	}

	pub fn get_type_parameters(&self) -> List {
		return self.method_like_adaper.get_type_parameters();
	}

	pub fn access_specifier(&self) -> AccessSpecifier {
		return JavassistFactory::modifiers_to_access_level(&self.ct_method.get_modifiers());
	}

	pub fn get_number_of_specified_exceptions(&self) -> i32 {
		return self.method_like_adaper.get_number_of_specified_exceptions();
	}

	pub fn get_specified_exception(&self, index: i32) -> ResolvedType {
		return self.method_like_adaper.get_specified_exception(index)?;
	}

	pub fn to_descriptor(&self) -> String {
		return self.ct_method.get_method_info().get_descriptor();
	}
}

impl ResolvedMethodDeclaration for JavassistMethodDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration for JavassistMethodDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavassistMethodDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavassistMethodDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavassistMethodDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for JavassistMethodDeclaration {}

impl TypeVariableResolutionCapability for JavassistMethodDeclaration {}