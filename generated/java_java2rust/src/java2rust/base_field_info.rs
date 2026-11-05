use javaparser_core::com::github::javaparser::ast::body::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::r#type::ClassOrInterfaceType;
// use org::jspecify::annotations::Nullable;  // no such package in this run

/// /// The composed superclass field of a subclass struct (`base: <superclass>`).
/// /// Rust has no class inheritance, so a Java `extends` becomes an inline field
/// /// holding the superclass struct — the rollback of D7, which copied the
/// /// inherited fields into the subclass instead.
pub trait BaseFieldInfo: crate::java2rust::field_info::FieldInfo {}

pub struct BaseFieldInfo {
	base: crate::java2rust::field_info::FieldInfo,
	superclass: crate::java2rust::rust_item::RustItem,
	assumed: java::lang::String,
}

impl crate::java2rust::field_info::FieldInfo for BaseFieldInfo {
	fn analyze(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) { self.base.rust_type = if self.superclass != null { self.superclass.impl_path() } else { self.assumed } }
	fn to_string(&self) -> java::lang::String {
		let r#type: String = if self.base.rust_type != null { self.base.rust_type } else { self.base.java.get_type().to_string()? };
		let initializer: Expression = self.base.java.get_initializer().orElse(null);
		if initializer == null || crate::java2rust::field_info::FieldInfo::is_call_initializer(initializer) {
			return "%s: %s".formatted(self.base.name, r#type);
		}
		let init: String = if self.base.rust_initializer == null { initializer.to_string()? } else { self.base.rust_initializer };
		return "%s: %s = %s".formatted(self.base.name, r#type, init);
	}
}

impl crate::java2rust::base_field_info::BaseFieldInfo for BaseFieldInfo {

}

impl BaseFieldInfo {
	fn new(superclass: &crate::java2rust::rust_item::RustItem) -> crate::java2rust::base_field_info::BaseFieldInfo {
		// supplies the `base` name.
		FieldInfo::new(VariableDeclarator::new(ClassOrInterfaceType::new(superclass.name), "base"));
		self.superclass = superclass;
		self.assumed = null;
	}

	fn new(qualified_name: &java::lang::String) -> crate::java2rust::base_field_info::BaseFieldInfo {
		FieldInfo::new(VariableDeclarator::new(ClassOrInterfaceType::new(&qualified_name.substring(qualified_name.lastIndexOf('.') + 1)), "base"));
		self.superclass = null;
		self.assumed = qualified_name.replace(".", "::");
	}
}