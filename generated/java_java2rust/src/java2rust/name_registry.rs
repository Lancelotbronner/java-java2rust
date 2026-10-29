use javaparser_core::com::github::javaparser::ast::body::MethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedMethodDeclaration;
use commons_lang3::org::jspecify::annotations::NonNull;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::util::HashMap;
use java::util::Map;

/// /// Everything the transpiler knows across all crates: type id → Rust
/// /// name, type id → IR item, and qualified method signature →
/// /// {@link FunctionInfo} (so a single info is shared per Java method).
/// /// Unregistered ids print as {@code /* Java */}.
pub struct NameRegistry {
	diagnostics: java2rust::diagnostics::Diagnostics,
	names: HashMap<String, String>,
	items: HashMap<String, java2rust::rust_item::RustItem>,
	methods: HashMap<String, java2rust::function_info::FunctionInfo>,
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
	pub fn item(&self, id: String) -> java2rust::rust_item::RustItem {
		return self.items.get(id);
	}

	pub fn register_name(&self, id: String, name: String) {
		self.names.put(id, name);
	}

	pub fn name_of(&self, id: String) -> String {
		return self.names.get(id);
	}

	pub fn name_of(&self, id: String, default_value: String) -> String {
		let name: String = self.names.get(id);
		return if name == null { default_value } else { name };
	}

	pub fn register(&self, method: &java2rust::function_info::FunctionInfo) {
		self.methods.put(method.id, method);
	}

	pub fn method(&self, qualified_signature: String) -> java2rust::function_info::FunctionInfo {
		let m: FunctionInfo = self.methods.get(qualified_signature);
		if m == null {
			self.diagnostics.error(&"Unknown method (not registered) '%s'".formatted(qualified_signature));
		}
		return m;
	}

	pub fn method(&self, resolved: &com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) -> java2rust::function_info::FunctionInfo {
		return self.methods.get(&resolved.get_qualified_signature());
	}

	/// /// The info for a method declaration, created (and stored on the node)
	/// /// when the declaration was not visited by the preanalyze pass.
	pub fn method(&self, decl: &com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> java2rust::function_info::FunctionInfo {
		let mut method: MethodInfo = RustData::method(decl)?;
		if method == null {
			method = MethodInfo::new(null, decl, &decl.resolve());
			RustData::method(decl, method);
			self.methods.put(method.id, method);
		}
		return method;
	}
}