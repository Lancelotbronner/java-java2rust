use javaparser_core::com::github::javaparser::ast::body::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::expr::Expression;
use javaparser_core::com::github::javaparser::quality::NotNull;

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
		self.java = java;
		self.name = Java2Rust::escape_keyword(&Java2Rust::camel_case_to_snake_case(&java.get_name_as_string()));
	}

	pub fn analyze(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		//TODO: use item's module to shorten the type via the imports
		//TODO: that means the transpiler needs something that can convert a type to an ID path?
		self.rust_type = transpiler.typeMapper.describe(&self.java.get_type());
		let initializer: Expression = self.java.get_initializer().orElse(null);
		if initializer != null && !crate::java2rust::field_info::FieldInfo::is_call_initializer(initializer) {
			self.rust_initializer = transpiler.describe(initializer);
		}
	}

	/// /// D3: call initializers (factory calls like `java.util.List.of("a")`
	/// /// and object creation) are dropped because Rust struct fields have no
	/// /// default values. Lambda/method-reference/literal initializers still
	/// /// print (e.g. `s: Supplier = || "x"`).
	fn is_call_initializer(e: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression) -> bool {
		return e.is_method_call_expr() || e.is_object_creation_expr();
	}

	pub fn to_string(&self) -> java::lang::String {
		let r#type: String = if self.rust_type != null { self.rust_type } else { self.java.get_type().to_string()? };
		let initializer: Expression = self.java.get_initializer().orElse(null);
		if initializer == null || crate::java2rust::field_info::FieldInfo::is_call_initializer(initializer) {
			return "%s: %s".formatted(self.name, r#type);
		}
		let init: String = if self.rust_initializer == null { initializer.to_string()? } else { self.rust_initializer };
		return "%s: %s = %s".formatted(self.name, r#type, init);
	}
}