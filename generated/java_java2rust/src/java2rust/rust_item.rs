use javaparser_core::com::github::javaparser::ast::body;
use javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr;
use javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util::ArrayList;
use java::util::List;

/// /// One Rust crate item (class, interface, enum, record, or anonymous
/// /// class). All computed information lives either on the item's Java AST
/// /// node (via {@link RustData}) or in {@link #info}; this class is the thin
/// /// registry entry that links the two.
pub struct RustItem {
	name: java::lang::String,
	module: crate::java2rust::rust_package::RustPackage,
	visibility: crate::java2rust::rust_visibility::RustVisibility,
	java: javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration,
	anon: javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr,
	resolved: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration,
	info: crate::java2rust::type_info::TypeInfo,
	methods: java::util::List,
	fields: java::util::List,
	statics: java::util::List,
}

impl RustItem {
	pub fn new(name: &java::lang::String, module: &crate::java2rust::rust_package::RustPackage, visibility: &crate::java2rust::rust_visibility::RustVisibility, java: &javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration, anon: &javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr, resolved: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> crate::java2rust::rust_item::RustItem {
		let mut self_ = RustItem {
			name: null,
			module: null,
			visibility: null,
			java: null,
			anon: null,
			resolved: null,
			info: null,
			methods: null,
			fields: null,
			statics: null,
		};

		self_.name = name;
		self_.module = module;
		self_.visibility = visibility;
		self_.java = java;
		self_.anon = anon;
		self_.resolved = resolved;
		// mean ({@link RustData.enclosingItem}, used by {@link candidates}).
		if java != null {
			java.set_data(crate::java2rust::rust_data::RustData::ITEM, self_);
		}
		if anon != null {
			anon.set_data(crate::java2rust::rust_data::RustData::ITEM, self_);
		}
		self_
	}

	/// /// Phase 1: this item’s statics, methods and fields.
	pub fn analyze_members(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		for field in self.statics {
			field.analyze(transpiler);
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
	}

	/// /// Phase 2: the type-level analysis, which renders signature data phase 1
	/// /// produced - an `impl <super> for <sub>` block re-prints another
	/// /// item’s methods, so that item must be through phase 1 first (see
	/// /// {@link JavaTranspiler.analyze}, which orders the phases crate-wide).
	pub fn analyze_types(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		self.info.analyze(self, transpiler);
	}

	pub fn id(&self) -> java::lang::String {
		if self.resolved != null {
			return self.resolved.get_id();
		}
		if self.anon != null {
			return "anon::" + self.name;
		}
		unimplemented!();
	}

	pub fn path(&self) -> java::lang::String {
		return "%s::%s".formatted(self.module.path, self.name);
	}

	/// /// D-PATH: this item’s path as it must be written from another crate: rooted at
	/// /// the crate’s name instead of the `crate` root (see
	/// /// {@link NameRegistry.nameOf}, which picks between {@link #path()} and this).
	pub fn absolute_path(&self) -> java::lang::String {
		return "%s::%s".formatted(self.module.absolute, self.name);
	}

	/// /// Path used in supertrait / `impl … for …` positions: `pub` items
	/// /// print their crate path, other items print bare.
	pub fn impl_path(&self) -> java::lang::String {
		return if self.visibility == crate::java2rust::rust_visibility::RustVisibility::PUB { self.path() } else { self.name };
	}

	pub fn name(&self) -> java::lang::String {
		return self.name;
	}

	/// /// The field info for an instance field declarator, created (and stored
	/// /// on the node) when the declarator is first visited.
	pub fn field(&self, java: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> crate::java2rust::field_info::FieldInfo {
		let mut field: FieldInfo = RustData::field(java)?;
		if field == null {
			field = FieldInfo::new(java);
			java.set_data(crate::java2rust::rust_data::RustData::FIELD, field);
			self.fields.add(field);
		}
		return field;
	}

	/// /// The info for a static field declarator, created (and stored on the
	/// /// node) when the declarator is first visited.
	pub fn static_field(&self, field: &javaparser_core::com::github::javaparser::ast::body::field_declaration::FieldDeclaration, declarator: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> crate::java2rust::static_info::StaticInfo {
		let mut info: StaticInfo = RustData::static_field(declarator)?;
		if info == null {
			info = StaticInfo::new(field, declarator);
			declarator.set_data(crate::java2rust::rust_data::RustData::STATIC, info);
			self.statics.add(info);
		}
		return info;
	}

	pub fn method(&self, java: &javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> crate::java2rust::method_info::MethodInfo {
		let mut method: MethodInfo = RustData::method(java)?;
		if method == null {
			method = MethodInfo::new(self, java, &java.resolve());
			java.set_data(crate::java2rust::rust_data::RustData::METHOD, method);
			self.methods.add(method);
		}
		return method;
	}

	/// /// D-DET: the methods a call written here could mean: every registered method with
	/// /// this name and this arity, declared by this item or reachable through its
	/// /// supertypes. javaparser's own candidate walk runs in the JVM's identity-hash order,
	/// /// so which entry of it a launch settles on is not a fact that survives two launches;
	/// /// this list is (see {@link RustVisitor.propagates}, {@link DeclVisitor}). The call's
	/// /// own spelling goes through the naming its members were registered under - `MethodInfo`
	/// /// snake_cases its declaration - so `appendDetail` matches `append_detail`.
	pub fn candidates(&self, n: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> java::util::List {
		/* final */ let list: List = ArrayList::new();
		/* final */ let name: String = Java2Rust::escape_keyword(&Java2Rust::camel_case_to_snake_case(&n.get_name_as_string()));
		/* final */ let arity: i32 = n.get_arguments().size();
		for sup in self.chain(transpiler) {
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
			if self.resolved != null {
				chain.addAll(&TypeInfo::supers(&match self.resolved.as_class() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}, transpiler));
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) if java::lang::instance_of::<Throwable>(_) => {// Not class-like: the chain is this item.
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return chain;
	}

	pub fn constructor(&self, java: &javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration) -> crate::java2rust::constructor_info::ConstructorInfo {
		let mut method: ConstructorInfo = RustData::constructor(java)?;
		if method == null {
			method = ConstructorInfo::new(self, java, &java.resolve());
			java.set_data(crate::java2rust::rust_data::RustData::CONSTRUCTOR, method);
			self.methods.add(method);
		}
		return method;
	}

	pub fn initializer(&self, java: &javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> crate::java2rust::init_info::InitInfo {
		let mut method: InitInfo = RustData::initializer(java)?;
		if method == null {
			method = InitInfo::new(self, java);
			java.set_data(crate::java2rust::rust_data::RustData::INITIALIZER, method);
			self.methods.add(method);
		}
		return method;
	}

	/// /// Comments out every line of rendered output, keeping blank lines bare
	/// /// ({@link InitInfo} renders an initializer block only to comment it out — see
	/// /// {@link InitInfo.render}).
	pub fn commented(s: &java::lang::String) -> java::lang::String {
		/* final */ let lines: [String; _] = s.split("\n", -1);
		/* final */ let sb: StringBuilder = StringBuilder::new();
		for i in 0..lines.length {
			if i > 0 {
				sb.append('\n');
			}
			sb.append(if lines[i].isEmpty() { "//" } else { "// " + lines[i] });
		}
		return sb.toString();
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