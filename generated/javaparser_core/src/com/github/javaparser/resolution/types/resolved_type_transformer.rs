use crate::com::github::javaparser::resolution::types::*;

/// @author Federico Tomassetti
pub trait ResolvedTypeTransformer {
	fn transform(&self, r#type: &ResolvedType) -> ResolvedType;
}