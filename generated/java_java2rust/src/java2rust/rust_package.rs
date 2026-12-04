use javaparser_core::com::github::javaparser::ast::import_declaration::ImportDeclaration;
use javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration;
use javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration;
use javaparser_core::com::github::javaparser::ast::body::record_declaration::RecordDeclaration;
use javaparser_core::com::github::javaparser::ast::comments::comment::Comment;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_annotation_declaration::ResolvedAnnotationDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_record_declaration::ResolvedRecordDeclaration;
use commons_lang3::org::apache::commons::lang3::string_utils::StringUtils;
// use org::jspecify::annotations::NonNull;  // no such package in this run
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::nio::file::Path;
use java::util;
use java::util::stream::Stream;

pub trait RustPackage: crate::java2rust::rust_item::RustItem {
	/// /// Returns a stream that iterates through parent modules starting at the current module.
	fn ancestors_without_top(&self) -> java::util::stream::Stream;
	fn r#use(&self) -> java::lang::String;
	/// /// Returns a stream that iterates through parent modules starting at the current module.
	fn ancestors(&self) -> java::util::stream::Stream;
	fn module_if_not_top(&self) -> crate::java2rust::rust_package::RustPackage;
	fn is_empty(&self) -> bool;
	/// /// Stores the package-level comment(s): `direct` is attached to the
	/// /// PackageDeclaration, `unit` to the CompilationUnit (a javadoc directly
	/// /// above `package` ends up there). The javadoc renders as inner doc
	/// /// comments (`///!`) first, then any direct non-javadoc comment.
	fn set_package_comment(&mut self, direct: &javaparser_core::com::github::javaparser::ast::comments::comment::Comment, unit: &javaparser_core::com::github::javaparser::ast::comments::comment::Comment) /* thrown(java.lang.IllegalStateException) */;
	fn locate(&self, path: &java::lang::String) -> crate::java2rust::rust_package::RustPackage;
	fn delete(&self);
	fn parent(&self) -> crate::java2rust::rust_package::RustPackage;
	fn submodules(&self) -> java::util::List;
	fn items(&self) -> java::util::List;
	fn qualified_name(&self) -> java::lang::String;
	/// /// Creates and returns a directory new submodule.
	fn submodule(&self, name: &java::lang::String, visibility: &crate::java2rust::rust_visibility::RustVisibility) -> crate::java2rust::rust_package::RustPackage;
	/// /// Creates and returns a local module.
	fn r#mod(&self, name: &java::lang::String, visibility: &crate::java2rust::rust_visibility::RustVisibility) -> crate::java2rust::rust_package::RustPackage;
	/// /// Declares and returns a new class.
	fn clazz(&self, name: &java::lang::String, java: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration, visibility: &crate::java2rust::rust_visibility::RustVisibility) -> crate::java2rust::rust_item::RustItem;
	//	public <T extends RustItem> item(T item) {
	//		items.add(item);
	//		return item;
	//	}
	/// /// Declares and returns a new record.
	fn record(&self, name: &java::lang::String, java: &javaparser_core::com::github::javaparser::ast::body::record_declaration::RecordDeclaration, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_record_declaration::ResolvedRecordDeclaration, visibility: &crate::java2rust::rust_visibility::RustVisibility) -> crate::java2rust::rust_item::RustItem;
	/// /// Declares and returns a new trait.
	fn r#trait(&self, name: &java::lang::String, java: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration, visibility: &crate::java2rust::rust_visibility::RustVisibility) -> crate::java2rust::rust_item::RustItem;
	/// /// Declares and returns a new trait for an annotation type declaration (`@interface X`): an
	/// /// annotation is a type, and its members read as a trait's required methods.
	fn annotation(&self, name: &java::lang::String, java: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_annotation_declaration::ResolvedAnnotationDeclaration, visibility: &crate::java2rust::rust_visibility::RustVisibility) -> crate::java2rust::rust_item::RustItem;
	/// /// Declares and returns a new enum.
	fn enumeration(&self, java: &javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration, semicolon: bool) -> crate::java2rust::rust_item::RustItem;
	/// /// Declares and returns a new use.
	fn r#use(&self, java: &javaparser_core::com::github::javaparser::ast::import_declaration::ImportDeclaration) -> crate::java2rust::rust_import::RustImport;
	fn uses_default_field_values(&self) -> bool;
	fn generate(&self, bundle: &crate::java2rust::bundle::Bundle, parent: &java::nio::file::Path) /* thrown(java.lang.IllegalArgumentException | java.lang.IllegalStateException) */;
}

pub struct RustPackage {
	base: crate::java2rust::rust_item::RustItem,
	id: java::lang::String,
	path: crate::java2rust::rust_path::RustPath,
	absolute: crate::java2rust::rust_path::RustPath,
	r#crate: crate::java2rust::rust_jar::RustJar,
	imports: java::util::List = ArrayList::new(),
	subpackages: java::util::List = ArrayList::new(),
	items: java::util::List = ArrayList::new(),
	package_comment: java::lang::String,
}

impl crate::java2rust::rust_item::RustItem for RustPackage {
	fn analyze_members(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		self.base.analyze_members(transpiler);
		for item in self.items {
			item.analyze_members(transpiler);
		}
		// Imports only locate their module, so they belong to phase 1.
		for imp in self.imports {
			imp.analyze(transpiler);
		}
		for r#mod in self.subpackages {
			r#mod.analyze_members(transpiler);
		}
	}
	fn analyze_types(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		self.base.analyze_types(transpiler);
		for item in self.items {
			item.analyze_types(transpiler);
		}
		for r#mod in self.subpackages {
			r#mod.analyze_types(transpiler);
		}
	}
	fn id(&self) -> java::lang::String { self.path.to_string() }
	/// /// D-PATH: this item’s path as it must be written from another crate: rooted at
	/// /// the crate’s name instead of the `crate` root (see
	/// /// {@link NameRegistry.nameOf}, which picks between {@link #path()} and this).
	fn absolute_path(&self) -> java::lang::String { self.base.module.absolute.child(self.base.name).to_string() }
	/// /// Path used in supertrait / `impl … for …` positions: `pub` items
	/// /// print their crate path, other items print bare.
	fn impl_path(&self) -> java::lang::String { if self.base.visibility == crate::java2rust::rust_visibility::PUB { self.path() } else { self.base.name } }
	fn path(&self) -> java::lang::String { self.path.to_string() }
	fn name(&self) -> java::lang::String { self.base.name }
	/// /// The field info for an instance field declarator, created (and stored
	/// /// on the node) when the declarator is first visited.
	fn field(&self, java: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> crate::java2rust::field_info::FieldInfo {
		let mut field: FieldInfo = RustData::field(java)?;
		if field == null {
			field = FieldInfo::new(java);
			java.set_data(crate::java2rust::rust_data::FIELD, field);
			self.base.fields.add(field);
		}
		return field;
	}
	/// /// The info for a static field declarator, created (and stored on the
	/// /// node) when the declarator is first visited.
	fn static_field(&self, field: &javaparser_core::com::github::javaparser::ast::body::field_declaration::FieldDeclaration, declarator: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> crate::java2rust::static_info::StaticInfo {
		let mut info: StaticInfo = RustData::static_field(declarator)?;
		if info == null {
			info = StaticInfo::new(field, declarator);
			declarator.set_data(crate::java2rust::rust_data::STATIC, info);
			self.base.statics.add(info);
		}
		return info;
	}
	fn method(&self, java: &javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> crate::java2rust::method_info::MethodInfo {
		let mut method: MethodInfo = RustData::method(java)?;
		if method == null {
			method = MethodInfo::new(self, java, &java.resolve());
			java.set_data(crate::java2rust::rust_data::METHOD, method);
			self.base.methods.add(method);
		}
		return method;
	}
	/// /// D-DET: the methods a call written here could mean: every registered method with
	/// /// this name and this arity, declared by this item or reachable through its
	/// /// supertypes. The call's name is normalized like its declaration (`MethodInfo`
	/// /// snake_cases it), so `appendDetail` matches `append_detail`.
	fn candidates(&self, n: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> java::util::List {
		/* final */ let list: List = ArrayList::new();
		/* final */ let name: String = Java2Rust::escape_keyword(&Java2Rust::camel_case_to_snake_case(&n.get_name_as_string()));
		/* final */ let arity: i32 = n.get_arguments().size();
		for sup in self.chain(transpiler)? {
			for method in sup.methods {
				if method.name.equals(name) && method.params().size() == arity {
					list.add(method);
				}
			}
		}
		return list;
	}
	/// /// This item plus the class items it composes, nearest first: the chain an inherited
	/// /// call walks, which is also what a `base` hop counts (see {@link TypeInfo.supers}).
	/// /// An item that is not class-like (an enum declaration, no `resolved` at all) leaves
	/// /// the chain at itself.
	fn chain(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> java::util::List {
		/* final */ let chain: List = ArrayList::new();
		chain.add(self);
		let r0 = 'try0: {
			if self.base.resolved != null {
				chain.addAll(&TypeInfo::supers(&match self.base.resolved.as_class() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}, transpiler));
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) if java::lang::instance_of::<RuntimeException>(_) || java::lang::instance_of::<StackOverflowError>(_) => {// Not class-like: the chain is this item.
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return chain;
	}
	fn constructor(&self, java: &javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration) -> crate::java2rust::constructor_info::ConstructorInfo {
		let mut method: ConstructorInfo = RustData::constructor(java)?;
		if method == null {
			method = ConstructorInfo::new(self, java, &java.resolve());
			java.set_data(crate::java2rust::rust_data::CONSTRUCTOR, method);
			self.base.methods.add(method);
		}
		return method;
	}
	fn initializer(&self, java: &javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> crate::java2rust::init_info::InitInfo {
		let mut method: InitInfo = RustData::initializer(java)?;
		if method == null {
			method = InitInfo::new(self, java);
			java.set_data(crate::java2rust::rust_data::INITIALIZER, method);
			self.base.methods.add(method);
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
				sb.append(&"%smod %s;\n".formatted(submodule.visibility, &Java2Rust::escape_keyword(submodule.name)));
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
	/// /// Returns a stream that iterates through parent modules starting at the current module.
	fn ancestors_without_top(&self) -> java::util::stream::Stream { Stream::iterate(self, Objects::nonNull, RustPackage::moduleIfNotTop) }
	fn r#use(&self) -> java::lang::String {
		if self.base.module == null {
			return "crate";
		}else {return self.base.name;
		}
	}
	/// /// Returns a stream that iterates through parent modules starting at the current module.
	fn ancestors(&self) -> java::util::stream::Stream { Stream::iterate(self, Objects::nonNull, |m| m::module) }
	fn module_if_not_top(&self) -> crate::java2rust::rust_package::RustPackage {
		if self.base.module == null {
			unimplemented!();
		}
		return if self.base.module.module == null { null } else { self.base.module };
	}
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
	fn delete(&self) { self.base.module.subpackages.remove(self) }
	fn parent(&self) -> crate::java2rust::rust_package::RustPackage { self.base.module }
	fn submodules(&self) -> java::util::List { self.subpackages }
	fn items(&self) -> java::util::List { self.items }
	fn qualified_name(&self) -> java::lang::String { StringUtils::join(&self.ancestors().skip(1).map(RustPackage::use).toList().reversed(), ".") }
	/// /// Creates and returns a directory new submodule.
	fn submodule(&self, name: &java::lang::String, visibility: &crate::java2rust::rust_visibility::RustVisibility) -> crate::java2rust::rust_package::RustPackage {
		let module: String = Java2Rust::module_name(name);
		let existing: Optional = self.subpackages.stream().filter(|m| Objects::equals(m.name, module)).findFirst();
		if existing.isPresent() {
			return existing.get();
		}
		let r#mod: RustPackage = RustPackage::new(module, self, visibility, self.r#crate);
		self.subpackages.add(r#mod);
		return r#mod;
	}
	/// /// Creates and returns a local module.
	fn r#mod(&self, name: &java::lang::String, visibility: &crate::java2rust::rust_visibility::RustVisibility) -> crate::java2rust::rust_package::RustPackage {
		let r#mod: RustPackage = RustPackage::new(&Java2Rust::module_name(name), self, visibility, self.r#crate);
		self.items.add(r#mod);
		return r#mod;
	}
	/// /// Declares and returns a new class.
	fn clazz(&self, name: &java::lang::String, java: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration, visibility: &crate::java2rust::rust_visibility::RustVisibility) -> crate::java2rust::rust_item::RustItem {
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
	fn record(&self, name: &java::lang::String, java: &javaparser_core::com::github::javaparser::ast::body::record_declaration::RecordDeclaration, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_record_declaration::ResolvedRecordDeclaration, visibility: &crate::java2rust::rust_visibility::RustVisibility) -> crate::java2rust::rust_item::RustItem {
		//TODO: Ensure struct name is PascalCase
		let item: RustItem = RustItem::new(name, self, visibility, java, null, decl);
		self.items.add(item);
		return item;
	}
	/// /// Declares and returns a new trait.
	fn r#trait(&self, name: &java::lang::String, java: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration, visibility: &crate::java2rust::rust_visibility::RustVisibility) -> crate::java2rust::rust_item::RustItem {
		//TODO: Ensure trait name is PascalCase
		let item: RustItem = RustItem::new(name, self, visibility, java, null, decl);
		self.items.add(item);
		return item;
	}
	/// /// Declares and returns a new trait for an annotation type declaration (`@interface X`): an
	/// /// annotation is a type, and its members read as a trait's required methods.
	fn annotation(&self, name: &java::lang::String, java: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_annotation_declaration::ResolvedAnnotationDeclaration, visibility: &crate::java2rust::rust_visibility::RustVisibility) -> crate::java2rust::rust_item::RustItem {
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
		if self.base.module == null {
			return "crate";
		}else {return self.base.name;
		}
	}
	fn uses_default_field_values(&self) -> bool {
		if self.base.fields.stream().anyMatch(FieldInfo::hasDefault) {
			return true;
		}
		for item in self.items {
			if item.fields.stream().anyMatch(FieldInfo::hasDefault) {
				return true;
			}
			if java::lang::instance_of::<RustPackage>(item) && pkg.uses_default_field_values() {
				return true;
			}
		}
		return self.subpackages.stream().anyMatch(RustPackage::usesDefaultFieldValues);
	}
	fn generate(&self, bundle: &crate::java2rust::bundle::Bundle, parent: &java::nio::file::Path) /* thrown(java.lang.IllegalArgumentException | java.lang.IllegalStateException) */ {
		let mut dir: Path;
		let mut file: Path;
		if self.base.module == null {
			dir = parent;
			file = parent.resolve("lib.rs");
		} else if self.subpackages.isEmpty() {
			dir = parent;
			file = parent.resolve(self.base.name + ".rs");
		} else {
			dir = parent.resolve(self.base.name);
			file = dir.resolve("mod.rs");
		}
		let mut source: String = self.to_string()?;
		if self.base.module == null && self.uses_default_field_values() {
			source = "#![feature(default_field_values)]\n\n" + source;
		}
		bundle.add(file, source)?;
		for r#mod in self.subpackages {
			r#mod.generate(bundle, dir)?;
		}
	}
}

impl RustPackage {
	fn new(name: &java::lang::String, module: &crate::java2rust::rust_package::RustPackage, visibility: &crate::java2rust::rust_visibility::RustVisibility, r#crate: &crate::java2rust::rust_jar::RustJar) -> crate::java2rust::rust_package::RustPackage {
		let mut self_ = RustPackage {
			base: RustItem::new(name, module, visibility, null, null, null),
			id: null,
			path: null,
			absolute: null,
			r#crate: null,
			package_comment: null,
			..
		};

		self_.crate = r#crate;
		let trunk: List = self_.ancestors_without_top().map(RustPackage::use).toList().reversed();
		self_.id = StringUtils::join(trunk, ".");
		// D-PATH: a printed module path is crate-rooted: `ancestors()` keeps the crate
		// package, whose {@link RustPackage#use} is `crate` (see {@link NameRegistry.nameOf}).
		// A module name may collide with a Rust keyword (`type` is a legal Java
		// identifier): the printed segments are escaped as `r#type` — `id` and the file on
		// disk keep the bare name, since `mod r#type;` reads `type.rs`. The `crate` root
		// is a path qualifier, not an identifier, so it never escapes.
		let rooted: List = self_.ancestors().map(RustPackage::use).toList().reversed();
		self_.path = RustPath::rooted(rooted);
		let printed: List = rooted.stream().map(|s| if s.equals("crate") { s } else { Java2Rust::escape_keyword(s) }).to_list();
		let foreign: List = printed.subList(1, &printed.size());
		let root: String = Java2Rust::escape_keyword(r#crate.name);
		self_.absolute = RustPath::rooted(if foreign.isEmpty() { List::of(root) } else { crate::java2rust::rust_package::RustPackage::prepend(root, foreign) });
		self_
	}

	fn prepend(head: &java::lang::String, tail: &java::util::List) -> java::util::List {
		let values: List = ArrayList::new(tail.size() + 1);
		values.add(head);
		values.addAll(tail);
		return values;
	}
}