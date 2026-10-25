use javaparser_core::com::github::javaparser::ast::body::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::type::Type;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedInterfaceDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedReferenceType;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::util::ArrayList;
use java::util::List;
use java::util::StringJoiner;

pub trait RustInterface: java2rust::rust_item::RustItem {
	fn comment_prefix(&self) -> String;
	fn to_string(&self) -> String;
}

pub struct RustInterface {
	name: String,
	module: java2rust::rust_package::RustPackage,
	visibility: /* Java */ java2rust::RustVisibility /**/,
	methods: Vec<java2rust::i_rust_function::IRustFunction>,
	statics: Vec<java2rust::rust_static::RustStatic>,
	java: com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration,
	decl: com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration,
	fields: Vec<java2rust::rust_field::RustField>,
	params: Vec<String>,
	supertraits: Vec<String>,
	blank_between_bodyless: bool,
}

impl java2rust::rust_item::RustItem for RustInterface {
	fn analyze(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		super.analyze(transpiler);
		for field in self.fields {
			field.analyze(transpiler, self)?;
		}
		// Supertraits from the `extends` clause.
		for t in self.java.get_extended_types() {
			let r0 = 'try0: {
				let ref_: ResolvedReferenceType = match t.resolve().as_reference_type() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				let item: RustItem = transpiler.item(&ref_.get_id());
				self.supertraits.add(if item != null { item.impl_path() } else { transpiler.type_name(ref_) });
				break 'try0 Ok(());
			};
			match r0 {
				Err(e @ Throwable) => {
					System::err.println(e);
					self.supertraits.add(&"/* %s */".formatted(&e.getMessage()));
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		for param in self.decl.get_type_parameters() {
			let r1 = 'try1: {
				if !param.is_bounded() {
					self.params.add(&param.get_name());
					continue;
				}
				let sb: StringBuilder = StringBuilder::new();
				sb.append(&param.get_name());
				sb.append(": ");
				let bounds: StringJoiner = StringJoiner::new("+");
				for bound in param.get_bounds() {
					bounds.add(&match transpiler.describe(&bound.get_type()) {
						Err(e) => break 'try1 Err(e),
						Ok(s) => s,
					});
				}
				sb.append(bounds);
				self.params.add(&sb.toString());
				break 'try1 Ok(());
			};
			match r1 {
				Err(e @ Throwable) => {
					System::err.println(e);
					self.params.add(&"/* %s */ %s".formatted(&e.getMessage(), &param.get_name()));
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
	}
	fn id(&self) -> String { self.decl.get_id() }
	fn path(&self) -> String { "%s::%s".formatted(module.path, name) }
	/// /// Path used in supertrait / `impl … for …` positions: `pub` items
	/// /// print their crate path, other items print bare.
	fn impl_path(&self) -> String { if self.visibility == RustVisibility::java2rust::rust_visibility::RustVisibility::PUB { self.path() } else { self.name } }
	fn name(&self) -> String { self.name }
	fn field(&self, name: String, type_: &com::github::javaparser::ast::type::type::Type, initializer: &com::github::javaparser::ast::expr::expression::Expression) -> java2rust::rust_field::RustField { null }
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

impl java2rust::rust_interface::RustInterface for RustInterface {
	fn comment_prefix(&self) -> String {
		let comment: String = Java2Rust::render_comment(&self.java.get_comment().orElse(null))?;
		return if comment.isEmpty() { "" } else { format!("{comment}\n") };
	}
	fn to_string(&self) -> String {
		let sb: StringBuilder = StringBuilder::new();
		// Class traits (decl == null) do not repeat the class comment.
		if self.decl != null {
			sb.append(&self.comment_prefix()?);
		}
		sb.append(visibility);
		sb.append("trait ");
		sb.append(name);
		if !self.supertraits.isEmpty() {
			sb.append(": ").append(&String::join(", ", self.supertraits));
		}
		let params: StringJoiner = StringJoiner::new(", ", "<", ">");
		params.setEmptyValue("");
		for param in self.params {
			params.add(param);
		}
		sb.append(params);
		// D5: empty traits get braces (`trait X;` is a Rust parse error).
		if self.fields.isEmpty() && methods.isEmpty() {
			sb.append(" {}");
			return sb.toString();
		}
		sb.append(" {\n");
		for field in self.fields {
			sb.append('\t');
			sb.append(field);
			sb.append(",\n");
		}
		let mut first: bool = true;
		for method in methods {
			// class traits (their entries render bodyless).
			if !first && self.blank_between_bodyless {
				sb.append('\n');
			}
			first = false;
			// Re-indent every line (comments included) to the trait-body indent.
			let rendered: String = if method instanceof RustMethod { (if self.decl == null { rm.to_class_trait_method()? } else { rm.to_trait_method()? }) } else { method.toString() };
			sb.append('\t');
			sb.append(&rendered.replace("\n", "\n\t"));
			sb.append('\n');
		}
		sb.append('}');
		return sb.toString();
	}
}

impl RustInterface {
	fn new(name: String, module: &java2rust::rust_package::RustPackage, java: &com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, decl: &com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> java2rust::rust_interface::RustInterface {
		this(name, module, java, decl, visibility, true);
	}

	fn new(name: String, module: &java2rust::rust_package::RustPackage, java: &com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, decl: &com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/, blank_between_bodyless: bool) -> java2rust::rust_interface::RustInterface {
		super(name, module, visibility);
		self.java = java;
		self.decl = decl;
		self.blankBetweenBodyless = blank_between_bodyless;
	}
}