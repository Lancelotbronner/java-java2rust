use javaparser_core::com::github::javaparser::ast::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::body::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::expr::Expression;
use javaparser_core::com::github::javaparser::ast::type::Type;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedClassDeclaration;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::util::ArrayList;
use java::util::Collections;
use java::util::List;
use java::util::Optional;
use java::util::StringJoiner;

pub trait RustClass: java2rust::rust_item::RustItem {
	/// /// The superclass chain, nearest first (`java.lang.Object` excluded).
	fn supers(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) -> Vec<java2rust::rust_class::RustClass>;
	/// /// True if some other class in the same package extends this one (transitively).
	fn extended_by(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) -> bool;
	/// /// D-T9-1: emit `trait <Name>` when the class declares instance methods and
	/// /// participates in a hierarchy (extends, or is extended); plus one
	/// /// `impl <T> for <This>` block per trait in the chain + the own trait.
	fn analyze_trait(&mut self, transpiler: &java2rust::java_transpiler::JavaTranspiler);
	/// /// One `impl <T> for <S>` block; each trait method is resolved to the
	/// /// nearest override in this class's chain.
	fn impl_for(&self, trait_owner: &java2rust::rust_class::RustClass, trait_methods: Vec<java2rust::rust_method::RustMethod>) -> String;
	/// /// The nearest non-static declared version of a method in this class's chain.
	fn nearest(&self, m: &java2rust::rust_method::RustMethod) -> java2rust::rust_method::RustMethod;
	fn comment_prefix(&self) -> String;
	fn to_string(&self) -> String;
}

pub struct RustClass {
	java: com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration,
	resolved: com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration,
	fields: Vec<java2rust::rust_field::RustField>,
	impls: java2rust::rust_impls::RustImpls,
	typarams: java2rust::rust_ty_params::RustTyParams,
	own_trait: java2rust::rust_interface::RustInterface,
	trait_impls: Vec<String>,
	supers: Vec<java2rust::rust_class::RustClass>,
}

impl java2rust::rust_item::RustItem for RustClass {
	fn analyze(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
		super.analyze(transpiler);
		for field in self.fields {
			field.analyze(transpiler, self);
		}
		self.typarams.analyze(self.resolved, transpiler);
		self.analyze_trait(transpiler);
		self.impls.analyze(self.resolved, transpiler);
	}
	fn id(&self) -> String { self.resolved.get_id() }
	fn path(&self) -> String { "%s::%s".formatted(module.path, name) }
	/// /// Path used in supertrait / `impl … for …` positions: `pub` items
	/// /// print their crate path, other items print bare.
	fn impl_path(&self)nullnull
	fn name(&self)nullnull
	/// /// Creates and returns a new field.
	fn field(&self, name: String, type_: &com::github::javaparser::ast::type::type::Type, initializer: &com::github::javaparser::ast::expr::expression::Expression) -> java2rust::rust_field::RustField {
		let field: RustField = RustField::new(name, type_, initializer);
		self.fields.add(field);
		return field;
	}
	fn static_field(&self, field: null, declarator: null)nullnull
	fn method(&self, java: null)nullnull
	fn constructor(&self, java: null)nullnull
	fn initializer(&self, java: null)nullnull
}

impl java2rust::rust_class::RustClass for RustClass {
	/// /// The superclass chain, nearest first (`java.lang.Object` excluded).
	fn supers(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) -> Vec<java2rust::rust_class::RustClass> { java2rust::rust_class::RustClass::supers(self.resolved, transpiler) }
	/// /// True if some other class in the same package extends this one (transitively).
	fn extended_by(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) -> bool {
		for other in module.items() {
			if !(other instanceof RustClass) || c == self || c.java == null {
				continue;
			}
			// does not count as a subclass.
			if java2rust::rust_class::RustClass::nested(c.java) {
				continue;
			}
			let mut sup: Optional<ResolvedClassDeclaration> = java2rust::rust_class::RustClass::superclass(c.resolved);
			while sup.isPresent() {
				if sup.get().get_id().equals(&self.id()) {
					return true;
				}
				sup = java2rust::rust_class::RustClass::superclass(&sup.get());
			}
		}
		return false;
	}
	/// /// D-T9-1: emit `trait <Name>` when the class declares instance methods and
	/// /// participates in a hierarchy (extends, or is extended); plus one
	/// /// `impl <T> for <This>` block per trait in the chain + the own trait.
	fn analyze_trait(&mut self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
		// enclosing-class hierarchy is dropped (no own trait, no impl-for).
		if java2rust::rust_class::RustClass::nested(self.java) {
			return;
		}
		self.supers = self.supers(transpiler);
		let own: Vec<RustMethod> = java2rust::rust_class::RustClass::own_trait_methods(self, self.supers);
		if java2rust::rust_class::RustClass::instance_methods(self).isEmpty() || (self.supers.isEmpty() && !self.extended_by(transpiler)) {
			return;
		}
		let t: RustInterface = RustInterface::new(name, module, self.java, null, visibility, false);
		t.methods.addAll(own);
		self.own_trait = t;
		// Supertraits: the direct superclass only, and only if it has instance methods.
		if !self.supers.isEmpty() && !java2rust::rust_class::RustClass::instance_methods(&self.supers.get(0)).isEmpty() {
			t.supertraits.add(&self.supers.get(0).impl_path());
		}
		// impl-for blocks: ancestors (farthest first), then the own trait.
		let chain: Vec<RustClass> = ArrayList::new(self.supers);
		Collections::reverse(chain);
		for a in chain {
			let methods: Vec<RustMethod> = java2rust::rust_class::RustClass::own_trait_methods(a, &java2rust::rust_class::RustClass::supers(a.resolved, transpiler));
			if !methods.isEmpty() {
				self.trait_impls.add(&self.impl_for(a, methods));
			}
		}
		self.trait_impls.add(&self.impl_for(self, own));
	}
	/// /// One `impl <T> for <S>` block; each trait method is resolved to the
	/// /// nearest override in this class's chain.
	fn impl_for(&self, trait_owner: &java2rust::rust_class::RustClass, trait_methods: Vec<java2rust::rust_method::RustMethod>) -> String {
		let body: StringJoiner = StringJoiner::new("\n", &"impl %s for %s {\n".formatted(&trait_owner.impl_path(), name), "\n}");
		for m in trait_methods {
			body.add(format!("\t{a0 = java2rust::rust_item::RustItem::reindent(&self.nearest(m).to_impl_method()?)}"));
		}
		return body.toString();
	}
	/// /// The nearest non-static declared version of a method in this class's chain.
	fn nearest(&self, m: &java2rust::rust_method::RustMethod) -> java2rust::rust_method::RustMethod {
		let java_name: String = m.java.get_name_as_string();
		let self_: RustMethod = java2rust::rust_class::RustClass::find(self, java_name);
		if self_ != null {
			return self_;
		}
		for s in self.supers {
			let p: RustMethod = java2rust::rust_class::RustClass::find(s, java_name);
			if p != null {
				return p;
			}
		}
		return m;
	}
	fn comment_prefix(&self) -> String {
		let comment: String = Java2Rust::render_comment(&self.java.get_comment().orElse(null))?;
		return if comment.isEmpty() { "" } else { format!("{comment}\n") };
	}
	fn to_string(&self) -> String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append(&self.comment_prefix()?);
		if self.own_trait != null {
			sb.append(self.own_trait).append("\n\n");
		}
		sb.append(visibility);
		sb.append("struct ");
		sb.append(name);
		sb.append(self.typarams);
		if self.fields.isEmpty() {
			sb.append(';');
		}else {
			sb.append(" {\n");
			for field in self.fields {
				sb.append('\t');
				sb.append(field);
				sb.append(",\n");
			}
			sb.append('}');
		}
		// Chain impl-for blocks: after the struct, before the inherent impl.
		for block in self.trait_impls {
			sb.append("\n\n").append(block);
		}
		let impl_: StringJoiner = StringJoiner::new("\n\n", &"\n\nimpl%s %s {\n".formatted(self.typarams, name), "\n}");
		impl_.setEmptyValue("");
		for field in statics {
			impl_.add(format!("\t{a0 = java2rust::rust_item::RustItem::reindent(&field.to_string())}"));
		}
		for method in methods {
			// Own-trait instance methods live in the impl-for blocks.
			if self.own_trait == null || !(method instanceof RustMethod && !m.java.is_static()) {
				impl_.add(format!("\t{a0 = java2rust::rust_item::RustItem::reindent(&method.toString())}"));
			}
		}
		sb.append(impl_);
		if !self.impls.is_empty() {
			sb.append("\n\n");
			sb.append(self.impls);
		}
		return sb.toString();
	}
}

impl RustClass {
	fn new(name: String, module: &java2rust::rust_package::RustPackage, java: &com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, resolved: &com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration, visibility: &/* Java */ java2rust::RustVisibility /**/) -> java2rust::rust_class::RustClass {
		super(name, module, visibility);
		self.java = java;
		self.resolved = resolved;
		self.impls = RustImpls::new(self, self.typarams);
	// D7: superclass fields are flattened into this struct (DeclVisitor),
	// there is no `base` field.
	}

	/// /// Instance (non-static) declared methods.
	fn instance_methods(c: &java2rust::rust_class::RustClass) -> Vec<java2rust::rust_method::RustMethod> {
		let list: Vec<RustMethod> = ArrayList::new();
		for m in c.methods {
			if m instanceof RustMethod && !rm.java.is_static() {
				list.add(rm);
			}
		}
		return list;
	}

	fn supers(decl: &com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration, transpiler: &java2rust::java_transpiler::JavaTranspiler) -> Vec<java2rust::rust_class::RustClass> {
		let list: Vec<RustClass> = ArrayList::new();
		let mut sup: Optional<ResolvedClassDeclaration> = java2rust::rust_class::RustClass::superclass(decl);
		while sup.isPresent() && !sup.get().get_qualified_name().equals("java.lang.Object") {
			let item: RustItem = transpiler.item(&sup.get().get_id());
			if item instanceof RustClass {
				list.add(c);
			}else {break;
			}
			sup = java2rust::rust_class::RustClass::superclass(&sup.get());
		}
		return list;
	}

	/// /// The direct superclass declaration (`java.lang.Object` may still match).
	fn superclass(c: &com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration) -> /* Java */ java::util::Optional /**/ {
		return c.get_super_class().flatMap(|t| t.get_type_declaration().map(|d| d as ResolvedClassDeclaration)).filter(|d| d instanceof ResolvedClassDeclaration);
	}

	/// /// D-T12-1: true for member (in a class/enum/record body) or local
	/// /// (in a method body) class declarations — i.e. not a top-level decl.
	fn nested(d: &com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration) -> bool {
		return !(d.get_parent_node().orElse(null) instanceof CompilationUnit);
	}

	/// /// The methods that form a class's own trait: its declared instance
	/// /// methods that do not override a superclass method.
	fn own_trait_methods(c: &java2rust::rust_class::RustClass, chain: Vec<java2rust::rust_class::RustClass>) -> Vec<java2rust::rust_method::RustMethod> {
		let list: Vec<RustMethod> = ArrayList::new();
		for m in java2rust::rust_class::RustClass::instance_methods(c) {
			let override_: bool = chain.stream().anyMatch(|s| java2rust::rust_class::RustClass::instance_methods(s).stream().anyMatch(|p| p.java.get_name_as_string().equals(&m.java.get_name_as_string())));
			if !override_ {
				list.add(m);
			}
		}
		return list;
	}

	fn find(c: &java2rust::rust_class::RustClass, java_name: String) -> java2rust::rust_method::RustMethod {
		for m in java2rust::rust_class::RustClass::instance_methods(c) {
			if m.java.get_name_as_string().equals(java_name) {
				return m;
			}
		}
		unimplemented!();
	}
}