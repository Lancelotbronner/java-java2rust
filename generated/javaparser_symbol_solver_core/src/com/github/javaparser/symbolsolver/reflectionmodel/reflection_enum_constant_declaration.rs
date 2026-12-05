use crate::com::github::javaparser::symbolsolver::reflectionmodel::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_enum_constant_declaration::ResolvedEnumConstantDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::lang::reflect::Field;

pub struct ReflectionEnumConstantDeclaration {
	enum_constant: Field,
	type_solver: TypeSolver,
}

impl ReflectionEnumConstantDeclaration {
	pub fn new(enum_constant: &Field, type_solver: &TypeSolver) /* thrown(java.lang.IllegalArgumentException) */ -> ReflectionEnumConstantDeclaration {
		let mut self_ = ReflectionEnumConstantDeclaration {
			enum_constant: null,
			type_solver: null,
		};

		if !enum_constant.isEnumConstant() {
			return Err(IllegalArgumentException::new("The given field does not represent an enum constant"));
		}
		self_.enumConstant = enum_constant;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn get_name(&self) -> String {
		return self.enum_constant.getName();
	}

	pub fn get_type(&self) -> ResolvedType {
		let enum_class: Class = self.enum_constant.getDeclaringClass();
		let type_declaration: ResolvedReferenceTypeDeclaration = ReflectionEnumDeclaration::new(enum_class, self.type_solver);
		return ReferenceTypeImpl::new(type_declaration);
	}
}

impl ResolvedEnumConstantDeclaration for ReflectionEnumConstantDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for ReflectionEnumConstantDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ReflectionEnumConstantDeclaration {}

impl javaparser_core::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ReflectionEnumConstantDeclaration {}