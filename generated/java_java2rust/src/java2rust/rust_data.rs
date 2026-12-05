use crate::java2rust::*;
use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::data_key::DataKey;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration;
use javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration;
use javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::nio::file::Path;

/// /// Keys and accessors for the Rust info attached to Java AST nodes.
/// /// javaparser stores node data in an identity-keyed map, so each kind of
/// /// data uses one shared {@link DataKey} instance.
pub struct RustData;

impl RustData {
	/// /// The item a node sits in: the nearest node up its parent chain that an item was
	/// /// made from — a class, interface, enum, annotation or anonymous-class declaration.
	pub fn enclosing_item(node: &Node) -> RustItem {
		{
			let mut p: Node = node;
			while p != null {
				let item: RustItem = p.find_data(crate::java2rust::rust_data::ITEM)?.orElse(null);
				if item != null {
					return item;
				}
				p = p.get_parent_node().orElse(null);
			}
		}
		unimplemented!();
	}

	pub fn method(node: &MethodDeclaration) -> MethodInfo {
		return node.find_data(crate::java2rust::rust_data::METHOD)?.orElse(null);
	}

	pub fn constructor(node: &ConstructorDeclaration) -> ConstructorInfo {
		return node.find_data(crate::java2rust::rust_data::CONSTRUCTOR)?.orElse(null);
	}

	pub fn initializer(node: &InitializerDeclaration) -> InitInfo {
		return node.find_data(crate::java2rust::rust_data::INITIALIZER)?.orElse(null);
	}

	pub fn field(node: &VariableDeclarator) -> FieldInfo {
		return node.find_data(crate::java2rust::rust_data::FIELD)?.orElse(null);
	}

	pub fn static_field(node: &VariableDeclarator) -> StaticInfo {
		return node.find_data(crate::java2rust::rust_data::STATIC)?.orElse(null);
	}

	/// /// The source file of the unit a node belongs to, or null for a node the
	/// /// transpiler built itself instead of parsing.
	pub fn unit_path(node: &Node) -> Path {
		return node.find_compilation_unit().flatMap(|unit: &CompilationUnit| unit.find_data(crate::java2rust::rust_data::UNIT_PATH)?).orElse(null);
	}

	/// /// The Rust module created for the Java compilation unit containing this node.
	pub fn unit_module(node: &Node) -> RustPackage {
		return node.find_compilation_unit().flatMap(|unit: &CompilationUnit| unit.find_data(crate::java2rust::rust_data::UNIT_MODULE)?).orElseGet(|| {
			let item: RustItem = RustData::enclosing_item(node)?;
			return if item == null { null } else { item.module };
		});
	}
}

pub static METHOD: DataKey = Anon::new();

pub static CONSTRUCTOR: DataKey = Anon::new();

pub static INITIALIZER: DataKey = Anon::new();

pub static FIELD: DataKey = Anon::new();

pub static STATIC: DataKey = Anon::new();

pub static ANON_NAME: DataKey = Anon::new();

pub static ITEM: DataKey = Anon::new();

pub static UNIT_PATH: DataKey = Anon::new();

pub static UNIT_MODULE: DataKey = Anon::new();