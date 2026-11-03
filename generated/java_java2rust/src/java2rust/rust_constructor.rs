use javaparser_core::com::github::javaparser::ast::body::ConstructorDeclaration;
use javaparser_core::com::github::javaparser::ast:: type::ReferenceType;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedConstructorDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use commons_lang3::org::jspecify::annotations::NonNull;
use java::util::HashSet;
use java::util::Set;
use java::util::stream::Collectors;

pub struct RustConstructor {
	java: com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration,
	resolved: com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration,
	id: String,
	visibility: /* Java */ java2rust::RustVisibility /**/,
	name: String,
	typarams: java2rust::rust_ty_params::RustTyParams,
	params: java2rust::rust_params::RustParams,
	thrown: HashSet<com::github::javaparser::resolution::types::resolved_type::ResolvedType>,
	calls: java2rust::rust_calls::RustCalls,
	item: java2rust::rust_item::RustItem,
	return_type: String,
	body: String,
}

impl RustConstructor {
	pub fn new(item: &java2rust::rust_item::RustItem, java: &com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration, resolved: &com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration) -> java2rust::rust_constructor::RustConstructor {
		self.item = item;
		self.java = java;
		self.resolved = if resolved == null { java.resolve() } else { resolved };
		self.id = self.resolved.get_qualified_signature();
		self.visibility = RustVisibility::pub_(&java.is_public());
		self.name = "new";
		self.params = RustParams::new(null, &java.get_parameters());
	}

	pub fn to_string(&self) -> String {
		return format!("{a0 = self.visibility}fn {a1 = self.name}{a2 = self.typarams}{a3 = self.params}{a4 = self.return_type}{a5 = self.body}");
	}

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

	pub fn analyze(&mut self, transpiler: &java2rust::java_transpiler::JavaTranspiler, item: &java2rust::rust_item::RustItem) /* thrown(java.lang.UnsupportedOperationException) */ {
		self.typarams.analyze(self.resolved, transpiler);
		self.params.analyze(transpiler)?;
		self.calls.analyze(transpiler);
		// Assign all thrown errors
		for callee in self.calls.callees {
			self.thrown.addAll(&callee.thrown());
		}
		// Method analysis
		let success_type: String = transpiler.describe(&self.resolved.declaring_type());
		self.return_type = " -> %s ".formatted(success_type);
		//TODO: body should start with `let mut self = MyType {}` and end with `self`
		self.body = transpiler.describe(&self.java.get_body(), self);
		for ty in self.java.get_thrown_exceptions() {
			self.thrown.add(&ty.resolve());
		}
		if !self.thrown.isEmpty() {
			let error_type: String = self.thrown.stream().map(ResolvedType::describe).collect(&Collectors::joining(" | "));
			self.return_type = " /* thrown(%s) */%s".formatted(error_type, self.return_type);
		}
	}
}

impl java2rust::i_rust_function::IRustFunction for RustConstructor {}