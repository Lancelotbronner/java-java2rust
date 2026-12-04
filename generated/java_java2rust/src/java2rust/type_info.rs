use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::node_list::NodeList;
use javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration;
use javaparser_core::com::github::javaparser::ast::body::record_declaration::RecordDeclaration;
use javaparser_core::com::github::javaparser::ast::expr::expression::Expression;
use javaparser_core::com::github::javaparser::ast::r#type::r#type::Type;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util;
use java::util::function::Supplier;

/// /// Type-level analysis data for a {@link RustItem}, attached to (and read
/// /// from) the item's Java AST node. Computed once by {@link #analyze} and
/// /// rendered later by {@link RustRender}.
pub struct TypeInfo {
	typarams: crate::java2rust::rust_ty_params::RustTyParams = RustTyParams::new(),
	own_trait_methods: java::util::List = ArrayList::new(),
	trait_impls: java::util::List = ArrayList::new(),
	supertraits: java::util::List = ArrayList::new(),
	type_params: java::util::List = ArrayList::new(),
	impls: java::util::List = ArrayList::new(),
	impl_problems: java::util::List = ArrayList::new(),
	constants: java::util::List = ArrayList::new(),
	constant_args: java::util::List = ArrayList::new(),
	arg_values: java::util::List = ArrayList::new(),
	own_trait: java::lang::String,
	semicolon: bool,
}

impl TypeInfo {
	/// /// Registers an enum constant (unit variant) with its constructor args.
	pub fn constant(&self, name: &java::lang::String, args: &javaparser_core::com::github::javaparser::ast::node_list::NodeList) {
		self.constants.add(&Java2Rust::to_pascal_case(name));
		self.constant_args.add(args);
	}

	/// /// Runs this item's type-level analysis. The item's statics, methods,
	/// /// and fields must have been analyzed already.
	pub fn analyze(&mut self, item: &crate::java2rust::rust_item::RustItem, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		if java::lang::instance_of::<ClassOrInterfaceDeclaration>(item.java) {
			if d.is_interface() {
				self.analyze_interface(item, d, transpiler);
			}else {self.analyze_class(item, transpiler);
			}
		} else if java::lang::instance_of::<EnumDeclaration>(item.java) {
			self.analyze_enum(item, transpiler);
		} else if java::lang::instance_of::<RecordDeclaration>(item.java) {
			self.analyze_record(item, transpiler);
		}
	}

	fn analyze_interface(&self, item: &crate::java2rust::rust_item::RustItem, decl: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		// Supertraits from the `extends` clause.
		for t in decl.get_extended_types() {
			let r0 = 'try0: {
				let r#ref: ResolvedReferenceType = match t.resolve().as_reference_type() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				let supertrait: RustItem = transpiler.registry.item(&r#ref.get_id());
				self.supertraits.add(if supertrait != null { supertrait.impl_path() } else { transpiler.typeMapper.type_name(r#ref) });
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<RuntimeException>(e) || java::lang::instance_of::<StackOverflowError>(e) => {
					transpiler.diagnostics.error(&"Cannot resolve this supertrait: %s".formatted(&Diagnostics::reason(e)), t);
					self.supertraits.add(&"/* Java */ %s".formatted(t));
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
					bounds.add(&transpiler.typeMapper.describe(&bound.get_type()));
				}
				sb.append(bounds);
				self.type_params.add(&sb.toString());
				break 'try1 Ok(());
			};
			match r1 {
				Err(e) if java::lang::instance_of::<RuntimeException>(e) || java::lang::instance_of::<StackOverflowError>(e) => {
					transpiler.diagnostics.error(&"Cannot resolve the bounds of type parameter '%s': %s".formatted(&param.get_name(), &Diagnostics::reason(e)));
					self.type_params.add(&param.get_name());
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
	}

	fn analyze_class(&mut self, item: &crate::java2rust::rust_item::RustItem, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		self.typarams.analyze(&item.resolved.as_class()?, transpiler);
		self.analyze_trait(item, transpiler);
		self.analyze_implemented_interfaces(item, || item.resolved.as_class()?.get_all_interfaces(), transpiler);
	}

	fn analyze_enum(&self, item: &crate::java2rust::rust_item::RustItem, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		for args in self.constant_args {
			let rendered: List = ArrayList::new();
			for arg in args {
				rendered.add(&transpiler.describe(arg));
			}
			self.arg_values.add(rendered);
		}
	}

	fn analyze_record(&mut self, item: &crate::java2rust::rust_item::RustItem, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		// Records do implement interfaces; getAllInterfaces is javaparser's own stub for a
		// record declaration (it returns null, while its neighbour getInterfaces walks the
		// declaration's implemented types), so the blocks went missing without any diagnostic.
		self.typarams.analyze(&item.resolved.as_record()?, transpiler);
		self.analyze_implemented_interfaces(item, || item.resolved.as_record()?.get_interfaces(), transpiler);
	}

	/// /// Resolving a class or record's implemented-interface list may fail as a whole; the
	/// /// individual entries are then handled by {@link #analyzeImpls}.
	fn analyze_implemented_interfaces(&mut self, item: &crate::java2rust::rust_item::RustItem, interfaces: &java::util::function::Supplier, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		let r0 = 'try0: {
			self.analyze_impls(item, &interfaces.get(), transpiler);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<RuntimeException>(e) || java::lang::instance_of::<StackOverflowError>(e) => {
				transpiler.diagnostics.error(&"Cannot resolve the interfaces this type implements: %s".formatted(&Diagnostics::reason(e)), item.java);
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}

	/// /// D-T9-1: emit `trait <Name>` when the class declares instance methods and
	/// /// participates in a hierarchy (extends, or is extended); plus one
	/// /// `impl <T> for <This>` block per trait in the chain + the own trait.
	fn analyze_trait(&mut self, item: &crate::java2rust::rust_item::RustItem, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		// enclosing-class hierarchy is dropped (no own trait, no impl-for).
		if crate::java2rust::type_info::TypeInfo::nested(item.java as ClassOrInterfaceDeclaration) {
			return;
		}
		let supers: List = crate::java2rust::type_info::TypeInfo::supers(&item.resolved.as_class()?, transpiler);
		let own: List = crate::java2rust::type_info::TypeInfo::own_trait_methods(item, supers);
		if crate::java2rust::type_info::TypeInfo::instance_methods(item).isEmpty() || (supers.isEmpty() && !self.extended_by(item, transpiler)) {
			return;
		}
		// Supertraits: the direct superclass only, and only if it has instance methods.
		if !supers.isEmpty() && !crate::java2rust::type_info::TypeInfo::instance_methods(&supers.get(0)).isEmpty() {
			self.supertraits.add(&supers.get(0).impl_path());
		}
		self.ownTraitMethods.addAll(own);
		// Class traits render bodyless with no blank lines between methods and
		// no comment; they have no fields or type parameters of their own.
		self.own_trait = RustRender::render_trait(item.name, item.visibility, self.supertraits, &List::of(), &List::of(), own, null, true);
		// impl-for blocks: ancestors (farthest first), then the own trait.
		let chain: List = ArrayList::new(supers);
		Collections::reverse(chain);
		for a in chain {
			let methods: List = crate::java2rust::type_info::TypeInfo::own_trait_methods(a, &crate::java2rust::type_info::TypeInfo::supers(&a.resolved.as_class()?, transpiler));
			if !methods.isEmpty() {
				self.trait_impls.add(&crate::java2rust::type_info::TypeInfo::impl_for(a, item, methods, supers, transpiler));
			}
		}
		self.trait_impls.add(&crate::java2rust::type_info::TypeInfo::impl_for(item, item, own, supers, transpiler));
	}

	/// /// Resolves implemented interfaces to pre-rendered `impl … for … {}`
	/// /// blocks; unresolvable ones are recorded as problems.
	fn analyze_impls(&mut self, item: &crate::java2rust::rust_item::RustItem, implemented: &java::util::List, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		if implemented == null {
			return;
		}
		for i in implemented {
			let r0 = 'try0: {
				// Registered traits print their implPath (`pub` → crate path,
				// otherwise bare); unregistered ones fall back to describe.
				let r#trait: RustItem = transpiler.registry.item(&i.get_id());
				self.impls.add(&"impl%s %s for %s%s {}".formatted(&self.typarams.to_bounds(), if r#trait != null { r#trait.impl_path() } else { transpiler.typeMapper.describe(i) }, item.name, &self.typarams.to_impl()));
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<RuntimeException>(e) || java::lang::instance_of::<StackOverflowError>(e) => {
					transpiler.diagnostics.error(&"Cannot resolve this implemented interface: %s".formatted(&Diagnostics::reason(e)), item.java);
					self.impl_problems.add(&Diagnostics::reason(e));
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
	}

	/// /// D-T12-1: true for member (in a class/enum/record body) or local
	/// /// (in a method body) class declarations — i.e. not a top-level decl.
	fn nested(d: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration) -> bool {
		return !(java::lang::instance_of::<CompilationUnit>(d.get_parent_node().orElse(null)));
	}

	/// /// The superclass chain, nearest first: `java.lang.Object` excluded, only
	/// /// registered class items — the same chain a subclass composes as `base` fields,
	/// /// so a field access can count the `base` hops with it.
	pub fn supers(decl: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> java::util::List {
		let list: List = ArrayList::new();
		let mut sup: Optional = crate::java2rust::type_info::TypeInfo::superclass(decl);
		while sup.isPresent() && !sup.get().get_qualified_name().equals("java.lang.Object") {
			let item: RustItem = transpiler.registry.item(&sup.get().get_id());
			if !(item != null && java::lang::instance_of::<ClassOrInterfaceDeclaration>(item.java)) || d.is_interface() {
				break;
			}
			list.add(item);
			sup = crate::java2rust::type_info::TypeInfo::superclass(&sup.get());
		}
		return list;
	}

	/// /// The methods that form a class's own trait: its declared instance
	/// /// methods that do not override a superclass method.
	fn own_trait_methods(c: &crate::java2rust::rust_item::RustItem, chain: &java::util::List) -> java::util::List {
		let list: List = ArrayList::new();
		for m in crate::java2rust::type_info::TypeInfo::instance_methods(c) {
			let r#override: bool = chain.stream().anyMatch(|s| crate::java2rust::type_info::TypeInfo::instance_methods(s).stream().anyMatch(|p| p.java.get_name_as_string().equals(&m.java.get_name_as_string())));
			if !r#override {
				list.add(m);
			}
		}
		return list;
	}

	/// /// Instance (non-static) declared methods.
	fn instance_methods(item: &crate::java2rust::rust_item::RustItem) -> java::util::List {
		let list: List = ArrayList::new();
		for m in item.methods {
			if java::lang::instance_of::<MethodInfo>(m) && !rm.java.is_static() {
				list.add(rm);
			}
		}
		return list;
	}

	/// /// True if some other class in the same package extends this one (transitively).
	fn extended_by(&self, item: &crate::java2rust::rust_item::RustItem, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> bool {
		for other in item.module.items() {
			if other == item {
				continue;
			}
			if java::lang::instance_of::<ClassOrInterfaceDeclaration>(other.java) && !d.is_interface() {
				// does not count as a subclass.
				if crate::java2rust::type_info::TypeInfo::nested(d) {
					continue;
				}
				let mut sup: Optional = crate::java2rust::type_info::TypeInfo::superclass(&other.resolved.as_class()?);
				while sup.isPresent() {
					if sup.get().get_id().equals(&item.id()) {
						return true;
					}
					sup = crate::java2rust::type_info::TypeInfo::superclass(&sup.get());
				}
			}
		}
		return false;
	}

	/// /// One `impl <T> for <S>` block; each trait method is resolved to the
	/// /// nearest override in this class's chain.
	fn impl_for(trait_owner: &crate::java2rust::rust_item::RustItem, item: &crate::java2rust::rust_item::RustItem, trait_methods: &java::util::List, supers: &java::util::List, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> java::lang::String {
		let body: StringJoiner = StringJoiner::new("\n", &"impl %s for %s {\n".formatted(&trait_owner.impl_path(), item.name), "\n}");
		// field is reached through that struct’s `base` chain.
		for m in trait_methods {
			body.add("\t" + RustItem::reindent(&crate::java2rust::type_info::TypeInfo::nearest(m, item, supers).to_impl_method(transpiler, item)));
		}
		return body.toString();
	}

	/// /// The direct superclass declaration (`java.lang.Object` may still match). Shared
	/// /// with {@link JavaTranspiler.composeSupers}, which needs it for a superclass this run
	/// /// does not print at all (D-JDK: an assumed crate owns it).
	fn superclass(c: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration) -> java::util::Optional {
		return c.get_super_class().flatMap(|t| t.get_type_declaration().map(|d| d as ResolvedClassDeclaration));
	}

	/// /// The nearest non-static declared version of a method in this class's chain.
	fn nearest(m: &crate::java2rust::method_info::MethodInfo, item: &crate::java2rust::rust_item::RustItem, supers: &java::util::List) -> crate::java2rust::method_info::MethodInfo {
		let java_name: String = m.java.get_name_as_string();
		let r#self: MethodInfo = crate::java2rust::type_info::TypeInfo::find(item, java_name);
		if r#self != null {
			return r#self;
		}
		for s in supers {
			let p: MethodInfo = crate::java2rust::type_info::TypeInfo::find(s, java_name);
			if p != null {
				return p;
			}
		}
		return m;
	}

	fn find(c: &crate::java2rust::rust_item::RustItem, java_name: &java::lang::String) -> crate::java2rust::method_info::MethodInfo {
		for m in crate::java2rust::type_info::TypeInfo::instance_methods(c) {
			if m.java.get_name_as_string().equals(java_name) {
				return m;
			}
		}
		unimplemented!();
	}
}