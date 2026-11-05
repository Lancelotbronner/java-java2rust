use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability;
use java::util::List;
use java::util::Optional;

/// @author Federico Tomassetti
pub struct ContextHelper;

impl ContextHelper {
	fn new() -> crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::context_helper::ContextHelper {
		let mut self_ = ContextHelper;
	// prevent instantiation
		self_
	}

	pub fn solve_method_as_usage(type_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration, name: &java::lang::String, arguments_types: &java::util::List, invokation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameters: &java::util::List) -> java::util::Optional {
		if java::lang::instance_of::<MethodUsageResolutionCapability>(type_declaration) {
			return (type_declaration as MethodUsageResolutionCapability).solve_method_as_usage(name, arguments_types, invokation_context, type_parameters);
		}
		return Err(UnsupportedOperationException::new(&type_declaration.toString()));
	}
}