use javaparser_core::com::github::javaparser::ast::ImportDeclaration;
use javaparser_core::com::github::javaparser::ast::body::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::body::EnumDeclaration;
use javaparser_core::com::github::javaparser::ast::body::RecordDeclaration;
use javaparser_core::com::github::javaparser::ast::comments::Comment;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedClassDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedInterfaceDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedRecordDeclaration;
use commons_lang3::org::apache::commons::lang3::StringUtils;
use commons_lang3::org::jspecify::annotations::NonNull;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::io::IOException;
use java::nio::file::Files;
use java::nio::file::Path;
use java::util;
use java::util::stream::Stream;

pub trait RustPackage: java2rust::rust_item::RustItem {
	fn is_empty(&self) -> bool;
	/// /// Stores the package-level comment(s): `direct` is attached to the
	/// /// PackageDeclaration, `unit` to the CompilationUnit (a javadoc directly
	/// /// above `package` ends up there). The javadoc renders as inner doc
	/// /// comments (`///!`) first, then any direct non-javadoc comment.
	fn set_package_comment(&mut self, direct: &com::github::javaparser::ast::comments::comment::Comment, unit: &com::github::javaparser::ast::comments::comment::Comment) /* thrown(java.lang.IllegalStateException) */;
	/// /// Returns a stream that iterates through parent modules starting at the current module.
	fn ancestors(&self) -> /* Java */ java::util::stream::Stream /**/;
	fn module_if_not_top(&self) -> java2rust::rust_package::RustPackage;
	/// /// Returns a stream that iterates through parent modules starting at the current module.
	fn ancestors_without_top(&self) -> /* Java */ java::util::stream::Stream /**/;
	fn use_(&self) -> String;
	fn locate(&self, path: String) -> java2rust::rust_package::RustPackage;
	fn delete(&self);
	fn parent(&self) -> java2rust::rust_package::RustPackage;
	fn submodules(&self) -> Vec<java2rust::rust_package::RustPackage>;
	fn items(&self) -> Vec<java2rust::rust_item::RustItem>;
	fn qualified_name(&self) -> String;
	/// /// Creates and returns a directory new submodule.
	fn submodule(&self, name: String, visibility: &/* Java */ java2rust::RustVisibility /**/) -> java2rust::rust_package::RustPackage;
	/// /// Creates and returns a local module.
	fn mod_(&self, name: String, visibility: &/* Java */ java2rust::RustVisibility /**/) -> java2rust::rust_package::RustPackage;
	/// /// Declares and returns a new class.
	fn clazz(&self, name: String, java: &com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, decl: &com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> java2rust::rust_item::RustItem;
	//	public <T extends RustItem> item(T item) {
	//		items.add(item);
	//		return item;
	//	}
	/// /// Declares and returns a new record.
	fn record(&self, name: String, java: &com::github::javaparser::ast::body::record_declaration::RecordDeclaration, decl: &com::github::javaparser::resolution::declarations::resolved_record_declaration::ResolvedRecordDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> java2rust::rust_item::RustItem;
	/// /// Declares and returns a new trait.
	fn trait_(&self, name: String, java: &com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, decl: &com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> java2rust::rust_item::RustItem;
	/// /// Declares and returns a new enum.
	fn enumeration(&self, java: &com::github::javaparser::ast::body::enum_declaration::EnumDeclaration, semicolon: bool) -> java2rust::rust_item::RustItem;
	/// /// Declares and returns a new use.
	fn use_(&self, java: &com::github::javaparser::ast::import_declaration::ImportDeclaration) -> java2rust::rust_import::RustImport;
	fn generate(&self, parent: &/* Java */ java::nio::file::Path /**/);
}

pub struct RustPackage {
	name: String,
	module: java2rust::rust_package::RustPackage,
	visibility: /* Java */ java2rust::RustVisibility /**/,
	java: com::github::javaparser::ast::body::type_declaration::TypeDeclaration,
	anon: com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr,
	resolved: com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration,
	info: java2rust::type_info::TypeInfo,
	methods: Vec<java2rust::function_info::FunctionInfo>,
	fields: Vec<java2rust::field_info::FieldInfo>,
	statics: Vec<java2rust::static_info::StaticInfo>,
	id: String,
	path: String,
	crate_: java2rust::rust_jar::RustJar,
	package_comment: String,
	imports: Vec<java2rust::rust_import::RustImport>,
	subpackages: Vec<java2rust::rust_package::RustPackage>,
	items: Vec<java2rust::rust_item::RustItem>,
}

impl java2rust::rust_item::RustItem for RustPackage {
	fn analyze(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		super.analyze(transpiler)?;
		for item in self.items {
			item.analyze(transpiler)?;
		}
		for imp in self.imports {
			imp.analyze(transpiler);
		}
		for mod_ in self.subpackages {
			mod_.analyze(transpiler)?;
		}
	}
	fn id(&self) -> String { self.path }
	fn path(&self) -> String { self.path }
	/// /// Path used in supertrait / `impl … for …` positions: `pub` items
	/// /// print their crate path, other items print bare.
	fn impl_path(&self) -> String { if self.visibility == RustVisibility::java2rust::rust_visibility::RustVisibility::PUB { self.path() } else { self.name } }
	fn name(&self) -> String { self.name }
	/// /// The field info for an instance field declarator, created (and stored
	/// /// on the node) when the declarator is first visited.
	fn field(&self, java: &com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> java2rust::field_info::FieldInfo {
		let mut field: FieldInfo = RustData::field(java)?;
		if field == null {
			field = FieldInfo::new(java);
			RustData::field(java, field);
			self.fields.add(field);
		}
		return field;
	}
	/// /// The info for a static field declarator, created (and stored on the
	/// /// node) when the declarator is first visited.
	fn static_field(&self, field: &com::github::javaparser::ast::body::field_declaration::FieldDeclaration, declarator: &com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> java2rust::static_info::StaticInfo {
		let mut info: StaticInfo = RustData::static_field(declarator)?;
		if info == null {
			info = StaticInfo::new(field, declarator);
			RustData::static_field(declarator, info);
			self.statics.add(info);
		}
		return info;
	}
	fn method(&self, java: &com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> java2rust::method_info::MethodInfo {
		let mut method: MethodInfo = RustData::method(java)?;
		if method == null {
			method = MethodInfo::new(self, java, &java.resolve());
			RustData::method(java, method);
			self.methods.add(method);
		}
		return method;
	}
	fn constructor(&self, java: &com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration) -> java2rust::constructor_info::ConstructorInfo {
		let mut method: ConstructorInfo = RustData::constructor(java)?;
		if method == null {
			method = ConstructorInfo::new(self, java, &java.resolve());
			RustData::constructor(java, method);
			self.methods.add(method);
		}
		return method;
	}
	fn initializer(&self, java: &com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> java2rust::init_info::InitInfo {
		let mut method: InitInfo = RustData::initializer(java)?;
		if method == null {
			method = InitInfo::new(self, java);
			RustData::initializer(java, method);
			self.methods.add(method);
		}
		return method;
	}
	fn to_string(&self) -> String {
		let sb: StringBuilder = StringBuilder::new();
		if self.package_comment != null {
			sb.append(self.package_comment).append("\n\n");
		}
		if !self.subpackages.isEmpty() {
			for submodule in self.subpackages {
				sb.append(&"%smod %s;\n".formatted(submodule.visibility, submodule.name));
			}
		}
		if !self.imports.isEmpty() {
			for imp in self.imports {
				sb.append(&"%s\n".formatted(&imp.to_string(self.crate_)));
			}
			sb.append("\n");
		}
		if !self.items.isEmpty() {
			let items: StringJoiner = StringJoiner::new("\n\n");
			for item in self.items {
				items.add(&item.to_string()?);
			}
			sb.append(items);
		}
		return sb.toString();
	}
}

impl java2rust::rust_package::RustPackage for RustPackage {
	fn is_empty(&self) -> bool { self.items.isEmpty() && self.subpackages.isEmpty() }
	/// /// Stores the package-level comment(s): `direct` is attached to the
	/// /// PackageDeclaration, `unit` to the CompilationUnit (a javadoc directly
	/// /// above `package` ends up there). The javadoc renders as inner doc
	/// /// comments (`///!`) first, then any direct non-javadoc comment.
	fn set_package_comment(&mut self, direct: &com::github::javaparser::ast::comments::comment::Comment, unit: &com::github::javaparser::ast::comments::comment::Comment) /* thrown(java.lang.IllegalStateException) */ {
		let mut javadoc: Comment = null;
		if direct != null && direct.is_javadoc_comment() {
			javadoc = direct;
		} else if unit != null && unit.is_javadoc_comment() {
			javadoc = unit;
		} else if direct != null {
			let nested: Comment = direct.get_comment().orElse(null);
			if nested != null && nested.is_javadoc_comment() {
				javadoc = nested;
			}
		}
		let inner: String = Java2Rust::render_inner_comment(javadoc)?;
		let comment: String = if direct != null && !direct.is_javadoc_comment() { Java2Rust::render_comment(direct)? } else { "" };
		let sb: StringBuilder = StringBuilder::new();
		if !inner.isEmpty() {
			sb.append(inner);
		}
		if !comment.isEmpty() {
			if !sb.isEmpty() {
				sb.append('\n');
			}
			sb.append(comment);
		}
		if !sb.isEmpty() {
			self.package_comment = sb.toString();
		}
	}
	/// /// Returns a stream that iterates through parent modules starting at the current module.
	fn ancestors(&self) -> /* Java */ java::util::stream::Stream /**/ { Stream::iterate(self, Objects::nonNull, |m| m::module) }
	fn module_if_not_top(&self) -> java2rust::rust_package::RustPackage {
		if module == null {
			unimplemented!();
		}
		return if module.module == null { null } else { module };
	}
	/// /// Returns a stream that iterates through parent modules starting at the current module.
	fn ancestors_without_top(&self) -> /* Java */ java::util::stream::Stream /**/ { Stream::iterate(self, Objects::nonNull, RustPackage::moduleIfNotTop) }
	fn use_(&self) -> String {
		if module == null {
			return "crate";
		}else {return name;
		}
	}
	fn locate(&self, path: String) -> java2rust::rust_package::RustPackage {
		if path.equals(self.id) {
			return self;
		}
		for sub in self.subpackages {
			let pkg: RustPackage = sub.locate(path);
			if pkg != null {
				return pkg;
			}
		}
		unimplemented!();
	}
	fn delete(&self) { module.subpackages.remove(self) }
	fn parent(&self) -> java2rust::rust_package::RustPackage { module }
	fn submodules(&self) -> Vec<java2rust::rust_package::RustPackage> { self.subpackages }
	fn items(&self) -> Vec<java2rust::rust_item::RustItem> { self.items }
	fn qualified_name(&self) -> String { StringUtils::join(&self.ancestors().skip(1).map(RustPackage::use).toList().reversed(), ".") }
	/// /// Creates and returns a directory new submodule.
	fn submodule(&self, name: String, visibility: &/* Java */ java2rust::RustVisibility /**/) -> java2rust::rust_package::RustPackage {
		let existing: Optional<RustPackage> = self.subpackages.stream().filter(|m| Objects::equals(m.name, name)).findFirst();
		if existing.isPresent() {
			return existing.get();
		}
		let mod_: RustPackage = RustPackage::new(&Java2Rust::camel_case_to_snake_case(name), self, visibility, self.crate_);
		self.subpackages.add(mod_);
		return mod_;
	}
	/// /// Creates and returns a local module.
	fn mod_(&self, name: String, visibility: &/* Java */ java2rust::RustVisibility /**/) -> java2rust::rust_package::RustPackage {
		let mod_: RustPackage = RustPackage::new(&Java2Rust::camel_case_to_snake_case(name), self, visibility, self.crate_);
		self.items.add(mod_);
		return mod_;
	}
	/// /// Declares and returns a new class.
	fn clazz(&self, name: String, java: &com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, decl: &com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> java2rust::rust_item::RustItem {
		//TODO: Ensure struct name is PascalCase
		let item: RustItem = RustItem::new(name, self, visibility, java, null, decl);
		self.items.add(item);
		return item;
	}
	//	public <T extends RustItem> item(T item) {
	//		items.add(item);
	//		return item;
	//	}
	/// /// Declares and returns a new record.
	fn record(&self, name: String, java: &com::github::javaparser::ast::body::record_declaration::RecordDeclaration, decl: &com::github::javaparser::resolution::declarations::resolved_record_declaration::ResolvedRecordDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> java2rust::rust_item::RustItem {
		//TODO: Ensure struct name is PascalCase
		let item: RustItem = RustItem::new(name, self, visibility, java, null, decl);
		self.items.add(item);
		return item;
	}
	/// /// Declares and returns a new trait.
	fn trait_(&self, name: String, java: &com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, decl: &com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> java2rust::rust_item::RustItem {
		//TODO: Ensure trait name is PascalCase
		let item: RustItem = RustItem::new(name, self, visibility, java, null, decl);
		self.items.add(item);
		return item;
	}
	/// /// Declares and returns a new enum.
	fn enumeration(&self, java: &com::github::javaparser::ast::body::enum_declaration::EnumDeclaration, semicolon: bool) -> java2rust::rust_item::RustItem {
		//TODO: Ensure trait name is PascalCase
		let item: RustItem = RustItem::new(&java.get_name_as_string(), self, &RustVisibility::pub_(&java.is_public()), java, null, &java.resolve());
		item.info.semicolon = semicolon;
		self.items.add(item);
		return item;
	}
	fn use_(&self) -> String {
		if module == null {
			return "crate";
		}else {return name;
		}
	}
	fn generate(&self, parent: &/* Java */ java::nio::file::Path /**/) {
		let mut dir: Path;
		let mut file: Path;
		if module == null {
			dir = parent;
			file = parent.resolve("lib.rs");
		} else if self.subpackages.isEmpty() {
			dir = parent;
			file = parent.resolve(format!("{name}.rs"));
		} else {
			dir = parent.resolve(name);
			file = dir.resolve("mod.rs");
		}
		let r0 = 'try0: {
			Files::createDirectories(dir);
			Files::writeString(file, &self.to_string());
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ IOException) => {
				System::err.println(&e.getLocalizedMessage());
			},
			Err(_) => (),
			Ok(_) => (),
		}
		for mod_ in self.subpackages {
			mod_.generate(dir);
		}
	}
}

impl RustPackage {
	fn new(name: String, module: &java2rust::rust_package::RustPackage, visibility: &/* Java */ java2rust::RustVisibility /**/, crate_: &java2rust::rust_jar::RustJar) -> java2rust::rust_package::RustPackage {
		super(name, module, visibility, null, null, null);
		self.crate = crate_;
		let tmp: Vec<String> = self.ancestors_without_top().map(RustPackage::use).toList().reversed();
		self.id = StringUtils::join(tmp, ".");
		self.path = StringUtils::join(tmp, "::");
	}
}