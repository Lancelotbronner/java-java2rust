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

pub trait RustPackage: crate::java2rust::rust_item::RustItem {
	fn is_empty(&self) -> bool;
	/// /// Stores the package-level comment(s): `direct` is attached to the
	/// /// PackageDeclaration, `unit` to the CompilationUnit (a javadoc directly
	/// /// above `package` ends up there). The javadoc renders as inner doc
	/// /// comments (`///!`) first, then any direct non-javadoc comment.
	fn set_package_comment(&mut self, direct: &javaparser_core::com::github::javaparser::ast::comments::comment::Comment, unit: &javaparser_core::com::github::javaparser::ast::comments::comment::Comment) /* thrown(java.lang.IllegalStateException) */;
	/// /// Returns a stream that iterates through parent modules starting at the current module.
	fn ancestors(&self) -> java::util::stream::Stream;
	fn module_if_not_top(&self) -> crate::java2rust::rust_package::RustPackage;
	/// /// Returns a stream that iterates through parent modules starting at the current module.
	fn ancestors_without_top(&self) -> java::util::stream::Stream;
	fn r#use(&self) -> java::lang::String;
	fn locate(&self, path: &java::lang::String) -> crate::java2rust::rust_package::RustPackage;
	fn delete(&self);
	fn parent(&self) -> crate::java2rust::rust_package::RustPackage;
	fn submodules(&self) -> java::util::List;
	fn items(&self) -> java::util::List;
	fn qualified_name(&self) -> java::lang::String;
	/// /// Creates and returns a directory new submodule.
	fn submodule(&self, name: &java::lang::String, visibility: &/* Java */ java2rust::RustVisibility /**/) -> crate::java2rust::rust_package::RustPackage;
	/// /// Creates and returns a local module.
	fn r#mod(&self, name: &java::lang::String, visibility: &/* Java */ java2rust::RustVisibility /**/) -> crate::java2rust::rust_package::RustPackage;
	/// /// Declares and returns a new class.
	fn clazz(&self, name: &java::lang::String, java: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> crate::java2rust::rust_item::RustItem;
	//	public <T extends RustItem> item(T item) {
	//		items.add(item);
	//		return item;
	//	}
	/// /// Declares and returns a new record.
	fn record(&self, name: &java::lang::String, java: &javaparser_core::com::github::javaparser::ast::body::record_declaration::RecordDeclaration, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_record_declaration::ResolvedRecordDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> crate::java2rust::rust_item::RustItem;
	/// /// Declares and returns a new trait.
	fn r#trait(&self, name: &java::lang::String, java: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> crate::java2rust::rust_item::RustItem;
	/// /// Declares and returns a new enum.
	fn enumeration(&self, java: &javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration, semicolon: bool) -> crate::java2rust::rust_item::RustItem;
	/// /// Declares and returns a new use.
	fn r#use(&self, java: &javaparser_core::com::github::javaparser::ast::import_declaration::ImportDeclaration) -> crate::java2rust::rust_import::RustImport;
	fn generate(&self, parent: &java::nio::file::Path);
}

pub struct RustPackage {
	name: java::lang::String,
	module: crate::java2rust::rust_package::RustPackage,
	visibility: /* Java */ java2rust::RustVisibility /**/,
	java: javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration,
	anon: javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr,
	resolved: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration,
	info: crate::java2rust::type_info::TypeInfo,
	methods: java::util::List,
	fields: java::util::List,
	statics: java::util::List,
	id: java::lang::String,
	path: java::lang::String,
	absolute: java::lang::String,
	r#crate: crate::java2rust::rust_jar::RustJar,
	package_comment: java::lang::String,
	imports: java::util::List,
	subpackages: java::util::List,
	items: java::util::List,
}

impl crate::java2rust::rust_item::RustItem for RustPackage {
	fn analyze(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		super.analyze(transpiler)?;
		for item in self.items {
			item.analyze(transpiler)?;
		}
		for imp in self.imports {
			imp.analyze(transpiler);
		}
		for r#mod in self.subpackages {
			r#mod.analyze(transpiler)?;
		}
	}
	fn id(&self) -> java::lang::String { self.path }
	fn path(&self) -> java::lang::String { self.path }
	/// /// D-PATH: this item’s path as it must be written from another crate: rooted at
	/// /// the crate’s name instead of the `crate` root (see
	/// /// {@link NameRegistry.nameOf}, which picks between {@link #path()} and this).
	fn absolute_path(&self) -> java::lang::String { "%s::%s".formatted(self.module.absolute, self.name) }
	/// /// Path used in supertrait / `impl … for …` positions: `pub` items
	/// /// print their crate path, other items print bare.
	fn impl_path(&self) -> java::lang::String { if self.visibility == RustVisibility::crate::java2rust::rust_visibility::RustVisibility::PUB { self.path() } else { self.name } }
	fn name(&self) -> java::lang::String { self.name }
	/// /// The field info for an instance field declarator, created (and stored
	/// /// on the node) when the declarator is first visited.
	fn field(&self, java: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> crate::java2rust::field_info::FieldInfo {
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
	fn static_field(&self, field: &javaparser_core::com::github::javaparser::ast::body::field_declaration::FieldDeclaration, declarator: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> crate::java2rust::static_info::StaticInfo {
		let mut info: StaticInfo = RustData::static_field(declarator)?;
		if info == null {
			info = StaticInfo::new(field, declarator);
			declarator.set_data(RustData::STATIC, info);
			self.statics.add(info);
		}
		return info;
	}
	fn method(&self, java: &javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> crate::java2rust::method_info::MethodInfo {
		let mut method: MethodInfo = RustData::method(java)?;
		if method == null {
			method = MethodInfo::new(self, java, &java.resolve());
			java.set_data(RustData::METHOD, method);
			self.methods.add(method);
		}
		return method;
	}
	fn constructor(&self, java: &javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration) -> crate::java2rust::constructor_info::ConstructorInfo {
		let mut method: ConstructorInfo = RustData::constructor(java)?;
		if method == null {
			method = ConstructorInfo::new(self, java, &java.resolve());
			java.set_data(RustData::CONSTRUCTOR, method);
			self.methods.add(method);
		}
		return method;
	}
	fn initializer(&self, java: &javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> crate::java2rust::init_info::InitInfo {
		let mut method: InitInfo = RustData::initializer(java)?;
		if method == null {
			method = InitInfo::new(self, java);
			java.set_data(RustData::INITIALIZER, method);
			self.methods.add(method);
		}
		return method;
	}
	fn to_string(&self) -> java::lang::String {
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
				sb.append(&"%s\n".formatted(&imp.to_string(self.r#crate)));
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

impl crate::java2rust::rust_package::RustPackage for RustPackage {
	fn is_empty(&self) -> bool { self.items.isEmpty() && self.subpackages.isEmpty() }
	/// /// Stores the package-level comment(s): `direct` is attached to the
	/// /// PackageDeclaration, `unit` to the CompilationUnit (a javadoc directly
	/// /// above `package` ends up there). The javadoc renders as inner doc
	/// /// comments (`///!`) first, then any direct non-javadoc comment.
	fn set_package_comment(&mut self, direct: &javaparser_core::com::github::javaparser::ast::comments::comment::Comment, unit: &javaparser_core::com::github::javaparser::ast::comments::comment::Comment) /* thrown(java.lang.IllegalStateException) */ {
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
	fn ancestors(&self) -> java::util::stream::Stream { Stream::iterate(self, Objects::nonNull, |m| m::module) }
	fn module_if_not_top(&self) -> crate::java2rust::rust_package::RustPackage {
		if module == null {
			unimplemented!();
		}
		return if module.module == null { null } else { module };
	}
	/// /// Returns a stream that iterates through parent modules starting at the current module.
	fn ancestors_without_top(&self) -> java::util::stream::Stream { Stream::iterate(self, Objects::nonNull, RustPackage::moduleIfNotTop) }
	fn r#use(&self) -> java::lang::String {
		if module == null {
			return "crate";
		}else {return name;
		}
	}
	fn locate(&self, path: &java::lang::String) -> crate::java2rust::rust_package::RustPackage {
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
	fn parent(&self) -> crate::java2rust::rust_package::RustPackage { module }
	fn submodules(&self) -> java::util::List { self.subpackages }
	fn items(&self) -> java::util::List { self.items }
	fn qualified_name(&self) -> java::lang::String { StringUtils::join(&self.ancestors().skip(1).map(RustPackage::use).toList().reversed(), ".") }
	/// /// Creates and returns a directory new submodule.
	fn submodule(&self, name: &java::lang::String, visibility: &/* Java */ java2rust::RustVisibility /**/) -> crate::java2rust::rust_package::RustPackage {
		let module: String = Java2Rust::module_name(name);
		let existing: Optional<RustPackage> = self.subpackages.stream().filter(|m| Objects::equals(m.name, module)).findFirst();
		if existing.isPresent() {
			return existing.get();
		}
		let r#mod: RustPackage = RustPackage::new(module, self, visibility, self.r#crate);
		self.subpackages.add(r#mod);
		return r#mod;
	}
	/// /// Creates and returns a local module.
	fn r#mod(&self, name: &java::lang::String, visibility: &/* Java */ java2rust::RustVisibility /**/) -> crate::java2rust::rust_package::RustPackage {
		let r#mod: RustPackage = RustPackage::new(&Java2Rust::module_name(name), self, visibility, self.r#crate);
		self.items.add(r#mod);
		return r#mod;
	}
	/// /// Declares and returns a new class.
	fn clazz(&self, name: &java::lang::String, java: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> crate::java2rust::rust_item::RustItem {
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
	fn record(&self, name: &java::lang::String, java: &javaparser_core::com::github::javaparser::ast::body::record_declaration::RecordDeclaration, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_record_declaration::ResolvedRecordDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> crate::java2rust::rust_item::RustItem {
		//TODO: Ensure struct name is PascalCase
		let item: RustItem = RustItem::new(name, self, visibility, java, null, decl);
		self.items.add(item);
		return item;
	}
	/// /// Declares and returns a new trait.
	fn r#trait(&self, name: &java::lang::String, java: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> crate::java2rust::rust_item::RustItem {
		//TODO: Ensure trait name is PascalCase
		let item: RustItem = RustItem::new(name, self, visibility, java, null, decl);
		self.items.add(item);
		return item;
	}
	/// /// Declares and returns a new enum.
	fn enumeration(&self, java: &javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration, semicolon: bool) -> crate::java2rust::rust_item::RustItem {
		//TODO: Ensure trait name is PascalCase
		let item: RustItem = RustItem::new(&java.get_name_as_string(), self, &RustVisibility::r#pub(&java.is_public()), java, null, &java.resolve());
		item.info.semicolon = semicolon;
		self.items.add(item);
		return item;
	}
	fn r#use(&self) -> java::lang::String {
		if module == null {
			return "crate";
		}else {return name;
		}
	}
	fn generate(&self, parent: &java::nio::file::Path) {
		let mut dir: Path;
		let mut file: Path;
		if module == null {
			dir = parent;
			file = parent.resolve("lib.rs");
		} else if self.subpackages.isEmpty() {
			dir = parent;
			file = parent.resolve(name + ".rs");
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
				self.r#crate.diagnostics.error_every_time(&e.getLocalizedMessage());
			},
			Err(_) => (),
			Ok(_) => (),
		}
		for r#mod in self.subpackages {
			r#mod.generate(dir);
		}
	}
}

impl RustPackage {
	fn new(name: &java::lang::String, module: &crate::java2rust::rust_package::RustPackage, visibility: &/* Java */ java2rust::RustVisibility /**/, r#crate: &crate::java2rust::rust_jar::RustJar) -> crate::java2rust::rust_package::RustPackage {
		super(name, module, visibility, null, null, null);
		self.crate = r#crate;
		let trunk: List<String> = self.ancestors_without_top().map(RustPackage::use).toList().reversed();
		self.id = StringUtils::join(trunk, ".");
		// D-PATH: a printed module path is crate-rooted: `ancestors()` keeps the crate
		// package, whose {@link RustPackage#use} is `crate`, so a nested package no longer
		// drops the crate segment (see {@link NameRegistry.nameOf}).
		let rooted: List<String> = self.ancestors().map(RustPackage::use).toList().reversed();
		self.path = StringUtils::join(rooted, "::");
		let foreign: List<String> = rooted.subList(1, &rooted.size());
		self.absolute = if foreign.isEmpty() { r#crate.name } else { "%s::%s".formatted(r#crate.name, &StringUtils::join(foreign, "::")) };
	}
}