/// @author Federico Tomassetti
pub trait ResolvedTypeTransformer {
	fn transform(&self, r#type: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType;
}