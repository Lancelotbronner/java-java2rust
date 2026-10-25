use crate::com::github::javaparser::resolution::declarations::ResolvedValueDeclaration;
use crate::com::github::javaparser::resolution::types::ResolvedType;

/// Any type of value.
/// @author Federico Tomassetti
pub struct Value {
	type_: com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	name: String,
}

impl Value {
	pub fn new(type_: &com::github::javaparser::resolution::types::resolved_type::ResolvedType, name: String) -> com::github::javaparser::resolution::model::value::Value {
		self.type = type_;
		self.name = name;
	}

	/// Create a Value from a ValueDeclaration.
	pub fn from(decl: &com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration) -> com::github::javaparser::resolution::model::value::Value {
		let type_: ResolvedType = decl.get_type();
		return Value::new(type_, &decl.get_name());
	}

	pub fn to_string(&self) -> String {
		return format!("Value{type={a0 = self.type_}, name='{a1 = self.name}{a2 = '\''}{a3 = '}'}");
	}

	pub fn get_name(&self) -> String {
		return self.name;
	}

	pub fn get_type(&self) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.type_;
	}
}