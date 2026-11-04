use javaparser_core::com::github::javaparser::resolution::Context;
use javaparser_core::com::github::javaparser::resolution::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use java::util::List;

pub trait TypeVariableResolutionCapability {
	fn resolve_type_variables(&self, context: &javaparser_core::com::github::javaparser::resolution::context::Context, parameter_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
}