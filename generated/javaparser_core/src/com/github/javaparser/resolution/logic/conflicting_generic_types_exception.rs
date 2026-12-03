use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

/// @author Federico Tomassetti
pub struct ConflictingGenericTypesException {
	base: java::lang::RuntimeException,
}

impl ConflictingGenericTypesException {
	pub fn new(formal_type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType, actual_type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::logic::conflicting_generic_types_exception::ConflictingGenericTypesException {
		let mut self_ = ConflictingGenericTypesException {
			base: RuntimeException::new(&String::format("No matching between %s (formal) and %s (actual)", formal_type, actual_type)),
		};
		self_
	}
}

impl java::io::Serializable for ConflictingGenericTypesException {}