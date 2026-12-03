use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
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
	fn default_value(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> java::lang::String {
		// The half Java builds with the implicit no-argument `super()` - the superclass
		// constructor this transpiler prints for it. Recomputed rather than read from
		// rustType: {@link RustItem.analyzeMembers} renders a constructor before it
		// analyzes the fields. A real `super(<args>)` replaces this entry instead, see
		// {@link ConstructorInfo}.
		/* final */ let r#type: String = if self.superclass != null { self.superclass.impl_path() } else { self.assumed };
		return r#type + "::new()";
	}
	/// /// A struct field is only `name: type`: a Rust field cannot carry a default value
	/// /// (`error[E0658]: default values on fields are experimental`). Its value lives in the
	/// /// constructor's struct literal instead - see {@link defaultValue}; a class with no
	/// /// constructor prints no literal, so its initializer lands nowhere.
	fn to_string(&self) -> java::lang::String {
		let r#type: String = if self.base.rust_type != null { self.base.rust_type } else { self.base.java.get_type().to_string()? };
		return "%s: %s".formatted(self.base.name, r#type);
	}
}

impl crate::java2rust::base_field_info::BaseFieldInfo for BaseFieldInfo {

}

impl BaseFieldInfo {
	fn new(superclass: &crate::java2rust::rust_item::RustItem) -> crate::java2rust::base_field_info::BaseFieldInfo {
		let mut self_ = BaseFieldInfo {
			base: // supplies the `base` name.
	FieldInfo::new(VariableDeclarator::new(ClassOrInterfaceType::new(superclass.name), "base")),
			superclass: null,
			assumed: null,
		};

		self_.superclass = superclass;
		self_.assumed = null;
		self_
	}

	fn new(qualified_name: &java::lang::String) -> crate::java2rust::base_field_info::BaseFieldInfo {
		let mut self_ = BaseFieldInfo {
			base: FieldInfo::new(VariableDeclarator::new(ClassOrInterfaceType::new(&qualified_name.substring(qualified_name.lastIndexOf('.') + 1)), "base")),
			superclass: null,
			assumed: null,
		};

		self_.superclass = null;
		self_.assumed = qualified_name.replace(".", "::");
		self_
	}
}