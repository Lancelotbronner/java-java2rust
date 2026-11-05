use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::List;
use java::util::Optional;

pub trait MethodUsageResolutionCapability {
	fn solve_method_as_usage(&self, name: &java::lang::String, argument_types: &java::util::List, invocation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameters: &java::util::List) -> java::util::Optional;
}