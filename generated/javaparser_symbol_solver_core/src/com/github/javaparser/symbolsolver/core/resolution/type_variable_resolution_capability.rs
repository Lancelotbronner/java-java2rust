use crate::com::github::javaparser::symbolsolver::core::resolution::*;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::List;

pub trait TypeVariableResolutionCapability {
	fn resolve_type_variables(&self, context: &Context, parameter_types: &List) -> MethodUsage;
}