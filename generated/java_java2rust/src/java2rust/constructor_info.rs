use javaparser_core::com::github::javaparser::ast::body::ConstructorDeclaration;
use javaparser_core::com::github::javaparser::ast::type::ReferenceType;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedConstructorDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use java::util::stream::Collectors;

/// /// Info for a `ConstructorDeclaration`, stored on the node (see {@link RustData}).
pub trait ConstructorInfo: java2rust::function_info::FunctionInfo {
	fn to_string(&self) -> java::lang::String;
}

pub struct ConstructorInfo {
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
	java: com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration,
	resolved: com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration,
}

impl java2rust::function_info::FunctionInfo for ConstructorInfo {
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
	fn prepare(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
		typarams.analyze(self.resolved, transpiler);
		params.analyze(transpiler);
	}
	fn thrown(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
		for ty in self.java.get_thrown_exceptions() {
			thrown.add(&ty.resolve());
		}
	}
	fn render(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
		let success_type: String = transpiler.typeMapper.describe(&self.resolved.declaring_type());
		return_type = " -> %s ".formatted(success_type);
		//TODO: body should start with `let mut self = MyType {}` and end with `self`
		body = transpiler.describe(&self.java.get_body(), self);
		if !thrown.isEmpty() {
			let error_type: String = thrown.stream().map(ResolvedType::describe).collect(&Collectors::joining(" | "));
			return_type = " /* thrown(%s) */%s".formatted(error_type, return_type);
		}
	}
	fn item(&self) -> java2rust::rust_item::RustItem { self.item }
	fn params(&self) -> java2rust::rust_params::RustParams { self.params }
	fn calls(&self) -> java2rust::rust_calls::RustCalls { self.calls }
	fn thrown(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
		for ty in self.java.get_thrown_exceptions() {
			thrown.add(&ty.resolve());
		}
	}
}

impl java2rust::constructor_info::ConstructorInfo for ConstructorInfo {
	fn to_string(&self) -> java::lang::String { format!("{visibility}fn {name}{typarams}{params}{return_type}{body}") }
}

impl ConstructorInfo {
	pub fn new(item: &java2rust::rust_item::RustItem, java: &com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration, resolved: &com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration) -> java2rust::constructor_info::ConstructorInfo {
		super(item, &(if resolved == null { java.resolve() } else { resolved }).get_qualified_signature(), "new", &RustVisibility::r#pub(&java.is_public()), RustParams::new(null, &java.get_parameters()));
		self.java = java;
		self.resolved = if resolved == null { java.resolve() } else { resolved };
	}
}