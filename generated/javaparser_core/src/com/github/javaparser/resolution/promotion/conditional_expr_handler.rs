use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

pub trait ConditionalExprHandler {
	fn resolve_type(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
}