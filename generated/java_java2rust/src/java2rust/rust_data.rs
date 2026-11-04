use javaparser_core::com::github::javaparser::ast::DataKey;
use javaparser_core::com::github::javaparser::ast::body::ConstructorDeclaration;
use javaparser_core::com::github::javaparser::ast::body::InitializerDeclaration;
use javaparser_core::com::github::javaparser::ast::body::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::body::VariableDeclarator;

/// /// Keys and accessors for the Rust info attached to Java AST nodes.
/// /// javaparser stores node data in an identity-keyed map, so each kind of
/// /// data uses one shared {@link DataKey} instance.
pub struct RustData;

impl RustData {
	pub fn method(node: &javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> crate::java2rust::method_info::MethodInfo {
		return node.find_data(self.METHOD)?.orElse(null);
	}

	pub fn constructor(node: &javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration) -> crate::java2rust::constructor_info::ConstructorInfo {
		return node.find_data(self.CONSTRUCTOR)?.orElse(null);
	}

	pub fn initializer(node: &javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration) -> crate::java2rust::init_info::InitInfo {
		return node.find_data(self.INITIALIZER)?.orElse(null);
	}

	pub fn field(node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> crate::java2rust::field_info::FieldInfo {
		return node.find_data(self.FIELD)?.orElse(null);
	}

	pub fn static_field(node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> crate::java2rust::static_info::StaticInfo {
		return node.find_data(self.STATIC)?.orElse(null);
	}
}

pub static METHOD: javaparser_core::com::github::javaparser::ast::data_key::DataKey = Anon::new();

pub static CONSTRUCTOR: javaparser_core::com::github::javaparser::ast::data_key::DataKey = Anon::new();

pub static INITIALIZER: javaparser_core::com::github::javaparser::ast::data_key::DataKey = Anon::new();

pub static FIELD: javaparser_core::com::github::javaparser::ast::data_key::DataKey = Anon::new();

pub static STATIC: javaparser_core::com::github::javaparser::ast::data_key::DataKey = Anon::new();

pub static ANON_NAME: javaparser_core::com::github::javaparser::ast::data_key::DataKey = Anon::new();