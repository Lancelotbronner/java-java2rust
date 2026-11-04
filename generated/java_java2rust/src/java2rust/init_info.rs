use javaparser_core::com::github::javaparser::ast::body::BodyDeclaration;
use javaparser_core::com::github::javaparser::ast::body::InitializerDeclaration;
use javaparser_core::com::github::javaparser::ast::body::TypeDeclaration;

/// /// Info for an `InitializerDeclaration` (static block), stored on the node
/// /// (see {@link RustData}).
pub trait InitInfo: crate::java2rust::function_info::FunctionInfo {
	fn to_string(&self) -> java::lang::String;
}

pub struct InitInfo {
	item: crate::java2rust::rust_item::RustItem,
	id: java::lang::String,
	name: java::lang::String,
	visibility: /* Java */ java2rust::RustVisibility /**/,
	typarams: crate::java2rust::rust_ty_params::RustTyParams,
	params: crate::java2rust::rust_params::RustParams,
	thrown: java::util::Set,
	calls: crate::java2rust::rust_calls::RustCalls,
	return_type: java::lang::String,
	body: java::lang::String,
	java: javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration,
}

impl crate::java2rust::function_info::FunctionInfo for InitInfo {
	fn analyze(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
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
	/// /// Adds the exceptions declared on the declaration.
	fn thrown(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {}
	/// /// Renders the body and return type.
	fn render(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {}
	fn item(&self) -> crate::java2rust::rust_item::RustItem { self.item }
	fn params(&self) -> crate::java2rust::rust_params::RustParams { self.params }
	fn calls(&self) -> crate::java2rust::rust_calls::RustCalls { self.calls }
	/// /// Adds the exceptions declared on the declaration.
	fn thrown(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {}
}

impl crate::java2rust::init_info::InitInfo for InitInfo {
	fn to_string(&self) -> java::lang::String { "init %s".formatted(&self.java.get_body()) }
}

impl InitInfo {
	pub fn new(item: &crate::java2rust::rust_item::RustItem, java: &javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> crate::java2rust::init_info::InitInfo {
		super(item, &crate::java2rust::init_info::InitInfo::id(java), "init", RustVisibility::crate::java2rust::rust_visibility::RustVisibility::INFERRED, RustParams::crate::java2rust::rust_params::RustParams::EMPTY);
		self.java = java;
	}

	fn id(java: &javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> java::lang::String {
		let ty: TypeDeclaration<?> = ((java.get_parent_node().get()) as BodyDeclaration<?>).as_type_declaration()?;
		return ty.get_fully_qualified_name().orElse(&ty.get_name_as_string());
	}
}