use javaparser_core::com::github::javaparser::ast::body::BodyDeclaration;
use javaparser_core::com::github::javaparser::ast::body::InitializerDeclaration;
use javaparser_core::com::github::javaparser::ast::body::TypeDeclaration;

/// /// Info for an `InitializerDeclaration` (static block), stored on the node
/// /// (see {@link RustData}).
pub trait InitInfo: java2rust::function_info::FunctionInfo {
	fn to_string(&self) -> java::lang::String;
}

pub struct InitInfo {
	item: java2rust::rust_item::RustItem,
	id: java::lang::String,
	name: java::lang::String,
	visibility: /* Java */ java2rust::RustVisibility /**/,
	typarams: java2rust::rust_ty_params::RustTyParams,
	params: java2rust::rust_params::RustParams,
	thrown: java::util::Set,
	calls: java2rust::rust_calls::RustCalls,
	return_type: java::lang::String,
	body: java::lang::String,
	java: com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration,
}

impl java2rust::function_info::FunctionInfo for InitInfo {
	fn analyze(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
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
	fn item(&self) -> java2rust::rust_item::RustItem { self.item }
	fn params(&self) -> java2rust::rust_params::RustParams { self.params }
	fn calls(&self) -> java2rust::rust_calls::RustCalls { self.calls }
	/// /// Adds the exceptions declared on the declaration.
	fn thrown(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {}
}

impl java2rust::init_info::InitInfo for InitInfo {
	fn to_string(&self) -> java::lang::String { "init %s".formatted(&self.java.get_body()) }
}

impl InitInfo {
	pub fn new(item: &java2rust::rust_item::RustItem, java: &com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> java2rust::init_info::InitInfo {
		super(item, &java2rust::init_info::InitInfo::id(java), "init", RustVisibility::java2rust::rust_visibility::RustVisibility::INFERRED, RustParams::java2rust::rust_params::RustParams::EMPTY);
		self.java = java;
	}

	fn id(java: &com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> java::lang::String {
		let ty: TypeDeclaration<?> = ((java.get_parent_node().get()) as BodyDeclaration<?>).as_type_declaration()?;
		return ty.get_fully_qualified_name().orElse(&ty.get_name_as_string());
	}
}