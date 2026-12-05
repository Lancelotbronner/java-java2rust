use crate::com::github::javaparser::resolution::logic::*;
use java::lang::*;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

/// @author Federico Tomassetti
pub struct ConflictingGenericTypesException {
	base: RuntimeException,
}

impl ConflictingGenericTypesException {
	pub fn new(formal_type: &ResolvedType, actual_type: &ResolvedType) -> ConflictingGenericTypesException {
		ConflictingGenericTypesException {
			base: RuntimeException::new(&String::format("No matching between %s (formal) and %s (actual)", formal_type, actual_type)),
		}
	}
}

impl java::io::Serializable for ConflictingGenericTypesException {}