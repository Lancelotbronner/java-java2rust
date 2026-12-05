use crate::com::github::javaparser::symbolsolver::reflectionmodel::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_pattern_declaration::ResolvedTypePatternDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

/// WARNING: Implemented fairly blindly. Unsure if required or even appropriate. Use with extreme caution.
/// @author Roger Howell
pub struct ReflectionPatternDeclaration {
	r#type: Class,
	type_solver: TypeSolver,
	name: String,
}

impl ReflectionPatternDeclaration {
	pub fn new(r#type: &Class, type_solver: &TypeSolver, name: &String) -> ReflectionPatternDeclaration {
		let mut self_ = ReflectionPatternDeclaration {
			r#type: null,
			type_solver: null,
			name: null,
		};

		self_.type = r#type;
		self_.typeSolver = type_solver;
		self_.name = name;
		self_
	}

	pub fn get_name(&self) -> String {
		return self.name;
	}

	pub fn has_name(&self) -> bool {
		return self.name != null;
	}

	pub fn is_field(&self) -> bool {
		return false;
	}

	pub fn is_parameter(&self) -> bool {
		return false;
	}

	pub fn is_type_pattern(&self) -> bool {
		return true;
	}

	pub fn is_type(&self) -> bool {
		return false;
	}

	pub fn get_type(&self) -> ResolvedType {
		return ReflectionFactory::type_usage_for(self.r#type, self.type_solver)?;
	}
}

impl ResolvedTypePatternDeclaration for ReflectionPatternDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for ReflectionPatternDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ReflectionPatternDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ReflectionPatternDeclaration {}