use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration::isRecordType;
use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::lang::reflect::Constructor;
use java::util::Arrays;
use java::util::List;
use java::util::stream::Collectors;

/// @author Fred Lefévère-Laoide
pub struct ReflectionConstructorDeclaration {
	constructor: java::lang::reflect::Constructor,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl ReflectionConstructorDeclaration {
	pub fn new(constructor: &java::lang::reflect::Constructor, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_constructor_declaration::ReflectionConstructorDeclaration {
		let mut self_ = ReflectionConstructorDeclaration {
			constructor: null,
			type_solver: null,
		};

		self_.constructor = constructor;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn declaring_type(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		if crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration::is_record_type(&self.constructor.getDeclaringClass()) {
			return ReflectionRecordDeclaration::new(&self.constructor.getDeclaringClass(), self.type_solver);
		} else {
			return ReflectionClassDeclaration::new(&self.constructor.getDeclaringClass(), self.type_solver);
		}
	}

	pub fn get_number_of_params(&self) -> i32 {
		return self.constructor.getParameterCount();
	}

	pub fn get_param(&self, i: i32) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration {
		if i < 0 || i >= self.get_number_of_params() {
			return Err(IllegalArgumentException::new(&String::format("No param with index %d. Number of params: %d", i, &self.get_number_of_params())));
		}
		let mut variadic: bool = false;
		if self.constructor.isVarArgs() {
			variadic = i == (self.constructor.getParameterCount() - 1);
		}
		return ReflectionParameterDeclaration::new(self.constructor.getParameterTypes()[i], self.constructor.getGenericParameterTypes()[i], self.type_solver, variadic, &self.constructor.getParameters()[i].getName());
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.constructor.getDeclaringClass().getSimpleName();
	}

	pub fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier {
		return ReflectionFactory::modifiers_to_access_level(&self.constructor.getModifiers());
	}

	pub fn get_type_parameters(&self) -> java::util::List {
		return Arrays::stream(&self.constructor.getTypeParameters()).map(|ref_tp| ReflectionTypeParameter::new(ref_tp, false, self.type_solver)).collect(&Collectors::toList());
	}

	pub fn get_number_of_specified_exceptions(&self) -> i32 {
		return self.constructor.getExceptionTypes().length;
	}

	pub fn get_specified_exception(&self, index: i32) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if index < 0 || index >= self.get_number_of_specified_exceptions() {
			return Err(IllegalArgumentException::new());
		}
		return ReflectionFactory::type_usage_for(self.constructor.getExceptionTypes()[index], self.type_solver)?;
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration for ReflectionConstructorDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration for ReflectionConstructorDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ReflectionConstructorDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ReflectionConstructorDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for ReflectionConstructorDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for ReflectionConstructorDeclaration {}