/// The special type void.
/// @author Federico Tomassetti
pub struct ResolvedVoidType;

impl ResolvedVoidType {
	fn new() -> crate::com::github::javaparser::resolution::types::resolved_void_type::ResolvedVoidType {
		let mut self_ = ResolvedVoidType;
		self_
	}

	pub fn describe(&self) -> java::lang::String {
		return "void";
	}

	pub fn is_assignable_by(&self, other: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		// In short, nothing can be assign to "void".
		return false;
	}

	pub fn is_void(&self) -> bool {
		return true;
	}

	pub fn to_descriptor(&self) -> java::lang::String {
		return "V";
	}
}

impl crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType for ResolvedVoidType {}

pub static INSTANCE: crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType = ResolvedVoidType::new();