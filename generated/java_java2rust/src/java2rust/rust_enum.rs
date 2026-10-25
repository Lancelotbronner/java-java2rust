use javaparser_core::com::github::javaparser::ast::NodeList;
use javaparser_core::com::github::javaparser::ast::body::EnumDeclaration;
use javaparser_core::com::github::javaparser::ast::expr::Expression;
use javaparser_core::com::github::javaparser::ast::type::Type;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedEnumDeclaration;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::util::ArrayList;
use java::util::List;
use java::util::StringJoiner;

pub trait RustEnum: java2rust::rust_item::RustItem {
	/// /// Registers an enum constant (unit variant) with its constructor args.
	fn constant(&self, name: String, args: &com::github::javaparser::ast::node_list::NodeList);
	fn comment_prefix(&self) -> String;
	/// /// WS7: constructor fields move out of the enum body into a match-based
	/// /// accessor (`pub fn code(self) -> i32 { match self { … } }`).
	fn accessor(&self, field: &java2rust::rust_field::RustField, index: i32) -> String;
	fn to_string(&self) -> String;
}

pub struct RustEnum {
	name: String,
	module: java2rust::rust_package::RustPackage,
	visibility: /* Java */ java2rust::RustVisibility /**/,
	methods: Vec<java2rust::i_rust_function::IRustFunction>,
	statics: Vec<java2rust::rust_static::RustStatic>,
	java: com::github::javaparser::ast::body::enum_declaration::EnumDeclaration,
	resolved: com::github::javaparser::resolution::declarations::resolved_enum_declaration::ResolvedEnumDeclaration,
	fields: Vec<java2rust::rust_field::RustField>,
	constants: Vec<String>,
	constant_args: Vec<Vec<com::github::javaparser::ast::expr::expression::Expression>>,
	semicolon: bool,
	arg_values: Vec<Vec<String>>,
}

impl java2rust::rust_item::RustItem for RustEnum {
	fn analyze(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		super.analyze(transpiler);
		for field in self.fields {
			field.analyze(transpiler, self)?;
		}
		for args in self.constant_args {
			let rendered: Vec<String> = ArrayList::new();
			for arg in args {
				rendered.add(&transpiler.describe(arg));
			}
			self.arg_values.add(rendered);
		}
	}
	fn id(&self) -> String { self.resolved.get_id() }
	fn path(&self) -> String { "%s::%s".formatted(module.path, name) }
	/// /// Path used in supertrait / `impl … for …` positions: `pub` items
	/// /// print their crate path, other items print bare.
	fn impl_path(&self) -> String { if self.visibility == RustVisibility::java2rust::rust_visibility::RustVisibility::PUB { self.path() } else { self.name } }
	fn name(&self) -> String { self.name }
	/// /// Creates and returns a new field.
	fn field(&self, name: String, type_: &com::github::javaparser::ast::type::type::Type, initializer: &com::github::javaparser::ast::expr::expression::Expression) -> java2rust::rust_field::RustField {
		let field: RustField = RustField::new(name, type_, initializer);
		self.fields.add(field);
		return field;
	}
	fn static_field(&self, field: &com::github::javaparser::ast::body::field_declaration::FieldDeclaration, declarator: &com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> java2rust::rust_static::RustStatic {
		let tmp: RustStatic = RustStatic::new(self, field, declarator);
		self.statics.add(tmp);
		return tmp;
	}
	fn method(&self, java: &com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> java2rust::rust_method::RustMethod {
		let rust: RustMethod = RustMethod::new(self, java, &java.resolve());
		self.methods.add(rust);
		return rust;
	}
	fn constructor(&self, java: &com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration) -> java2rust::rust_constructor::RustConstructor {
		let rust: RustConstructor = RustConstructor::new(self, java, &java.resolve());
		self.methods.add(rust);
		return rust;
	}
	fn initializer(&self, java: &com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> java2rust::rust_initializer::RustInitializer {
		let rust: RustInitializer = RustInitializer::new(self, java);
		self.methods.add(rust);
		return rust;
	}
}

impl java2rust::rust_enum::RustEnum for RustEnum {
	/// /// Registers an enum constant (unit variant) with its constructor args.
	fn constant(&self, name: String, args: &com::github::javaparser::ast::node_list::NodeList) {
		self.constants.add(&Java2Rust::to_pascal_case(name));
		self.constant_args.add(args);
	}
	fn comment_prefix(&self) -> String {
		let comment: String = Java2Rust::render_comment(&self.java.get_comment().orElse(null))?;
		return if comment.isEmpty() { "" } else { format!("{comment}\n") };
	}
	/// /// WS7: constructor fields move out of the enum body into a match-based
	/// /// accessor (`pub fn code(self) -> i32 { match self { … } }`).
	fn accessor(&self, field: &java2rust::rust_field::RustField, index: i32) -> String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append("pub fn ").append(field.name).append("(self) -> ").append(if field.rustType != null { field.rustType } else { "/* Java */" }).append(" {\n");
		sb.append("\tmatch self {\n");
		for i in 0..self.constants.size() {
			let args: Vec<String> = self.arg_values.get(i);
			let value: String = if index < args.size() { args.get(index) } else { "()" };
			sb.append("\t\t").append(name).append("::").append(&self.constants.get(i)).append(" => ").append(value).append(",\n");
		}
		sb.append("\t}\n}");
		return sb.toString();
	}
	fn to_string(&self) -> String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append(&self.comment_prefix()?);
		sb.append(visibility);
		sb.append("enum ");
		sb.append(name);
		if self.constants.isEmpty() {
			sb.append(';');
			return sb.toString();
		}
		let rust_methods: Vec<RustMethod> = ArrayList::new();
		for method in methods {
			if method instanceof RustMethod {
				rust_methods.add(m);
			}
		}
		// WS7: the impl block holds the enum's methods only when every one of
		// them has a valid Rust form (public, non-abstract); otherwise the
		// methods are omitted (see canConvertAbstractEnumImplementsToRust).
		let emit_methods: bool = !rust_methods.isEmpty() && rust_methods.stream().allMatch(|m| m.java.is_public() && m.java.get_body().isPresent());
		let has_args: bool = self.constant_args.stream().anyMatch(|args| !args.isEmpty());
		let impl_entries: Vec<String> = ArrayList::new();
		if has_args {
			for i in 0..self.fields.size() {
				impl_entries.add(&self.accessor(&self.fields.get(i), i));
			}
		}
		if emit_methods {
			for m in rust_methods {
				impl_entries.add(&m.to_string()?);
			}
		}
		// Trailing comma on the last constant when the Java declaration had a
		// `;` and the Rust output represents everything after it (an impl
		// block follows) or nothing does (no methods to omit).
		let last_comma: bool = self.semicolon && (emit_methods || (has_args && !self.fields.isEmpty()) || rust_methods.isEmpty());
		sb.append(" {\n");
		for i in 0..self.constants.size() {
			sb.append('\t');
			sb.append(&self.constants.get(i));
			if i < self.constants.size() - 1 || last_comma {
				sb.append(',');
			}
			sb.append('\n');
		}
		sb.append('}');
		let impl_: StringJoiner = StringJoiner::new("\n\n", format!("\n\nimpl {name} {\n"), "\n}");
		impl_.setEmptyValue("");
		for entry in impl_entries {
			impl_.add(format!("\t{a0 = java2rust::rust_item::RustItem::reindent(entry)}"));
		}
		sb.append(impl_);
		return sb.toString();
	}
}

impl RustEnum {
	fn new(java: &com::github::javaparser::ast::body::enum_declaration::EnumDeclaration, module: &java2rust::rust_package::RustPackage, semicolon: bool) -> java2rust::rust_enum::RustEnum {
		super(&java.get_name_as_string(), module, &RustVisibility::pub_(&java.is_public()));
		self.java = java;
		self.resolved = java.resolve();
		self.semicolon = semicolon;
	}
}