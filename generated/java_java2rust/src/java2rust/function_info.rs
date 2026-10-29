use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use commons_lang3::org::jspecify::annotations::NonNull;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::util::HashSet;
use java::util::Set;

/// /// Rust info for one Java function declaration (method, constructor, or
/// /// initializer block). Stored on the declaration node itself (see
/// /// {@link RustData}) so every renderer shares a single analyzed instance.
pub struct FunctionInfo {
	item: java2rust::rust_item::RustItem,
	id: String,
	name: String,
	visibility: /* Java */ java2rust::RustVisibility /**/,
	typarams: java2rust::rust_ty_params::RustTyParams,
	params: java2rust::rust_params::RustParams,
	thrown: HashSet<com::github::javaparser::resolution::types::resolved_type::ResolvedType>,
	calls: java2rust::rust_calls::RustCalls,
	return_type: String,
	body: String,
}

impl FunctionInfo {
	fn new(item: &java2rust::rust_item::RustItem, id: String, name: String, visibility: &/* Java */ java2rust::RustVisibility /**/, params: &java2rust::rust_params::RustParams) -> java2rust::function_info::FunctionInfo {
		self.item = item;
		self.id = id;
		self.name = name;
		self.visibility = visibility;
		self.params = params;
	}

	pub fn analyze(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
		self.prepare(transpiler);
		self.calls.analyze(transpiler);
		// Assign all thrown errors
		for callee in self.calls.callees {
			self.thrown.addAll(&callee.thrown());
		}
		self.thrown(transpiler);
		self.render(transpiler);
	}

	/// /// Analyzes the type and value parameters (no-op when absent).
	fn prepare(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {}

	/// /// Adds the exceptions declared on the declaration.
	fn thrown(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {}

	/// /// Renders the body and return type.
	fn render(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {}

	pub fn item(&self) -> java2rust::rust_item::RustItem {
		return self.item;
	}

	pub fn params(&self) -> java2rust::rust_params::RustParams {
		return self.params;
	}

	pub fn calls(&self) -> java2rust::rust_calls::RustCalls {
		return self.calls;
	}

	pub fn thrown(&self) -> HashSet<com::github::javaparser::resolution::types::resolved_type::ResolvedType> {
		return self.thrown;
	}
}