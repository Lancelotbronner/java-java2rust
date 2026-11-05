use javaparser_core::com::github::javaparser::ast::body::body_declaration::BodyDeclaration;
use javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration;
use javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;

/// /// Info for an `InitializerDeclaration` (static block), stored on the node
/// /// (see {@link RustData}).
pub trait InitInfo: crate::java2rust::function_info::FunctionInfo {
	fn to_string(&self) -> java::lang::String;
}

pub struct InitInfo {
	base: crate::java2rust::function_info::FunctionInfo,
	java: javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration,
}

impl crate::java2rust::function_info::FunctionInfo for InitInfo {
	fn analyze(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		self.prepare(transpiler);
		self.base.calls.analyze(transpiler);
		// Assign all thrown errors
		for callee in self.base.calls.callees {
			self.base.thrown.addAll(&callee.thrown());
		}
		self.thrown(transpiler);
		self.render(transpiler);
	}
	fn is_static(&self) -> bool { self.java.is_static() }
	/// /// Analyzes the type and value parameters (no-op when absent).
	fn prepare(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {}
	/// /// Adds the exceptions declared on the declaration.
	fn thrown(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {}
	/// /// Renders the body and return type.
	fn render(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {}
	fn item(&self) -> crate::java2rust::rust_item::RustItem { self.base.item }
	fn params(&self) -> crate::java2rust::rust_params::RustParams { self.base.params }
	fn calls(&self) -> crate::java2rust::rust_calls::RustCalls { self.base.calls }
	/// /// Adds the exceptions declared on the declaration.
	fn thrown(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {}
}

impl crate::java2rust::init_info::InitInfo for InitInfo {
	fn to_string(&self) -> java::lang::String { "init %s".formatted(&self.java.get_body()) }
}

impl InitInfo {
	pub fn new(item: &crate::java2rust::rust_item::RustItem, java: &javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> crate::java2rust::init_info::InitInfo {
		let mut self_ = InitInfo {
			base: FunctionInfo::new(item, &crate::java2rust::init_info::InitInfo::id(java), "init", crate::java2rust::rust_visibility::RustVisibility::INFERRED, crate::java2rust::rust_params::RustParams::EMPTY),
			java: null,
		};

		self_.java = java;
		self_
	}

	fn id(java: &javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> java::lang::String {
		let ty: TypeDeclaration<?> = ((java.get_parent_node().get()) as BodyDeclaration<?>).as_type_declaration()?;
		return ty.get_fully_qualified_name().orElse(&ty.get_name_as_string());
	}
}