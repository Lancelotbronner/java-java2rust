use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_logic::MethodResolutionLogic;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::context_helper::ContextHelper;
use java::util;
use java::util::function::Predicate;
use java::util::stream::Collectors;
// use javassist::CtBehavior;  // no such package in this run
// use javassist::CtClass;  // no such package in this run
// use javassist::CtMethod;  // no such package in this run
// use javassist::Modifier;  // no such package in this run
// use javassist::bytecode;  // no such package in this run

/// @author Federico Tomassetti
struct JavassistUtils;

impl JavassistUtils {
	/*
	     * Manage dimension of an array
	     */
	fn get_array_type(resolved_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, mut dimension: i32) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if dimension > 0 {
			return crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_utils::JavassistUtils::get_array_type(ResolvedArrayType::new(resolved_type), { dimension -= 1; dimension });
		}
		return resolved_type;
	}

	fn remove_type_arguments(type_name: &java::lang::String) -> java::lang::String {
		if type_name.contains("<") {
			return type_name.substring(0, &type_name.indexOf('<'));
		}
		return type_name;
	}

	fn internal_name_to_canonical_name(type_name: &java::lang::String) -> java::lang::String {
		return type_name.replaceAll("\\$", ".");
	}

	fn get_generic_parameter_by_name(type_name: &java::lang::String, type_parametrizable: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let r#type: Optional = type_parametrizable.find_type_parameter(type_name).map(ResolvedTypeVariable::new);
		return r#type.orElseGet(|| ReferenceTypeImpl::new(&type_solver.solve_type(&crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_utils::JavassistUtils::remove_type_arguments(&crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_utils::JavassistUtils::internal_name_to_canonical_name(type_name)))?));
	}
}