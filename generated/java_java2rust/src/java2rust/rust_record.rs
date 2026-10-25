use javaparser_core::com::github::javaparser::ast::expr::Expression;
use javaparser_core::com::github::javaparser::ast::type::Type;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedRecordDeclaration;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::util::ArrayList;
use java::util::List;
use java::util::StringJoiner;

pub trait RustRecord: java2rust::rust_item::RustItem {
	fn to_string(&self) -> String;
}

pub struct RustRecord {
	name: String,
	module: java2rust::rust_package::RustPackage,
	visibility: /* Java */ java2rust::RustVisibility /**/,
	methods: Vec<java2rust::i_rust_function::IRustFunction>,
	statics: Vec<java2rust::rust_static::RustStatic>,
	decl: com::github::javaparser::resolution::declarations::resolved_record_declaration::ResolvedRecordDeclaration,
	fields: Vec<java2rust::rust_field::RustField>,
	impls: java2rust::rust_impls::RustImpls,
	typarams: java2rust::rust_ty_params::RustTyParams,
}

impl java2rust::rust_item::RustItem for RustRecord {
	fn analyze(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		super.analyze(transpiler);
		for field in self.fields {
			field.analyze(transpiler, self);
		}
		self.typarams.analyze(self.decl, transpiler);
		self.impls.analyze(self.decl, transpiler)?;
	}
	fn id(&self) -> String { self.decl.get_id() }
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

impl java2rust::rust_record::RustRecord for RustRecord {
	fn to_string(&self) -> String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append("#[derive(Debug, Hash, Eq, PartialEq)]\n");
		sb.append(visibility);
		sb.append("struct ");
		sb.append(name);
		sb.append(self.typarams);
		if self.fields.isEmpty() {
			sb.append(';');
			return sb.toString();
		}
		sb.append(" {\n");
		for field in self.fields {
			sb.append('\t');
			sb.append(field);
			sb.append(",\n");
		}
		sb.append('}');
		let impl_: StringJoiner = StringJoiner::new("\n\n", &"\n\nimpl%s %s {\n".formatted(self.typarams, name), "}");
		impl_.setEmptyValue("");
		for field in statics {
			impl_.add(format!("\t{a0 = field.to_string().replace("\n", "\n\t")}"));
		}
		for method in methods {
			impl_.add(&method.toString());
		}
		sb.append(impl_);
		if !self.impls.is_empty() {
			sb.append("\n\n");
			sb.append(self.impls);
		}
		return sb.toString();
	}
}

impl RustRecord {
	fn new(name: String, module: &java2rust::rust_package::RustPackage, decl: &com::github::javaparser::resolution::declarations::resolved_record_declaration::ResolvedRecordDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> java2rust::rust_record::RustRecord {
		super(name, module, visibility);
		self.decl = decl;
		self.impls = RustImpls::new(self, self.typarams);
	}
}