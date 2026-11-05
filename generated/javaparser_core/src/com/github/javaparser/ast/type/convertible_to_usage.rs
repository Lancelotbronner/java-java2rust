use crate::com::github::javaparser::resolution::context::Context;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

/// Convert a {@link Type} into a {@link ResolvedType}.
pub trait ConvertibleToUsage {
	fn convert_to_usage(&self, context: &crate::com::github::javaparser::resolution::context::Context) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
}