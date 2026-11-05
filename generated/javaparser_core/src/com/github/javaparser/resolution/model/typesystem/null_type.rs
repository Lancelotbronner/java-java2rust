use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

/// This is a virtual type used to represent null values.
/// @author Federico Tomassetti
pub struct NullType;

impl NullType {
	fn new() -> crate::com::github::javaparser::resolution::model::typesystem::null_type::NullType {
		let mut self_ = NullType;
	// prevent instantiation
		self_
	}

	pub fn is_array(&self) -> bool {
		return false;
	}

	pub fn is_null(&self) -> bool {
		return true;
	}

	pub fn is_reference_type(&self) -> bool {
		return false;
	}

	pub fn describe(&self) -> java::lang::String {
		return "null";
	}

	pub fn is_type_variable(&self) -> bool {
		return false;
	}

	pub fn is_assignable_by(&self, other: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		return Err(UnsupportedOperationException::new("It does not make sense to assign a value to null, it can only be assigned"));
	}
}

impl crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType for NullType {}

pub static INSTANCE: crate::com::github::javaparser::resolution::model::typesystem::null_type::NullType = NullType::new();