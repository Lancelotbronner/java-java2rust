use crate::java2rust::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
// use org::jspecify::annotations::NonNull;  // no such package in this run
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util::LinkedHashSet;
use java::util::Set;

/// /// Rust info for one Java function declaration (method, constructor, or
/// /// initializer block). Stored on the declaration node itself (see
/// /// {@link RustData}) so every renderer shares a single analyzed instance.
pub struct FunctionInfo {
	item: RustItem,
	id: String,
	name: String,
	visibility: RustVisibility,
	typarams: RustTyParams = RustTyParams::new(),
	params: RustParams,
	thrown: Set = LinkedHashSet::new(),
	calls: RustCalls = RustCalls::new(),
	return_type: String,
	body: String,
}

impl FunctionInfo {
	fn new(item: &RustItem, id: &String, name: &String, visibility: &RustVisibility, params: &RustParams) -> FunctionInfo {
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

	pub fn analyze(&self, transpiler: &JavaTranspiler) {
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
	fn prepare(&self, transpiler: &JavaTranspiler) {}

	pub fn thrown(&self) -> Set {
		return self.thrown;
	}

	/// /// Adds the exceptions declared on the declaration.
	fn thrown(&self, transpiler: &JavaTranspiler) {}

	/// /// Renders the body and return type.
	fn render(&self, transpiler: &JavaTranspiler) {}

	/// /// Whether this member is static, which decides how an unqualified call inside
	/// /// it finds its receiver (a static member through its declaring type, an instance one
	/// /// through `self`). Constructors are never static; methods and initializer blocks ask
	/// /// their declaration.
	fn is_static(&self) -> bool {
		return false;
	}

	pub fn item(&self) -> RustItem {
		return self.item;
	}

	pub fn params(&self) -> RustParams {
		return self.params;
	}

	pub fn calls(&self) -> RustCalls {
		return self.calls;
	}
}