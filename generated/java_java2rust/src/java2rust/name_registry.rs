use javaparser_core::com::github::javaparser::ast::body::MethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedMethodDeclaration;
use commons_lang3::org::jspecify::annotations::NonNull;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::util::Collection;
use java::util::HashMap;
use java::util::Map;

/// /// Everything the transpiler knows across all crates: type id → Rust
/// /// name, type id → IR item, and qualified method signature →
/// /// {@link FunctionInfo} (so a single info is shared per Java method).
/// /// Unregistered ids print as {@code /* Java */}.
pub struct NameRegistry {
	diagnostics: java2rust::diagnostics::Diagnostics,
	names: java::util::Map,
	items: java::util::Map,
	methods: java::util::Map,
}

impl NameRegistry {
	pub fn new(diagnostics: &java2rust::diagnostics::Diagnostics) -> java2rust::name_registry::NameRegistry {
		self.diagnostics = diagnostics;
	}

	pub fn register(&self, item: &java2rust::rust_item::RustItem) {
		self.names.put(&item.id(), &item.path());
		self.items.put(&item.id(), item);
	}

	/// /// The registered IR item for a resolved type id, if any.
	pub fn item(&self, id: &java::lang::String) -> java2rust::rust_item::RustItem {
		return self.items.get(id);
	}

	pub fn register_name(&self, id: &java::lang::String, name: &java::lang::String) {
		self.names.put(id, name);
	}

	pub fn name_of(&self, id: &java::lang::String) -> java::lang::String {
		return self.names.get(id);
	}

	pub fn name_of(&self, id: &java::lang::String, default_value: &java::lang::String) -> java::lang::String {
		let name: String = self.names.get(id);
		return if name == null { default_value } else { name };
	}

	pub fn register(&self, method: &java2rust::function_info::FunctionInfo) {
		self.methods.put(method.id, method);
	}

	pub fn method(&self, qualified_signature: &java::lang::String) -> java2rust::function_info::FunctionInfo {
		let m: FunctionInfo = self.methods.get(qualified_signature);
		if m == null {
			self.diagnostics.error(&"Unknown method (not registered) '%s'".formatted(qualified_signature));
		}
		return m;
	}

	pub fn method(&self, resolved: &com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) -> java2rust::function_info::FunctionInfo {
		return self.methods.get(&resolved.get_qualified_signature());
	}

	/// /// Every registered method info, for passes that walk the whole call graph
	/// /// (see {@link JavaTranspiler.propagateSelfMut}).
	pub fn all_methods(&self) -> java::util::Collection {
		return self.methods.values();
	}

	/// /// The info for a method declaration, created (and stored on the node)
	/// /// when the declaration was not visited by the preanalyze pass.
	pub fn method(&self, decl: &com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> java2rust::function_info::FunctionInfo {
		let mut method: MethodInfo = RustData::method(decl)?;
		if method == null {
			method = MethodInfo::new(null, decl, &decl.resolve());
			decl.set_data(RustData::METHOD, method);
			self.methods.put(method.id, method);
		}
		return method;
	}
}