use javaparser_core::com::github::javaparser::ast::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::NodeList;
use javaparser_core::com::github::javaparser::ast::body::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::body::EnumDeclaration;
use javaparser_core::com::github::javaparser::ast::body::RecordDeclaration;
use javaparser_core::com::github::javaparser::ast::expr::Expression;
use javaparser_core::com::github::javaparser::ast::type::Type;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedClassDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedReferenceType;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::util::ArrayList;
use java::util::Collections;
use java::util::List;
use java::util::Optional;
use java::util::StringJoiner;

/// /// Type-level analysis data for a {@link RustItem}, attached to (and read
/// /// from) the item's Java AST node. Computed once by {@link #analyze} and
/// /// rendered later by {@link RustRender}.
pub struct TypeInfo {
	typarams: java2rust::rust_ty_params::RustTyParams,
	own_trait: String,
	own_trait_methods: Vec<java2rust::method_info::MethodInfo>,
	trait_impls: Vec<String>,
	supertraits: Vec<String>,
	type_params: Vec<String>,
	impls: Vec<String>,
	impl_problems: Vec<String>,
	constants: Vec<String>,
	constant_args: Vec<Vec<com::github::javaparser::ast::expr::expression::Expression>>,
	arg_values: Vec<Vec<String>>,
	semicolon: bool,
}

impl TypeInfo {
	/// /// Registers an enum constant (unit variant) with its constructor args.
	pub fn constant(&self, name: String, args: &com::github::javaparser::ast::node_list::NodeList) {
		self.constants.add(&Java2Rust::to_pascal_case(name));
		self.constant_args.add(args);
	}

	/// /// Runs this item's type-level analysis. The item's statics, methods,
	/// /// and fields must have been analyzed already.
	pub fn analyze(&self, item: &java2rust::rust_item::RustItem, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
		if item.java instanceof ClassOrInterfaceDeclaration {
			if d.is_interface() {
				self.analyze_interface(item, d, transpiler);
			}else {self.analyze_class(item, transpiler);
			}
		} else if item.java instanceof EnumDeclaration {
			self.analyze_enum(item, transpiler);
		} else if item.java instanceof RecordDeclaration {
			self.analyze_record(item, transpiler);
		}
	}

	/// /// Instance (non-static) declared methods.
	fn instance_methods(item: &java2rust::rust_item::RustItem) -> Vec<java2rust::method_info::MethodInfo> {
		let list: Vec<MethodInfo> = ArrayList::new();
		for m in item.methods {
			if m instanceof MethodInfo && !rm.java.is_static() {
				list.add(rm);
			}
		}
		return list;
	}

	/// /// The superclass chain, nearest first (`java.lang.Object` excluded).
	fn supers(decl: &com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration, transpiler: &java2rust::java_transpiler::JavaTranspiler) -> Vec<java2rust::rust_item::RustItem> {
		let list: Vec<RustItem> = ArrayList::new();
		let mut sup: Optional<ResolvedClassDeclaration> = java2rust::type_info::TypeInfo::superclass(decl);
		while sup.isPresent() && !sup.get().get_qualified_name().equals("java.lang.Object") {
			let item: RustItem = transpiler.registry.item(&sup.get().get_id());
			if !(item != null && item.java instanceof ClassOrInterfaceDeclaration) || d.is_interface() {
				break;
			}
			list.add(item);
			sup = java2rust::type_info::TypeInfo::superclass(&sup.get());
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

	/// /// True if some other class in the same package extends this one (transitively).
	fn extended_by(&self, item: &java2rust::rust_item::RustItem, transpiler: &java2rust::java_transpiler::JavaTranspiler) -> bool {
		for other in item.module.items() {
			if other == item {
				continue;
			}
			if other.java instanceof ClassOrInterfaceDeclaration && !d.is_interface() {
				// does not count as a subclass.
				if java2rust::type_info::TypeInfo::nested(d) {
					continue;
				}
				let mut sup: Optional<ResolvedClassDeclaration> = java2rust::type_info::TypeInfo::superclass(&other.resolved.as_class()?);
				while sup.isPresent() {
					if sup.get().get_id().equals(&item.id()) {
						return true;
					}
					sup = java2rust::type_info::TypeInfo::superclass(&sup.get());
				}
			}
		}
		return false;
	}

	/// /// The methods that form a class's own trait: its declared instance
	/// /// methods that do not override a superclass method.
	fn own_trait_methods(c: &java2rust::rust_item::RustItem, chain: Vec<java2rust::rust_item::RustItem>) -> Vec<java2rust::method_info::MethodInfo> {
		let list: Vec<MethodInfo> = ArrayList::new();
		for m in java2rust::type_info::TypeInfo::instance_methods(c) {
			let override_: bool = chain.stream().anyMatch(|s| java2rust::type_info::TypeInfo::instance_methods(s).stream().anyMatch(|p| p.java.get_name_as_string().equals(&m.java.get_name_as_string())));
			if !override_ {
				list.add(m);
			}
		}
		return list;
	}

	/// /// D-T9-1: emit `trait <Name>` when the class declares instance methods and
	/// /// participates in a hierarchy (extends, or is extended); plus one
	/// /// `impl <T> for <This>` block per trait in the chain + the own trait.
	fn analyze_trait(&mut self, item: &java2rust::rust_item::RustItem, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		// enclosing-class hierarchy is dropped (no own trait, no impl-for).
		if java2rust::type_info::TypeInfo::nested(item.java as ClassOrInterfaceDeclaration) {
			return;
		}
		let supers: Vec<RustItem> = java2rust::type_info::TypeInfo::supers(&item.resolved.as_class()?, transpiler);
		let own: Vec<MethodInfo> = java2rust::type_info::TypeInfo::own_trait_methods(item, supers);
		if java2rust::type_info::TypeInfo::instance_methods(item).isEmpty() || (supers.isEmpty() && !self.extended_by(item, transpiler)?) {
			return;
		}
		// Supertraits: the direct superclass only, and only if it has instance methods.
		if !supers.isEmpty() && !java2rust::type_info::TypeInfo::instance_methods(&supers.get(0)).isEmpty() {
			self.supertraits.add(&supers.get(0).impl_path());
		}
		self.ownTraitMethods.addAll(own);
		// Class traits render bodyless with no blank lines between methods and
		// no comment; they have no fields or type parameters of their own.
		self.own_trait = RustRender::render_trait(item.name, item.visibility, self.supertraits, &List::of(), &List::of(), own, null, true);
		// impl-for blocks: ancestors (farthest first), then the own trait.
		let chain: Vec<RustItem> = ArrayList::new(supers);
		Collections::reverse(chain);
		for a in chain {
			let methods: Vec<MethodInfo> = java2rust::type_info::TypeInfo::own_trait_methods(a, &java2rust::type_info::TypeInfo::supers(&a.resolved.as_class()?, transpiler));
			if !methods.isEmpty() {
				self.trait_impls.add(&java2rust::type_info::TypeInfo::impl_for(a, item, methods, supers));
			}
		}
		self.trait_impls.add(&java2rust::type_info::TypeInfo::impl_for(item, item, own, supers));
	}

	/// /// One `impl <T> for <S>` block; each trait method is resolved to the
	/// /// nearest override in this class's chain.
	fn impl_for(trait_owner: &java2rust::rust_item::RustItem, item: &java2rust::rust_item::RustItem, trait_methods: Vec<java2rust::method_info::MethodInfo>, supers: Vec<java2rust::rust_item::RustItem>) -> String {
		let body: StringJoiner = StringJoiner::new("\n", &"impl %s for %s {\n".formatted(&trait_owner.impl_path(), item.name), "\n}");
		for m in trait_methods {
			body.add(format!("\t{a0 = RustItem::reindent(&java2rust::type_info::TypeInfo::nearest(m, item, supers).to_impl_method())}"));
		}
		return body.toString();
	}

	/// /// The nearest non-static declared version of a method in this class's chain.
	fn nearest(m: &java2rust::method_info::MethodInfo, item: &java2rust::rust_item::RustItem, supers: Vec<java2rust::rust_item::RustItem>) -> java2rust::method_info::MethodInfo {
		let java_name: String = m.java.get_name_as_string();
		let self_: MethodInfo = java2rust::type_info::TypeInfo::find(item, java_name);
		if self_ != null {
			return self_;
		}
		for s in supers {
			let p: MethodInfo = java2rust::type_info::TypeInfo::find(s, java_name);
			if p != null {
				return p;
			}
		}
		return m;
	}

	fn find(c: &java2rust::rust_item::RustItem, java_name: String) -> java2rust::method_info::MethodInfo {
		for m in java2rust::type_info::TypeInfo::instance_methods(c) {
			if m.java.get_name_as_string().equals(java_name) {
				return m;
			}
		}
		unimplemented!();
	}

	fn analyze_class(&self, item: &java2rust::rust_item::RustItem, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		self.typarams.analyze(&item.resolved.as_class()?, transpiler);
		self.analyze_trait(item, transpiler)?;
		let r0 = 'try0: {
			self.analyze_impls(item, &match item.resolved.as_class() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			}.get_all_interfaces(), transpiler);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ Throwable) => {
				System::err.printf("In RustImpl analysis: %s\n", &e.getLocalizedMessage());
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}

	fn analyze_record(&self, item: &java2rust::rust_item::RustItem, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		// Note: As records cannot implement interfaces this is expected to always be null
		self.typarams.analyze(&item.resolved.as_record()?, transpiler);
		let interfaces: Vec<ResolvedReferenceType> = item.resolved.as_record()?.get_all_interfaces();
		if interfaces != null {
			self.analyze_impls(item, interfaces, transpiler);
		}
	}

	/// /// Resolves implemented interfaces to pre-rendered `impl … for … {}`
	/// /// blocks; unresolvable ones are recorded as problems.
	fn analyze_impls(&self, item: &java2rust::rust_item::RustItem, implemented: Vec<com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType>, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		if implemented == null {
			return;
		}
		for i in implemented {
			let r0 = 'try0: {
				// Registered traits print their implPath (`pub` → crate path,
				// otherwise bare); unregistered ones fall back to describe.
				let trait_: RustItem = transpiler.registry.item(&i.get_id());
				self.impls.add(&"impl%s %s for %s%s {}".formatted(&self.typarams.to_bounds(), if trait_ != null { trait_.impl_path() } else { match transpiler.typeMapper.describe(i) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				} }, item.name, &self.typarams.to_impl()));
				break 'try0 Ok(());
			};
			match r0 {
				Err(e @ Throwable) => {
					System::err.printf("In RustImpl analysis: %s\n", &e.getLocalizedMessage());
					self.impl_problems.add(&"%s".formatted(&e.getMessage()));
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
	}

	fn analyze_enum(&self, item: &java2rust::rust_item::RustItem, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
		for args in self.constant_args {
			let rendered: Vec<String> = ArrayList::new();
			for arg in args {
				rendered.add(&transpiler.describe(arg));
			}
			self.arg_values.add(rendered);
		}
	}

	fn analyze_interface(&self, item: &java2rust::rust_item::RustItem, decl: &com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		// Supertraits from the `extends` clause.
		for t in decl.get_extended_types() {
			let r0 = 'try0: {
				let ref_: ResolvedReferenceType = match t.resolve().as_reference_type() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				let supertrait: RustItem = transpiler.registry.item(&ref_.get_id());
				self.supertraits.add(if supertrait != null { supertrait.impl_path() } else { transpiler.typeMapper.type_name(ref_) });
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
		for param in match item.resolved.as_interface() {
			Err(e) => break 'try0 Err(e),
			Ok(s) => s,
		}.get_type_parameters() {
			let r1 = 'try1: {
				if !param.is_bounded() {
					self.type_params.add(&param.get_name());
					continue;
				}
				let sb: StringBuilder = StringBuilder::new();
				sb.append(&param.get_name());
				sb.append(": ");
				let bounds: StringJoiner = StringJoiner::new("+");
				for bound in param.get_bounds() {
					bounds.add(&match transpiler.typeMapper.describe(&bound.get_type()) {
						Err(e) => break 'try1 Err(e),
						Ok(s) => s,
					});
				}
				sb.append(bounds);
				self.type_params.add(&sb.toString());
				break 'try1 Ok(());
			};
			match r1 {
				Err(e @ Throwable) => {
					System::err.println(e);
					self.type_params.add(&"/* %s */ %s".formatted(&e.getMessage(), &param.get_name()));
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
	}
}