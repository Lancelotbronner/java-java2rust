use java::util::StringJoiner;

/// /// D-T12-2: an anonymous class expression flattened to a top-level
/// /// `struct Anon;` plus an inherent `impl` block. The base type's hierarchy
/// /// and interfaces are not modeled (no traits or impl-for blocks).
pub trait RustAnonClass: java2rust::rust_class::RustClass {}

pub struct RustAnonClass {
	java: com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration,
	resolved: com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration,
	fields: Vec<java2rust::rust_field::RustField>,
	impls: java2rust::rust_impls::RustImpls,
	typarams: java2rust::rust_ty_params::RustTyParams,
	own_trait: java2rust::rust_interface::RustInterface,
	trait_impls: Vec<String>,
	supers: Vec<java2rust::rust_class::RustClass>,
}

impl java2rust::rust_item::RustItem for RustAnonClass {
	fn analyze(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
		for field in statics {
			field.analyze(transpiler, self);
		}
		for method in methods {
			method.analyze(transpiler, self);
		}
	}
	fn id(&self) -> String { format!("anon::{name}") }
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

impl java2rust::rust_class::RustClass for RustAnonClass {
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
		let sb: StringBuilder = StringBuilder::new("struct ").append(name).append(";\n");
		if methods.isEmpty() {
			return sb.toString();
		}
		let impl_: StringJoiner = StringJoiner::new("\n\n", &"\nimpl %s {\n".formatted(name), "\n}");
		for method in methods {
			impl_.add(format!("\t{a0 = java2rust::rust_item::RustItem::reindent(&method.toString())}"));
		}
		sb.append(impl_);
		return sb.toString();
	}
}

impl java2rust::rust_anon_class::RustAnonClass for RustAnonClass {

}

impl RustAnonClass {
	pub fn new(name: String, module: &java2rust::rust_package::RustPackage) -> java2rust::rust_anon_class::RustAnonClass {
		super(name, module, null, null, RustVisibility::java2rust::rust_visibility::RustVisibility::INFERRED);
	}
}