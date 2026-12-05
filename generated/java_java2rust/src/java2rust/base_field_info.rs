use crate::java2rust::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
// use org::jspecify::annotations::Nullable;  // no such package in this run

/// /// The composed superclass field of a subclass struct (`base: <superclass>`).
/// /// Rust has no class inheritance, so a Java `extends` becomes an inline field
/// /// holding the superclass struct.
pub trait BaseFieldInfo: FieldInfo {}

pub struct BaseFieldInfo {
	base: FieldInfo,
	superclass: RustItem,
	module: RustPackage,
	assumed: String,
}

impl FieldInfo for BaseFieldInfo {
	fn analyze(&mut self, transpiler: &JavaTranspiler) { self.base.rust_type = if self.superclass != null && self.superclass.resolved != null { transpiler.typeMapper.describe(self.superclass.resolved, self.module) } else { if self.superclass != null { self.superclass.impl_path() } else { self.assumed } } }
	/// /// Whether this field carries a Java initializer that becomes a Rust field default.
	fn has_default(&self) -> bool { self.base.java.get_initializer().isPresent() }
	fn default_value(&self, transpiler: &JavaTranspiler) -> String {
		// The half Java builds with the implicit no-argument `super()` - the superclass
		// constructor this transpiler prints for it. Recomputed rather than read from
		// rustType: {@link RustItem.analyzeMembers} renders a constructor before it
		// analyzes the fields. A real `super(<args>)` replaces this entry instead, see
		// {@link ConstructorInfo}.
		/* final */ let r#type: String = if self.superclass != null && self.superclass.resolved != null { transpiler.typeMapper.describe(self.superclass.resolved, self.module) } else { if self.superclass != null { self.superclass.impl_path() } else { self.assumed } };
		return r#type + "::new()";
	}
	/// /// A Rust struct field with its Java initializer, when present.
	fn struct_field(&self) -> String {
		let r#type: String = if self.base.rust_type != null { self.base.rust_type } else { self.base.java.get_type().to_string()? };
		return "%s: %s%s".formatted(self.base.name, r#type, if self.base.rust_initializer == null { "" } else { " = " + self.base.rust_initializer });
	}
	/// /// A bare field declaration, used in places that do not support struct field defaults.
	fn to_string(&self) -> String {
		let r#type: String = if self.base.rust_type != null { self.base.rust_type } else { self.base.java.get_type().to_string()? };
		return "%s: %s".formatted(self.base.name, r#type);
	}
}

impl BaseFieldInfo for BaseFieldInfo {

}

impl BaseFieldInfo {
	fn new(superclass: &RustItem, module: &RustPackage) -> BaseFieldInfo {
		let mut self_ = BaseFieldInfo {
			base: // supplies the `base` name.
	FieldInfo::new(VariableDeclarator::new(ClassOrInterfaceType::new(superclass.name), "base")),
			superclass: null,
			module: null,
			assumed: null,
		};

		self_.superclass = superclass;
		self_.module = module;
		self_.assumed = null;
		self_
	}

	fn new(qualified_name: &String, module: &RustPackage) -> BaseFieldInfo {
		let mut self_ = BaseFieldInfo {
			base: FieldInfo::new(VariableDeclarator::new(ClassOrInterfaceType::new(&qualified_name.substring(qualified_name.lastIndexOf('.') + 1)), "base")),
			superclass: null,
			module: null,
			assumed: null,
		};

		self_.superclass = null;
		self_.module = module;
		let last_dot: i32 = qualified_name.lastIndexOf('.');
		let package_name: String = if last_dot < 0 { "" } else { qualified_name.substring(0, last_dot) };
		let simple_name: String = qualified_name.substring(last_dot + 1);
		self_.assumed = if module.imports_type(qualified_name, qualified_name, package_name) { Java2Rust::escape_keyword(simple_name) } else { qualified_name.replace(".", "::") };
		self_
	}
}