use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
// use org::jspecify::annotations::NonNull;  // no such package in this run
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util::LinkedHashSet;
use java::util::Set;

/// /// Rust info for one Java function declaration (method, constructor, or
/// /// initializer block). Stored on the declaration node itself (see
/// /// {@link RustData}) so every renderer shares a single analyzed instance.
pub struct FunctionInfo {
	item: crate::java2rust::rust_item::RustItem,
	id: java::lang::String,
	name: java::lang::String,
	visibility: crate::java2rust::rust_visibility::RustVisibility,
	typarams: crate::java2rust::rust_ty_params::RustTyParams = RustTyParams::new(),
	params: crate::java2rust::rust_params::RustParams,
	thrown: java::util::Set = LinkedHashSet::new(),
	calls: crate::java2rust::rust_calls::RustCalls = RustCalls::new(),
	return_type: java::lang::String,
	body: java::lang::String,
}

impl FunctionInfo {
	fn new(item: &crate::java2rust::rust_item::RustItem, id: &java::lang::String, name: &java::lang::String, visibility: &crate::java2rust::rust_visibility::RustVisibility, params: &crate::java2rust::rust_params::RustParams) -> crate::java2rust::function_info::FunctionInfo {
		let mut self_ = FunctionInfo {
			item: null,
			id: null,
			name: null,
			visibility: null,
			params: null,
			return_type: null,
			body: null,
			..
		};

		self_.item = item;
		self_.id = id;
		self_.name = name;
		self_.visibility = visibility;
		self_.params = params;
		self_
	}

	pub fn analyze(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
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
	fn prepare(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {}

	pub fn thrown(&self) -> java::util::Set {
		return self.thrown;
	}

	/// /// Adds the exceptions declared on the declaration.
	fn thrown(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {}

	/// /// Renders the body and return type.
	fn render(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {}

	/// /// Whether this member is static, which decides how an unqualified call inside
	/// /// it finds its receiver (a static member through its declaring type, an instance one
	/// /// through `self`). Constructors are never static; methods and initializer blocks ask
	/// /// their declaration.
	fn is_static(&self) -> bool {
		return false;
	}

	pub fn item(&self) -> crate::java2rust::rust_item::RustItem {
		return self.item;
	}

	pub fn params(&self) -> crate::java2rust::rust_params::RustParams {
		return self.params;
	}

	pub fn calls(&self) -> crate::java2rust::rust_calls::RustCalls {
		return self.calls;
	}
}