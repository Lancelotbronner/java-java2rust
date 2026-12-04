use javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
// use org::jspecify::annotations::NonNull;  // no such package in this run
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util::Collection;
use java::util::HashMap;
use java::util::Map;

/// /// Everything the transpiler knows across all crates: type id → Rust
/// /// name, type id → IR item, and qualified method signature →
/// /// {@link FunctionInfo} (so a single info is shared per Java method).
/// /// Unregistered ids print as {@code /* Java */}.
pub struct NameRegistry {
	diagnostics: crate::java2rust::diagnostics::Diagnostics,
	names: java::util::Map = HashMap::new(),
	items: java::util::Map = HashMap::new(),
	methods: java::util::Map = HashMap::new(),
	printing: java::lang::String,
}

impl NameRegistry {
	pub fn new(diagnostics: &crate::java2rust::diagnostics::Diagnostics) -> crate::java2rust::name_registry::NameRegistry {
		let mut self_ = NameRegistry {
			diagnostics: null,
			printing: null,
			..
		};

		self_.diagnostics = diagnostics;
		self_
	}

	pub fn register(&self, item: &crate::java2rust::rust_item::RustItem) {
		self.names.put(&item.id(), &item.path());
		self.items.put(&item.id(), item);
	}

	/// /// The registered IR item for a resolved type id, if any.
	pub fn item(&self, id: &java::lang::String) -> crate::java2rust::rust_item::RustItem {
		return self.items.get(id);
	}

	pub fn register_name(&self, id: &java::lang::String, name: &java::lang::String) {
		self.names.put(id, name);
	}

	pub fn name_of(&self, id: &java::lang::String) -> java::lang::String {
		let name: String = self.names.get(id);
		return if name == null { null } else { self.qualified(id, name) };
	}

	/// /// D-PATH: a registered path that crosses crates is rooted at the declaring crate’s
	/// /// name instead of `crate`. Only a name that is itself a registered path qualifies:
	/// /// an id re-registered with a bare simple name (D1 enums, instance fields) keeps printing bare.
	/// /// A static member’s id is `<declaring type id>.<member>` (see {@link StaticInfo.id})
	/// /// and its registered name is the declaring type’s path plus the member (see
	/// /// {@link JavaPreanalyzer#visit(VariableDeclarator, Object)}), so the owner supplies the path
	/// /// whose root gets swapped.
	fn qualified(&self, id: &java::lang::String, name: &java::lang::String) -> java::lang::String {
		let mut item: RustItem = self.items.get(id);
		let mut path: String = if item == null { null } else { item.path() };
		// name carries that type’s path, so the root can be re-rooted from the owner.
		if path == null {
			/* final */ let dot: i32 = id.lastIndexOf('.');
			if dot > 0 {
				let owner: RustItem = self.items.get(&id.substring(0, dot));
				if owner != null && name.startsWith(owner.path() + "::") {
					item = owner;
					path = owner.path();
				}
			}
		}
		if item == null || item.module == null || self.printing == null || item.module.crate.name.equals(self.printing) || !name.equals(path) && !name.startsWith(path + "::") {
			return name;
		}
		return item.absolute_path() + name.substring(&path.length());
	}

	pub fn name_of(&self, id: &java::lang::String, default_value: &java::lang::String) -> java::lang::String {
		let name: String = self.names.get(id);
		return if name == null { default_value } else { self.qualified(id, name) };
	}

	pub fn register(&self, method: &crate::java2rust::function_info::FunctionInfo) {
		self.methods.put(method.id, method);
	}

	pub fn method(&self, qualified_signature: &java::lang::String) -> crate::java2rust::function_info::FunctionInfo {
		let m: FunctionInfo = self.methods.get(qualified_signature);
		if m == null {
			self.diagnostics.error(&"Unknown method (not registered) '%s'".formatted(qualified_signature));
		}
		return m;
	}

	pub fn method(&self, resolved: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) -> crate::java2rust::function_info::FunctionInfo {
		return self.methods.get(&resolved.get_qualified_signature());
	}

	/// /// Every registered method info, for passes that walk the whole call graph
	/// /// (see {@link JavaTranspiler.propagateSelfMut}).
	pub fn all_methods(&self) -> java::util::Collection {
		return self.methods.values();
	}

	/// /// Every registered IR item, for passes that walk the whole type graph
	/// /// (see {@link JavaTranspiler.composeSupers}).
	pub fn all_items(&self) -> java::util::Collection {
		return self.items.values();
	}

	/// /// The info for a method declaration, created (and stored on the node)
	/// /// when the declaration was not visited by the preanalyze pass.
	pub fn method(&self, decl: &javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> crate::java2rust::function_info::FunctionInfo {
		let mut method: MethodInfo = RustData::method(decl)?;
		if method == null {
			method = MethodInfo::new(null, decl, &decl.resolve());
			decl.set_data(crate::java2rust::rust_data::METHOD, method);
			self.methods.put(method.id, method);
		}
		return method;
	}
}