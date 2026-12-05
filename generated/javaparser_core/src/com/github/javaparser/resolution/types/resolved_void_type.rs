use crate::com::github::javaparser::resolution::types::*;
use java::lang::*;

/// The special type void.
/// @author Federico Tomassetti
pub struct ResolvedVoidType;

impl ResolvedVoidType {
	fn new() -> ResolvedVoidType {
		ResolvedVoidType
	}

	pub fn describe(&self) -> String {
		return "void";
	}

	pub fn is_assignable_by(&self, other: &ResolvedType) -> bool {
		// In short, nothing can be assign to "void".
		return false;
	}

	pub fn is_void(&self) -> bool {
		return true;
	}

	pub fn to_descriptor(&self) -> String {
		return "V";
	}
}

impl ResolvedType for ResolvedVoidType {}

pub static INSTANCE: ResolvedType = ResolvedVoidType::new();