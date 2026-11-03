use crate::com::github::javaparser::resolution::declarations::ResolvedValueDeclaration;
use crate::com::github::javaparser::resolution::types::ResolvedType;

/// Any type of value.
/// @author Federico Tomassetti
pub struct Value {
	r#type: com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	name: java::lang::String,
}

impl Value {
	pub fn new(r#type: &com::github::javaparser::resolution::types::resolved_type::ResolvedType, name: &java::lang::String) -> com::github::javaparser::resolution::model::value::Value {
		self.type = r#type;
		self.name = name;
	}

	/// Create a Value from a ValueDeclaration.
	pub fn from(decl: &com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration) -> com::github::javaparser::resolution::model::value::Value {
		let r#type: ResolvedType = decl.get_type();
		return Value::new(r#type, &decl.get_name());
	}

	pub fn to_string(&self) -> java::lang::String {
		return format!("Value{type={a0 = self.r#type}, name='{a1 = self.name}{a2 = '\''}{a3 = '}'}");
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.name;
	}

	pub fn get_type(&self) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.r#type;
	}
}