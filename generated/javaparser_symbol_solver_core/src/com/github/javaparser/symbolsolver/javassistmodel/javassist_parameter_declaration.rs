use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
// use javassist::CtClass;  // no such package in this run

/// @author Federico Tomassetti
pub struct JavassistParameterDeclaration {
	r#type: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	variadic: bool,
	name: java::lang::String,
}

impl JavassistParameterDeclaration {
	pub fn new(r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, variadic: bool, name: &java::lang::String) -> crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_parameter_declaration::JavassistParameterDeclaration {
		let mut self_ = JavassistParameterDeclaration {
			r#type: null,
			type_solver: null,
			variadic: false,
			name: null,
		};

		self_.name = name;
		self_.type = r#type;
		self_.typeSolver = type_solver;
		self_.variadic = variadic;
		self_
	}

	pub fn to_string(&self) -> java::lang::String {
		return "JavassistParameterDeclaration{" + "type=" + self.r#type + ", typeSolver=" + self.type_solver + ", variadic=" + self.variadic + '}';
	}

	pub fn has_name(&self) -> bool {
		return self.name != null;
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.name;
	}

	pub fn is_field(&self) -> bool {
		return false;
	}

	pub fn is_parameter(&self) -> bool {
		return true;
	}

	pub fn is_variadic(&self) -> bool {
		return self.variadic;
	}

	pub fn is_type(&self) -> bool {
		return false;
	}

	pub fn get_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.r#type;
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration for JavassistParameterDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for JavassistParameterDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavassistParameterDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavassistParameterDeclaration {}