use javaparser_core::com::github::javaparser::ast::DataKey;
use javaparser_core::com::github::javaparser::ast::body::ConstructorDeclaration;
use javaparser_core::com::github::javaparser::ast::body::InitializerDeclaration;
use javaparser_core::com::github::javaparser::ast::body::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::body::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::expr::ObjectCreationExpr;
use java::util::Optional;

/// /// Keys and accessors for the Rust info attached to Java AST nodes.
/// /// javaparser stores node data in an identity-keyed map, so each kind of
/// /// data uses one shared {@link DataKey} instance.
pub struct RustData;

impl RustData {
	pub static METHOD: com::github::javaparser::ast::data_key::DataKey = Anon::new();

	pub static CONSTRUCTOR: com::github::javaparser::ast::data_key::DataKey = Anon::new();

	pub static INITIALIZER: com::github::javaparser::ast::data_key::DataKey = Anon::new();

	pub static FIELD: com::github::javaparser::ast::data_key::DataKey = Anon::new();

	pub static STATIC: com::github::javaparser::ast::data_key::DataKey = Anon::new();

	pub static ANON_NAME: com::github::javaparser::ast::data_key::DataKey = Anon::new();

	pub fn method(node: &com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> java2rust::method_info::MethodInfo {
		return node.find_data(self.METHOD)?.orElse(null);
	}

	pub fn method(node: &com::github::javaparser::ast::body::method_declaration::MethodDeclaration, info: &java2rust::method_info::MethodInfo) {
		node.set_data(self.METHOD, info);
	}

	pub fn constructor(node: &com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration) -> java2rust::constructor_info::ConstructorInfo {
		return node.find_data(self.CONSTRUCTOR)?.orElse(null);
	}

	pub fn constructor(node: &com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration, info: &java2rust::constructor_info::ConstructorInfo) {
		node.set_data(self.CONSTRUCTOR, info);
	}

	pub fn initializer(node: &com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> java2rust::init_info::InitInfo {
		return node.find_data(self.INITIALIZER)?.orElse(null);
	}

	pub fn initializer(node: &com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration, info: &java2rust::init_info::InitInfo) {
		node.set_data(self.INITIALIZER, info);
	}

	pub fn field(node: &com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> java2rust::field_info::FieldInfo {
		return node.find_data(self.FIELD)?.orElse(null);
	}

	pub fn field(node: &com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, info: &java2rust::field_info::FieldInfo) {
		node.set_data(self.FIELD, info);
	}

	pub fn static_field(node: &com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> java2rust::static_info::StaticInfo {
		return node.find_data(self.STATIC)?.orElse(null);
	}

	pub fn static_field(node: &com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, info: &java2rust::static_info::StaticInfo) {
		node.set_data(self.STATIC, info);
	}

	pub fn anon_name(node: &com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr) -> /* Java */ java::util::Optional /**/ {
		return node.find_data(self.ANON_NAME)?;
	}

	pub fn anon_name(node: &com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr, name: String) {
		node.set_data(self.ANON_NAME, name);
	}

	fn new() -> java2rust::rust_data::RustData {}
}