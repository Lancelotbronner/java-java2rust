use javaparser_core::com::github::javaparser::ast::expr::Expression;
use javaparser_core::com::github::javaparser::ast::type::Type;
use javaparser_core::com::github::javaparser::quality::NotNull;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use commons_lang3::org::jspecify::annotations::Nullable;

pub struct RustField {
	name: String,
	java_type: com::github::javaparser::ast::type::type::Type,
	resolved_type: com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	java_initializer: com::github::javaparser::ast::expr::expression::Expression,
	rust_type: String,
	rust_initializer: String,
}

impl RustField {
	fn new(name: String, java_type: &com::github::javaparser::ast::type::type::Type, java_initializer: &com::github::javaparser::ast::expr::expression::Expression) -> java2rust::rust_field::RustField {
		self.name = Java2Rust::escape_keyword(&Java2Rust::camel_case_to_snake_case(name));
		self.javaType = java_type;
		self.resolvedType = null;
		self.javaInitializer = java_initializer;
	}

	fn new(name: String, resolved_type: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> java2rust::rust_field::RustField {
		self.name = Java2Rust::escape_keyword(&Java2Rust::camel_case_to_snake_case(name));
		self.javaType = null;
		self.resolvedType = resolved_type;
		self.javaInitializer = null;
	}

	pub fn analyze(&mut self, transpiler: &java2rust::java_transpiler::JavaTranspiler, item: &java2rust::rust_item::RustItem) /* thrown(java.lang.UnsupportedOperationException) */ {
		//TODO: that means the transpiler needs something that can convert a type to an ID path?
		if self.resolved_type != null {
			self.rust_type = transpiler.describe(self.resolved_type)?;
		}else if self.java_type != null {
			self.rust_type = transpiler.describe(self.java_type)?;
		}
		if self.java_initializer != null && !java2rust::rust_field::RustField::is_call_initializer(self.java_initializer) {
			self.rust_initializer = transpiler.describe(self.java_initializer);
		}
	}

	/// /// D3: call initializers (factory calls like `java.util.List.of("a")`
	/// /// and object creation) are dropped because Rust struct fields have no
	/// /// default values. Lambda/method-reference/literal initializers still
	/// /// print (e.g. `s: Supplier = || "x"`).
	fn is_call_initializer(e: &com::github::javaparser::ast::expr::expression::Expression) -> bool {
		return e.is_method_call_expr() || e.is_object_creation_expr();
	}

	pub fn to_string(&self) -> String {
		let type_: String = if self.rust_type != null { self.rust_type } else { (if self.java_type != null { self.java_type.to_string() } else { "/* Java */" }) };
		if self.java_initializer == null || java2rust::rust_field::RustField::is_call_initializer(self.java_initializer) {
			return "%s: %s".formatted(self.name, type_);
		}
		let initializer: String = if self.rust_initializer == null { self.java_initializer.to_string() } else { self.rust_initializer };
		return "%s: %s = %s".formatted(self.name, type_, initializer);
	}
}