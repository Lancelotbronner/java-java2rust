use javaparser_core::com::github::javaparser::resolution::Context;
use javaparser_core::com::github::javaparser::resolution::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use java::util::List;
use java::util::Optional;

pub trait MethodUsageResolutionCapability {
	fn solve_method_as_usage(&self, name: &java::lang::String, argument_types: &java::util::List, invocation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameters: &java::util::List) -> java::util::Optional;
}