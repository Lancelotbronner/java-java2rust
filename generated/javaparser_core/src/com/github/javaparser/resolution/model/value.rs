use crate::com::github::javaparser::resolution::model::*;
use java::lang::*;
use crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

/// Any type of value.
/// @author Federico Tomassetti
pub struct Value {
	r#type: ResolvedType,
	name: String,
}

impl Value {
	pub fn new(r#type: &ResolvedType, name: &String) -> Value {
		let mut self_ = Value {
			r#type: null,
			name: null,
		};

		self_.type = r#type;
		self_.name = name;
		self_
	}

	/// Create a Value from a ValueDeclaration.
	pub fn from(decl: &ResolvedValueDeclaration) -> Value {
		let r#type: ResolvedType = decl.get_type();
		return Value::new(r#type, &decl.get_name());
	}

	pub fn to_string(&self) -> String {
		return "Value{" + "type=" + self.r#type + ", name='" + self.name + '\'' + '}';
	}

	pub fn get_name(&self) -> String {
		return self.name;
	}

	pub fn get_type(&self) -> ResolvedType {
		return self.r#type;
	}
}