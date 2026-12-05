use crate::com::github::javaparser::symbolsolver::core::resolution::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::List;
use java::util::Optional;

pub trait MethodUsageResolutionCapability {
	fn solve_method_as_usage(&self, name: &String, argument_types: &List, invocation_context: &Context, type_parameters: &List) -> Optional;
}