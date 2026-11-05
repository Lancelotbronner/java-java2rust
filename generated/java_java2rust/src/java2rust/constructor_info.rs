use javaparser_core::com::github::javaparser::ast::body::ConstructorDeclaration;
use javaparser_core::com::github::javaparser::ast::r#type::ReferenceType;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedConstructorDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use java::util::stream::Collectors;

/// /// Info for a `ConstructorDeclaration`, stored on the node (see {@link RustData}).
pub trait ConstructorInfo: crate::java2rust::function_info::FunctionInfo {
	fn to_string(&self) -> java::lang::String;
}

pub struct ConstructorInfo {
	base: crate::java2rust::function_info::FunctionInfo,
	java: javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration,
	resolved: javaparser_core::com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration,
}

impl crate::java2rust::function_info::FunctionInfo for ConstructorInfo {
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
	/// /// Whether this member is static, which decides how an unqualified call inside
	/// /// it finds its receiver (a static member through its declaring type, an instance one
	/// /// through `self`). Constructors are never static; methods and initializer blocks ask
	/// /// their declaration.
	fn is_static(&self) -> bool { false }
	fn prepare(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		self.base.typarams.analyze(self.resolved, transpiler);
		self.base.params.analyze(transpiler);
	}
	fn thrown(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		for ty in self.java.get_thrown_exceptions() {
			self.base.thrown.add(&ty.resolve());
		}
	}
	fn render(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		let success_type: String = transpiler.typeMapper.describe(&self.resolved.declaring_type());
		self.base.return_type = " -> %s ".formatted(success_type);
		//TODO: body should start with `let mut self = MyType {}` and end with `self`
		self.base.body = transpiler.describe(&self.java.get_body(), self);
		if !self.base.thrown.isEmpty() {
			let error_type: String = self.base.thrown.stream().map(ResolvedType::describe).collect(&Collectors::joining(" | "));
			self.base.return_type = " /* thrown(%s) */%s".formatted(error_type, self.base.return_type);
		}
	}
	fn item(&self) -> crate::java2rust::rust_item::RustItem { self.base.item }
	fn params(&self) -> crate::java2rust::rust_params::RustParams { self.base.params }
	fn calls(&self) -> crate::java2rust::rust_calls::RustCalls { self.base.calls }
	fn thrown(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		for ty in self.java.get_thrown_exceptions() {
			self.base.thrown.add(&ty.resolve());
		}
	}
}

impl crate::java2rust::constructor_info::ConstructorInfo for ConstructorInfo {
	fn to_string(&self) -> java::lang::String { self.base.visibility + "fn " + self.base.name + self.base.typarams + self.base.params + self.base.return_type + self.base.body }
}

impl ConstructorInfo {
	pub fn new(item: &crate::java2rust::rust_item::RustItem, java: &javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration, resolved: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration) -> crate::java2rust::constructor_info::ConstructorInfo {
		FunctionInfo::new(item, &(if resolved == null { java.resolve() } else { resolved }).get_qualified_signature(), "new", &RustVisibility::r#pub(&java.is_public()), RustParams::new(null, &java.get_parameters()));
		self.java = java;
		self.resolved = if resolved == null { java.resolve() } else { resolved };
	}
}