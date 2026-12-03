use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::expr::expression::Expression;
use javaparser_core::com::github::javaparser::quality::not_null::NotNull;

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
	}

	/// /// The value a constructor's struct literal gives this field: its initializer when that
	/// /// prints, otherwise Java's own default for the type - `false` for a boolean, `0` for a
	/// /// number or a char (a Rust `u16`), the model's `null` for a reference. See {@link
	/// /// ConstructorInfo}, which renders a literal before the fields are analyzed - hence the
	/// /// local fallback for the type.
	fn default_value(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> java::lang::String {
		/* final */ let initializer: Expression = self.java.get_initializer().orElse(null);
		if initializer != null && !crate::java2rust::field_info::FieldInfo::is_call_initializer(initializer) {
			if self.rust_initializer == null {
				// An array field is declared `&[T]`, so its value in the constructor's struct
				// literal prints as a reference (cf. RustVisitor's `sliceSite`). The type is read
				// locally: a constructor renders its literal before the fields are analyzed.
				/* final */ let r#type: String = if self.rust_type != null { self.rust_type } else { transpiler.typeMapper.describe(&self.java.get_type()) };
				self.rust_initializer = transpiler.describe(initializer, &r#type.startsWith("&["));
			}
			return self.rust_initializer;
		}
		let r#type: String = if self.rust_type != null { self.rust_type } else { transpiler.typeMapper.describe(&self.java.get_type()) };
		return crate::java2rust::field_info::FieldInfo::java_default(r#type);
	}

	/// /// D3: a call initializer (a factory call like `java.util.List.of("a")` or an object
	/// /// creation) has no printable Rust form, so {@link defaultValue} falls back to Java's
	/// /// own default; a lambda/method-reference/literal initializer prints there (a
	/// /// `Supplier` field fed `|| "x"` in the constructor's literal).
	fn is_call_initializer(e: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression) -> bool {
		return e.is_method_call_expr() || e.is_object_creation_expr();
	}

	/// /// Java's zero value for a field whose initializer cannot print.
	fn java_default(rust_type: &java::lang::String) -> java::lang::String {
		match rust_type {
			"bool" => "false",
			"i8" | "i16" | "u16" | "i32" | "i64" | "f32" | "f64" => "0",
			_ => "null",
		}
	}

	/// /// A struct field is only `name: type`: a Rust field cannot carry a default value
	/// /// (`error[E0658]: default values on fields are experimental`). Its value lives in the
	/// /// constructor's struct literal instead - see {@link defaultValue}; a class with no
	/// /// constructor prints no literal, so its initializer lands nowhere.
	pub fn to_string(&self) -> java::lang::String {
		let r#type: String = if self.rust_type != null { self.rust_type } else { self.java.get_type().to_string()? };
		return "%s: %s".formatted(self.name, r#type);
	}
}