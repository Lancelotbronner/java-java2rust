use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration::isRecordType;
use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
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
use javaparser_core::com::github::javaparser::utils::type_utils::TypeUtils;
use java::lang::reflect::Method;
use java::lang::reflect::Modifier;
use java::util::Arrays;
use java::util::List;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub struct ReflectionMethodDeclaration {
	method: java::lang::reflect::Method,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl ReflectionMethodDeclaration {
	pub fn new(method: &java::lang::reflect::Method, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_method_declaration::ReflectionMethodDeclaration {
		let mut self_ = ReflectionMethodDeclaration {
			method: null,
			type_solver: null,
		};

		self_.method = method;
		if method.isSynthetic() || method.isBridge() {
			return Err(IllegalArgumentException::new());
		}
		self_.typeSolver = type_solver;
		self_
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.method.getName();
	}

	pub fn is_field(&self) -> bool {
		return false;
	}

	pub fn is_parameter(&self) -> bool {
		return false;
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.getClass().getSimpleName() + "{" + "method=" + self.method + '}';
	}

	pub fn is_type(&self) -> bool {
		return false;
	}

	pub fn declaring_type(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		if self.method.getDeclaringClass().isInterface() {
			return ReflectionInterfaceDeclaration::new(&self.method.getDeclaringClass(), self.type_solver);
		}
		if self.method.getDeclaringClass().isEnum() {
			return ReflectionEnumDeclaration::new(&self.method.getDeclaringClass(), self.type_solver);
		}
		if crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration::is_record_type(&self.method.getDeclaringClass()) {
			return ReflectionRecordDeclaration::new(&self.method.getDeclaringClass(), self.type_solver);
		}
		return ReflectionClassDeclaration::new(&self.method.getDeclaringClass(), self.type_solver);
	}

	pub fn get_return_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return ReflectionFactory::type_usage_for(&self.method.getGenericReturnType(), self.type_solver)?;
	}

	pub fn get_number_of_params(&self) -> i32 {
		return self.method.getParameterTypes().length;
	}

	pub fn get_param(&self, i: i32) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration {
		let mut variadic: bool = false;
		if self.method.isVarArgs() {
			variadic = i == (self.method.getParameterCount() - 1);
		}
		return ReflectionParameterDeclaration::new(self.method.getParameterTypes()[i], self.method.getGenericParameterTypes()[i], self.type_solver, variadic, &self.method.getParameters()[i].getName());
	}

	pub fn get_type_parameters(&self) -> java::util::List {
		return Arrays::stream(&self.method.getTypeParameters()).map(|ref_tp| ReflectionTypeParameter::new(ref_tp, false, self.type_solver)).collect(&Collectors::toList());
	}

	pub fn resolve_type_variables(&self, context: &javaparser_core::com::github::javaparser::resolution::context::Context, parameter_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		return MethodDeclarationCommonLogic::new(self, self.type_solver).resolve_type_variables(context, parameter_types)?;
	}

	pub fn is_abstract(&self) -> bool {
		return Modifier::isAbstract(&self.method.getModifiers());
	}

	pub fn is_default_method(&self) -> bool {
		return self.method.isDefault();
	}

	pub fn is_static(&self) -> bool {
		return Modifier::isStatic(&self.method.getModifiers());
	}

	pub fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier {
		return ReflectionFactory::modifiers_to_access_level(&self.method.getModifiers());
	}

	pub fn get_number_of_specified_exceptions(&self) -> i32 {
		return self.method.getExceptionTypes().length;
	}

	pub fn get_specified_exception(&self, index: i32) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if index < 0 || index >= self.get_number_of_specified_exceptions() {
			return Err(IllegalArgumentException::new());
		}
		return ReflectionFactory::type_usage_for(self.method.getExceptionTypes()[index], self.type_solver)?;
	}

	pub fn to_descriptor(&self) -> java::lang::String {
		return TypeUtils::get_method_descriptor(self.method);
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration for ReflectionMethodDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration for ReflectionMethodDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ReflectionMethodDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ReflectionMethodDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for ReflectionMethodDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for ReflectionMethodDeclaration {}

impl crate::com::github::javaparser::symbolsolver::core::resolution::type_variable_resolution_capability::TypeVariableResolutionCapability for ReflectionMethodDeclaration {}