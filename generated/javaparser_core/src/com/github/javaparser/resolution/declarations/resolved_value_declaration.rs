use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

/// Declaration of a value.
/// @author Federico Tomassetti
pub trait ResolvedValueDeclaration: crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration {
	/// Type of the declaration.
	fn get_type(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
}