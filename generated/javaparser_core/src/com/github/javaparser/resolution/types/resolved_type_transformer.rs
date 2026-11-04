/// @author Federico Tomassetti
pub trait ResolvedTypeTransformer {
	fn transform(&self, r#type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
}