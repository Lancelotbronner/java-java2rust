use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;

/// /// An instance (non-static) struct/enum field, stored on its
/// /// {@link VariableDeclarator} node.
pub struct FieldInfo {
	java: javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator,
	name: java::lang::String,
	rust_type: java::lang::String,
	rust_initializer: java::lang::String,
}

impl FieldInfo {
	fn new(java: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> crate::java2rust::field_info::FieldInfo {
		let mut self_ = FieldInfo {
			java: null,
			name: null,
			rust_type: null,
			rust_initializer: null,
		};

		self_.java = java;
		self_.name = Java2Rust::escape_keyword(&Java2Rust::camel_case_to_snake_case(&java.get_name_as_string()));
		self_
	}

	pub fn analyze(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		//TODO: use item's module to shorten the type via the imports
		//TODO: that means the transpiler needs something that can convert a type to an ID path?
		self.rust_type = transpiler.typeMapper.describe(&self.java.get_type());
		self.java.get_initializer().ifPresent(|initializer| self.rust_initializer = transpiler.describe(initializer, &self.rust_type.startsWith("&[")));
	}

	/// /// Whether this field carries a Java initializer that becomes a Rust field default.
	fn has_default(&self) -> bool {
		return self.java.get_initializer().isPresent();
	}

	/// /// The value a constructor's struct literal gives a field without a Java initializer:
	/// /// Java's own default for the type - `false` for a boolean, `0` for a number or a char
	/// /// (a Rust `u16`), the model's `null` for a reference.
	fn default_value(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> java::lang::String {
		let r#type: String = if self.rust_type != null { self.rust_type } else { transpiler.typeMapper.describe(&self.java.get_type()) };
		return crate::java2rust::field_info::FieldInfo::java_default(r#type);
	}

	/// /// Java's zero value for a field without a Java initializer.
	fn java_default(rust_type: &java::lang::String) -> java::lang::String {
		match rust_type {
			"bool" => "false",
			"i8" | "i16" | "u16" | "i32" | "i64" | "f32" | "f64" => "0",
			_ => "null",
		}
	}

	/// /// A Rust struct field with its Java initializer, when present.
	fn struct_field(&self) -> java::lang::String {
		let r#type: String = if self.rust_type != null { self.rust_type } else { self.java.get_type().to_string()? };
		return "%s: %s%s".formatted(self.name, r#type, if self.rust_initializer == null { "" } else { " = " + self.rust_initializer });
	}

	/// /// A bare field declaration, used in places that do not support struct field defaults.
	pub fn to_string(&self) -> java::lang::String {
		let r#type: String = if self.rust_type != null { self.rust_type } else { self.java.get_type().to_string()? };
		return "%s: %s".formatted(self.name, r#type);
	}
}