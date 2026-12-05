use crate::com::github::javaparser::resolution::declarations::*;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

/// Declaration of a value.
/// @author Federico Tomassetti
pub trait ResolvedValueDeclaration: ResolvedDeclaration {
	/// Type of the declaration.
	fn get_type(&self) -> ResolvedType;
}