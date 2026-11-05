use crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

/// Any type of value.
/// @author Federico Tomassetti
pub struct Value {
	r#type: crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	name: java::lang::String,
}

impl Value {
	pub fn new(r#type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType, name: &java::lang::String) -> crate::com::github::javaparser::resolution::model::value::Value {
		let mut self_ = Value {
			r#type: null,
			name: null,
		};

		self_.type = r#type;
		self_.name = name;
		self_
	}

	/// Create a Value from a ValueDeclaration.
	pub fn from(decl: &crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration) -> crate::com::github::javaparser::resolution::model::value::Value {
		let r#type: ResolvedType = decl.get_type();
		return Value::new(r#type, &decl.get_name());
	}

	pub fn to_string(&self) -> java::lang::String {
		return "Value{" + "type=" + self.r#type + ", name='" + self.name + '\'' + '}';
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.name;
	}

	pub fn get_type(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.r#type;
	}
}