use javaparser_core::com::github::javaparser::ast::body;
use javaparser_core::com::github::javaparser::ast::expr::ObjectCreationExpr;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedReferenceTypeDeclaration;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::util::ArrayList;
use java::util::List;

/// /// One Rust crate item (class, interface, enum, record, or anonymous
/// /// class). All computed information lives either on the item's Java AST
/// /// node (via {@link RustData}) or in {@link #info}; this class is the thin
/// /// registry entry that links the two.
pub struct RustItem {
	name: java::lang::String,
	module: java2rust::rust_package::RustPackage,
	visibility: /* Java */ java2rust::RustVisibility /**/,
	java: com::github::javaparser::ast::body::type_declaration::TypeDeclaration,
	anon: com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr,
	resolved: com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration,
	info: java2rust::type_info::TypeInfo,
	methods: java::util::List,
	fields: java::util::List,
	statics: java::util::List,
}

impl RustItem {
	pub fn new(name: &java::lang::String, module: &java2rust::rust_package::RustPackage, visibility: &/* Java */ java2rust::RustVisibility /**/, java: &com::github::javaparser::ast::body::type_declaration::TypeDeclaration, anon: &com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr, resolved: &com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> java2rust::rust_item::RustItem {
		self.name = name;
		self.module = module;
		self.visibility = visibility;
		self.java = java;
		self.anon = anon;
		self.resolved = resolved;
	}

	pub fn analyze(&mut self, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		for field in self.statics {
			field.analyze(transpiler)?;
		}
		for method in self.methods {
			method.analyze(transpiler);
		}
		// Anonymous classes never analyzed their fields (D-T12-2 parity).
		if self.anon == null {
			for field in self.fields {
				field.analyze(transpiler);
			}
		}
		self.info.analyze(self, transpiler);
	}

	pub fn id(&self) -> java::lang::String {
		if self.resolved != null {
			return self.resolved.get_id();
		}
		if self.anon != null {
			return format!("anon::{a0 = self.name}");
		}
		unimplemented!();
	}

	pub fn path(&self) -> java::lang::String {
		return "%s::%s".formatted(self.module.path, self.name);
	}

	/// /// Path used in supertrait / `impl … for …` positions: `pub` items
	/// /// print their crate path, other items print bare.
	pub fn impl_path(&self) -> java::lang::String {
		return if self.visibility == RustVisibility::java2rust::rust_visibility::RustVisibility::PUB { self.path() } else { self.name };
	}

	pub fn name(&self) -> java::lang::String {
		return self.name;
	}

	/// /// The field info for an instance field declarator, created (and stored
	/// /// on the node) when the declarator is first visited.
	pub fn field(&self, java: &com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> java2rust::field_info::FieldInfo {
		let mut field: FieldInfo = RustData::field(java)?;
		if field == null {
			field = FieldInfo::new(java);
			java.set_data(RustData::FIELD, field);
			self.fields.add(field);
		}
		return field;
	}

	/// /// The info for a static field declarator, created (and stored on the
	/// /// node) when the declarator is first visited.
	pub fn static_field(&self, field: &com::github::javaparser::ast::body::field_declaration::FieldDeclaration, declarator: &com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> java2rust::static_info::StaticInfo {
		let mut info: StaticInfo = RustData::static_field(declarator)?;
		if info == null {
			info = StaticInfo::new(field, declarator);
			declarator.set_data(RustData::STATIC, info);
			self.statics.add(info);
		}
		return info;
	}

	pub fn method(&self, java: &com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> java2rust::method_info::MethodInfo {
		let mut method: MethodInfo = RustData::method(java)?;
		if method == null {
			method = MethodInfo::new(self, java, &java.resolve());
			java.set_data(RustData::METHOD, method);
			self.methods.add(method);
		}
		return method;
	}

	pub fn constructor(&self, java: &com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration) -> java2rust::constructor_info::ConstructorInfo {
		let mut method: ConstructorInfo = RustData::constructor(java)?;
		if method == null {
			method = ConstructorInfo::new(self, java, &java.resolve());
			java.set_data(RustData::CONSTRUCTOR, method);
			self.methods.add(method);
		}
		return method;
	}

	pub fn initializer(&self, java: &com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> java2rust::init_info::InitInfo {
		let mut method: InitInfo = RustData::initializer(java)?;
		if method == null {
			method = InitInfo::new(self, java);
			java.set_data(RustData::INITIALIZER, method);
			self.methods.add(method);
		}
		return method;
	}

	/// /// Indents every line of a body one level, keeping blank lines bare
	/// /// (a blanket `\n` → `\n\t` replace left a stray tab on them).
	pub fn reindent(s: &java::lang::String) -> java::lang::String {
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

	pub fn to_string(&self) -> java::lang::String {
		return RustRender::render(self)?;
	}
}