use javaparser_core::com::github::javaparser::ast::body;
use javaparser_core::com::github::javaparser::ast::expr::Expression;
use javaparser_core::com::github::javaparser::ast::type::Type;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::util::ArrayList;
use java::util::List;

pub struct RustItem {
	name: String,
	module: java2rust::rust_package::RustPackage,
	visibility: /* Java */ java2rust::RustVisibility /**/,
	methods: Vec<java2rust::i_rust_function::IRustFunction>,
	statics: Vec<java2rust::rust_static::RustStatic>,
}

impl RustItem {
	fn new(name: String, module: &java2rust::rust_package::RustPackage, visibility: &/* Java */ java2rust::RustVisibility /**/) -> java2rust::rust_item::RustItem {
		self.name = name;
		self.module = module;
		self.visibility = visibility;
	}

	pub fn analyze(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
		for field in self.statics {
			field.analyze(transpiler, self);
		}
		for method in self.methods {
			method.analyze(transpiler, self);
		}
	}

	pub fn id(&self) -> String {}

	pub fn path(&self) -> String {}

	/// /// Path used in supertrait / `impl … for …` positions: `pub` items
	/// /// print their crate path, other items print bare.
	pub fn impl_path(&self) -> String {
		return if self.visibility == RustVisibility::java2rust::rust_visibility::RustVisibility::PUB { self.path() } else { self.name };
	}

	pub fn name(&self) -> String {
		return self.name;
	}

	pub fn field(&self, name: String, type_: &com::github::javaparser::ast::type::type::Type, initializer: &com::github::javaparser::ast::expr::expression::Expression) -> java2rust::rust_field::RustField {
		unimplemented!();
	}

	pub fn static_field(&self, field: &com::github::javaparser::ast::body::field_declaration::FieldDeclaration, declarator: &com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> java2rust::rust_static::RustStatic {
		let tmp: RustStatic = RustStatic::new(self, field, declarator);
		self.statics.add(tmp);
		return tmp;
	}

	pub fn method(&self, java: &com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> java2rust::rust_method::RustMethod {
		let rust: RustMethod = RustMethod::new(self, java, &java.resolve());
		self.methods.add(rust);
		return rust;
	}

	pub fn constructor(&self, java: &com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration) -> java2rust::rust_constructor::RustConstructor {
		let rust: RustConstructor = RustConstructor::new(self, java, &java.resolve());
		self.methods.add(rust);
		return rust;
	}

	pub fn initializer(&self, java: &com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> java2rust::rust_initializer::RustInitializer {
		let rust: RustInitializer = RustInitializer::new(self, java);
		self.methods.add(rust);
		return rust;
	}

	/// /// Indents every line of a body one level, keeping blank lines bare
	/// /// (a blanket `\n` → `\n\t` replace left a stray tab on them).
	pub fn reindent(s: String) -> String {
		/* final */ let lines: [String; _] = s.split("\n", -1);
		/* final */ let sb: StringBuilder = StringBuilder::new();
		for i in 0..lines.length {
			if i > 0 {
				sb.append(if lines[i].isEmpty() { "\n" } else { "\n\t" });
			}
			sb.append(lines[i]);
		}
		return sb.toString();
	}
}