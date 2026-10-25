use crate::com::github::javaparser::resolution::Context;
use crate::com::github::javaparser::resolution::types::ResolvedType;

/// Convert a {@link Type} into a {@link ResolvedType}.
pub trait ConvertibleToUsage {
	fn convert_to_usage(&self, context: &com::github::javaparser::resolution::context::Context) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType;
}